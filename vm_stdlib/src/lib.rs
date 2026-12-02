pub mod stdlib;
pub mod utils;

mod registry;

pub use registry::{lookup, BuiltinFn};
