//! The Native register.
//! It register NativeLibrary for `Program` struct(the VM).

use super::STDLIB_REGISTRY;
use super::*;

#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_native(registry: &mut FunctionTable) {
    // use env var. 
    // Maybe I also need to enable the commandline argument's pass.
    if let Ok(libraries) = std::env::var("VM_LIBRARIES") {
        for library in std::env::split_paths(&libraries) {
            __register_native_from_path(registry, &library);
        }
    }

    // default: lib/native/<prefix><library>.<extension>
    let file_path = format!("{}/native", get_lib_path());
    let native_dir = Path::new(&file_path);
    if native_dir.is_dir() {
        __register_native_from_path(registry, native_dir);
    }
}

/// load a dll(or dlls) from a dir OR load a dll file directly.
/// private implementation of `register_native(&mut FunctionTable)`
fn __register_native_from_path(registry: &mut FunctionTable, path: &Path) {
    if path.as_os_str().is_empty() {
        return;
    }

    if path.is_dir() {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => {
                error!(
                    "Unable to read native library directory `{}`: {e}",
                    path.display()
                );
                return;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_native_library(&path) && let Err(e) = __load_a_library(registry, &path) {
                error!("{e}");
            }
        }
    } else if let Err(e) = __load_a_library(registry, path) {
        error!("{e}");
    }
}

/// Is it a library file (`*.so` in linux, `*.dll` in windows, `*.dylib` in macos) ???
fn is_native_library(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()) == Some(std::env::consts::DLL_EXTENSION)
}

/// load a library file.
/// AND it can't be a directory.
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

    let register_all =
        unsafe { library.get::<NativeRegisterFunction>(NATIVE_REGISTER_FUNCTION_NAME) }.map_err(
            |e| {
                format!(
                    "Native library `{}` is missing `vm_register_all`: {e}",
                    library_path.display()
                )
            },
        )?;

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

/// the callback of the `NATIVE_REGISTER_FUNCTION`. 
/// this do Register to the `registry`. 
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
        }
    };
    let registry = unsafe { &mut *(registry as *mut FunctionTable) };
    register_c(registry, name, func);
}
