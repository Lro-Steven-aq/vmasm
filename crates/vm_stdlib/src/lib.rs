pub(crate) mod stdlib;
pub(crate) mod utils;

mod registry;

pub use registry::{
    BuiltinEntry, 
    CNativeFunction, 
    lookup, 
    native_api,
    get_lib_path,
};
