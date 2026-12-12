//! The Implementation Of Commands  
//! And it gives utils.  
use std::io::{BufRead, stdin};

use vm_compiler::parse;
use vm_core::{error::ResultIgnoringOk, instruction::Instruction};

use crate::program::Program;


/// check: can i use it as a character stream(or simply, string),  
/// Or it's binary file?  
pub(super) fn is_binary(buffer: &[u8]) -> bool {
    match content_inspector::inspect(buffer) {
        content_inspector::ContentType::BINARY => true,
        _ => false
    }
}

pub(super) fn run_as_bytecode(buffer: &[u8]) -> ResultIgnoringOk {
    let instructions = postcard::from_bytes::<Vec<Instruction>>(buffer).expect("Error: Unknown binary file!");
    let mut program = Program::new(instructions);
    program.execute()?;
    Ok(())
}

pub(super) fn debug_as_bytecode(buffer: &[u8]) -> ResultIgnoringOk {
    let instructions = postcard::from_bytes::<Vec<Instruction>>(buffer).expect("Error: Unknown binary file!");
    let mut program = Program::new(instructions);
    while program.current_pc() <= program.instructions_length() {
        program.step()?;
        println!("Memory: {:?}", program.current_memory());
    }
    Ok(())
}

pub(super) fn __interact() -> ResultIgnoringOk {
    let mut stdin = stdin().lock();
    let mut program = Program::new(Vec::new());
    let mut line = String::default();
    loop {
        stdin.read_line(&mut line)?;
        let instr = parse(&line)?;
        program.set_instructions(instr);
        program.execute()?;
        println!("{:?}", program.current_memory());
        program.reset_pc();
    }
}