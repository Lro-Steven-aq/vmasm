//! The Stdlib for this VM
//! I use `distributed design`.
//! You can use :
//! ```rust,ignored
//! use crate::registry::STDLIB_REGISTRY;
//! use crate::registry::{FunctionTable, register};
//! 
//! #[linkme::distributed_slice]
//! fn register_my_new_lib(registry: &mut FunctionTable) {
//!     // do not return `Result` enum!
//!     // We do not handle the error, 
//!     // and there should NOT raise any Error Or Exception.
//!     let aliases = [
//!         "my_function_in_my_lib",
//!         "anther_name"
//!     ];
//!     for alias in aliases {
//!         register(registry, alias, func);
//!     }
//! }
//! ```
//! The Lib `linkme` will automatically push the function `register_my_new_lib` to the `crate::registry::STDLIB_REGISTRY`, 
//! then it will be registered in the INITIALIZATION of the `FUNCTION_REGISTRY`.
pub(crate) mod time;
pub(crate) mod fs;
pub(crate) mod math;
pub(crate) mod none;
pub(crate) mod stdio;
pub(crate) mod string;
pub(crate) mod types;
