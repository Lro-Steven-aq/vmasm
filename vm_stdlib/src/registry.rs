use std::{
    collections::HashMap,
    ffi::{c_char, c_void, CStr},
    fs,
    path::{Path, PathBuf},
};

use lazy_static::lazy_static;
use libloading::{library_filename, Library};

use log::{error, warn};
use vm_core::{error::ResultIgnoringOk, memory::Memory};

use crate::{registry::capi::VM_API, stdlib::{
    math::register_math,
    none::register_none,
    stdio::register_stdio,
    string::register_string,
    types::register_type,
}};

mod capi;

pub type BuiltinFunction = fn(&mut Memory) -> ResultIgnoringOk;

#[repr(C)]
pub struct VmApi {
    pub push_integer: unsafe extern "C" fn(*mut Memory, i32) -> i32,
    pub push_float: unsafe extern "C" fn(*mut Memory, f64) -> i32,
    pub push_character: unsafe extern "C" fn(*mut Memory, u8) -> i32,
    pub push_pointer: unsafe extern "C" fn(*mut Memory, usize) -> i32,
    pub pop_integer: unsafe extern "C" fn(*mut Memory, *mut i32) -> i32,
    pub pop_float: unsafe extern "C" fn(*mut Memory, *mut f64) -> i32,
}

pub type CNativeFunction = unsafe extern "C" fn(*mut Memory, *const VmApi) -> i32;

#[derive(Clone, Copy)]
pub enum BuiltinEntry {
    Rust(BuiltinFunction),
    C(CNativeFunction),
}

pub(crate) type FunctionTable = HashMap<String, (BuiltinEntry, String)>;
const NATIVE_REGISTER_FUNCTION_NAME: &[u8] = b"vm_register_all\0";

#[allow(improper_ctypes_definitions)]
type NativeRegisterCallback = unsafe extern "C" fn(
    registry: *mut c_void,
    name: *const c_char,
    func: CNativeFunction,
);
#[allow(improper_ctypes_definitions)]
type NativeRegisterFunction =
    unsafe extern "C" fn(*mut c_void, NativeRegisterCallback, *const VmApi) -> i32;

lazy_static! {
    static ref FUNCTION_REGISTRY: FunctionTable = {
        let mut tmp = FunctionTable::new();
        tmp = initialize_builtin_functions(tmp);
        tmp
    };
}

/// Resolve a builtin name to its implementation and canonical name.
pub fn lookup(value: &str) -> Option<(BuiltinEntry, String)> {
    FUNCTION_REGISTRY.get(value).cloned()
}

fn register_entry(
    registry: &mut FunctionTable,
    name: impl AsRef<str>,
    entry: BuiltinEntry,
) {
    let name = name.as_ref().to_string();
    if !registry.contains_key(&name) {
        registry.insert(name.clone(), (entry, name));
    } else {
        warn!("[WARN] Function was declared: {name}");
    }
}

pub fn register(registry: &mut FunctionTable, name: impl AsRef<str>, func: BuiltinFunction) {
    register_entry(registry, name, BuiltinEntry::Rust(func));
}

fn register_c(registry: &mut FunctionTable, name: impl AsRef<str>, func: CNativeFunction) {
    register_entry(registry, name, BuiltinEntry::C(func));
}

pub fn native_api() -> *const VmApi {
    &VM_API
}

fn initialize_builtin_functions(mut registry: FunctionTable) -> FunctionTable {
    register_none(&mut registry);
    register_native(&mut registry);
    register_stdio(&mut registry);
    register_type(&mut registry);
    register_string(&mut registry);
    register_math(&mut registry);
    registry
}

fn register_native(registry: &mut FunctionTable) {
    if let Ok(libraries) = std::env::var("VM_LIBRARIES") {
        for library in std::env::split_paths(&libraries) {
            __register_native_from_path(registry, &library);
        }
    }

    // default: lib/native/<prefix><library>.<extension>
    let native_dir = Path::new("lib/native");
    if native_dir.is_dir() {
        __register_native_from_path(registry, native_dir);
    }
}

fn __register_native_from_path(registry: &mut FunctionTable, path: &Path) {
    if path.as_os_str().is_empty() {
        return;
    }

    if path.is_dir() {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => {
                error!("Unable to read native library directory `{}`: {e}", path.display());
                return;
            },
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_native_library(&path) {
                if let Err(e) = __load_a_library(registry, &path) {
                    error!("{e}");
                }
            }
        }
    } else if let Err(e) = __load_a_library(registry, path) {
        error!("{e}");
    }
}

fn is_native_library(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()) == Some(std::env::consts::DLL_EXTENSION)
}

fn __load_a_library(registry: &mut FunctionTable, path: &Path) -> Result<(), String> {
    let library_path = if path.extension().is_some() || path.exists() {
        path.to_path_buf()
    } else {
        PathBuf::from(library_filename(path.as_os_str()))
    };

    let library = unsafe { Library::new(&library_path) }.map_err(|e| {
        format!(
            "Unable to load native library `{}`: {e}",
            library_path.display()
        )
    })?;

    let register_all = unsafe {
        library.get::<NativeRegisterFunction>(NATIVE_REGISTER_FUNCTION_NAME)
    }.map_err(|e| {
        format!(
            "Native library `{}` is missing `vm_register_all`: {e}",
            library_path.display()
        )
    })?;

    let error_code = unsafe {
        (*register_all)(
            registry as *mut FunctionTable as *mut c_void,
            __native_register_callback,
            native_api(),
        )
    };

    if error_code != 0 {
        return Err(format!(
            "Native library `{}` failed to register functions: {error_code}",
            library_path.display()
        ));
    }

    // To keep the function pointer available
    std::mem::forget(library);
    Ok(())
}

#[allow(improper_ctypes_definitions)]
unsafe extern "C" fn __native_register_callback(
    registry: *mut c_void,
    name: *const c_char,
    func: CNativeFunction,
) {
    if registry.is_null() || name.is_null() {
        return;
    }

    let name = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(name) => name.to_string(),
        Err(e) => {
            error!("Invalid native function name: {e}");
            return;
        },
    };
    let registry = unsafe { &mut *(registry as *mut FunctionTable) };
    register_c(registry, name, func);
}
