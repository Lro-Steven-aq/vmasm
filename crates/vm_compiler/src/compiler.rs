//! Provide `compile` function.  
//!
//! Breaking changes: remove compiltime constant pool
mod instr;

use vm_core::{
    constant_pool::ConstantPool,
    error::Result,
    instruction::Instruction,
};

/// compile it!  
/// it has been refactored at commit: 2a5b05e.
pub fn compile(
    instructions: Vec<Instruction>,
    constant_pool: ConstantPool,
) -> Result<Vec<u8>> {
    instr::instructions_to_bytes(instructions, &constant_pool)
}

/// Load a [&[u8]] as `ByteStream`, load from it to [Vec<Instruction>] directly.
/// 
/// # Return [Result<(Instruction, ConstantPool)>]: instructions stream & constant pool.
pub fn load(bytes: &[u8]) -> Result<(Vec<Instruction>, ConstantPool)> {
    instr::instructions_from_bytes(bytes)
}
