mod capi;
mod native;

use std::{
    collections::HashMap, ffi::{CStr, c_char, c_void}, fs, path::{Path, PathBuf}, sync::LazyLock,
};

use lazy_static::lazy_static;
use libloading::{Library, library_filename};

use log::{error, warn};
use vm_core::{error::ResultIgnoringOk, memory::Memory};
use crate::registry::capi::VM_API;
pub(crate) use capi::VmApi;

pub type BuiltinFunction = fn(&mut Memory) -> ResultIgnoringOk;
pub type CNativeFunction = unsafe extern "C" fn(*mut Memory, *const VmApi) -> i32;

/// the user's function scanning directory
static LIB_PATH: LazyLock<String> = LazyLock::new(||{
    std::env::var("VM_LIB_PATH").unwrap_or("lib".to_string())
});
#[derive(Clone, Copy)]
pub enum BuiltinEntry {
    Rust(BuiltinFunction),
    C(CNativeFunction),
}

pub(crate) type FunctionTable = HashMap<String, (BuiltinEntry, String)>;
const NATIVE_REGISTER_FUNCTION_NAME: &[u8] = b"vm_register_all\0";

#[allow(improper_ctypes_definitions)]
type NativeRegisterCallback =
    unsafe extern "C" fn(registry: *mut c_void, name: *const c_char, func: CNativeFunction);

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
#[linkme::distributed_slice]
pub(crate) static STDLIB_REGISTRY: [fn(&mut FunctionTable)];

/// Resolve a builtin name to its implementation and canonical name.
/// 
/// Lookup for the function, though its name.
pub fn lookup(value: &str) -> Option<(BuiltinEntry, String)> {
    FUNCTION_REGISTRY.get(value).cloned()
}

fn register_entry(registry: &mut FunctionTable, name: impl AsRef<str>, entry: BuiltinEntry) {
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
    for register_function in STDLIB_REGISTRY {
        register_function(&mut registry);
    }
    registry
}

#[inline]
pub fn get_lib_path() -> &'static String {
    &LIB_PATH
}