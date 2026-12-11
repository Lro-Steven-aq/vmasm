//! Summarize and control the visibility for `main.rs`(the binary vm_runtime crate).
pub mod builtin;
pub mod command_line;
pub mod program;

pub use vm_compiler::parser;
pub(crate) use vm_core::error;
