pub(crate) mod stdlib;
pub(crate) mod utils;

mod registry;

pub use registry::{lookup, BuiltinFunction};
