//! The Implementation Of Commands  
//! And it gives utils.  
use std::io::{BufRead, stdin};

use vm_compiler::parse;
use vm_core::error::ResultIgnoringOk;

use crate::program::Program;


/// check: can i use it as a character stream(or simply, string),  
/// Or it's binary file?  
pub(super) fn is_binary(buffer: &[u8]) -> bool {
    matches!(content_inspector::inspect(buffer), content_inspector::ContentType::BINARY)
}

pub(super) fn run_as_bytecode(buffer: &[u8]) -> ResultIgnoringOk {
    let (instructions, constant_pool) = vm_compiler::load(buffer).expect("Error: Unknown binary file!");
    let mut program = Program::new(instructions, constant_pool);
    program.execute()?;
    Ok(())
}

pub(super) fn debug_as_bytecode(buffer: &[u8]) -> ResultIgnoringOk {
    let (instructions, constant_pool) = vm_compiler::load(buffer).expect("Error: Unknown binary file!");
    let mut program = Program::new(instructions, constant_pool);
    program.set_debug(true);
    program.execute()?;
    Ok(())
}

pub(super) fn __interact() -> ResultIgnoringOk {
    let mut stdin = stdin().lock();
    let mut program = Program::new(Vec::new(), Default::default());
    let mut line = String::default();
    loop {
        stdin.read_line(&mut line)?;
        let (instructions, constant_pool) = parse(&line)?;
        program.set_instructions(instructions, constant_pool);
        program.execute()?;
        println!("{:?}", program.current_memory());
        program.reset_pc();
    }
}