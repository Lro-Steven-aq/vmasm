pub(crate) mod stdlib;
pub(crate) mod utils;

mod registry;

pub use registry::{BuiltinEntry, CNativeFunction, VmApi, lookup, native_api};
