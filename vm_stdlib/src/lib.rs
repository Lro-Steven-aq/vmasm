pub(crate) mod stdlib;
pub(crate) mod utils;

mod registry;

pub use registry::{lookup, native_api, BuiltinEntry, CNativeFunction, VmApi};
