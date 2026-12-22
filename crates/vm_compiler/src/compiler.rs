//! Provide `compile` function.  
//!
mod constant_pool;
mod instr;
mod decode;

use vm_core::{error::Result, instruction::Instruction};

/// compile it!  
/// I will refactor it using manually compilation to IR Bytecode
pub fn compile(instructions: Vec<Instruction>) -> Result<Vec<u8>> {
    instr::instructions_to_bytes(instructions)
}

pub fn load(bytes: &[u8]) -> Result<Vec<Instruction>> {
    instr::instructions_from_bytes(bytes)
}
