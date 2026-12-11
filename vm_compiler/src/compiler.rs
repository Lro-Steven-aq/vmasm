use log::error;
/// Provide `compile` function.  
use vm_core::error::{Result, VirtualMachineError};

use crate::parse;

/// compile it!  
/// I will refactor it using manually compilation to IR Bytecode
pub fn compile(source_code: String) -> Result<Vec<u8>> {
    let instructions = parse(&source_code)?;
    let buffer = match postcard::to_stdvec(&instructions) {
        Ok(w) => w,
        Err(e) => {
            error!("ERROR, {e}");
            return Err(VirtualMachineError::RuntimeError(format!(
                "compile error! {e}"
            )));
        },
    };
    return Ok(buffer);
}