#![allow(unreachable_code)]
use std::{
    fs,
    io::{self, stdin},
};

use log::error;

use crate::{
    error::{ResultIgnoringOk, VirtualMachineError},
    memory::Memory,
    parser::parse,
    program::Program,
};

pub fn parse_command_line(mut command_line: Vec<String>) -> ResultIgnoringOk {
    command_line.remove(0);
    if command_line.is_empty() {
        println!(
            r#"
            Empty: No Arguments.
        "#
        )
    }

    let action = match command_line.first() {
        Some(v) => v,
        None => {
            error!("Missing Action Command!");
            panic!();
        }
    };

    let file_path = match command_line.get(1) {
        Some(v) => v,
        None => &String::new(),
    };

    match action.to_lowercase().as_str() {
        "compile" | "build" => compile(file_path)?,
        "interprete" | "run" | "exec" => run(file_path, false)?,
        "debug" | "dbg" => debug(file_path)?,
        "interact" => interact(file_path)?,
        _ => error!("Unknown Action."),
    }
    Ok(())
}

fn compile(file_path: &str) -> ResultIgnoringOk {
    if file_path.is_empty() {
        missing_file_path()?;
    }
    let code = fs::read_to_string(file_path)?;
    let instructions = parse(&code)?;
    let program = Program::new(instructions);
    let ir_path = format!("{file_path}.ir");
    match program.save_ir_to_disk(&ir_path) {
        Ok(_) => {}
        Err(e) => {
            error!("Unable to Save.");
            panic!("{e}");
        }
    };
    Ok(())
}

fn run(file_path: &str, debug: bool) -> ResultIgnoringOk {
    if file_path.is_empty() {
        missing_file_path()?;
    }
    match Program::load_from_disk(file_path) {
        Ok(program) => run_binary(program, debug)?,
        Err(_) => run_source(file_path, debug)?,
    }
    Ok(())
}

fn run_binary(mut program: Program, debug: bool) -> ResultIgnoringOk {
    program.recover_functions()?;
    program.set_debug(debug);
    program.execute()?;
    Ok(())
}

fn run_source(file_path: &str, debug: bool) -> ResultIgnoringOk {
    let content = match fs::read_to_string(file_path) {
        Ok(v) => v,
        Err(e) => {
            error!("`{file_path}` is neither a valid IR nor a UTF-8 source file: {e}");
            return Err(VirtualMachineError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                "Your path is not found.",
            )));
        }
    };
    let instructions = parse(&content);
    let mut program = Program::new(instructions?);
    program.recover_functions()?;
    program.set_debug(debug);

    let ir_path = format!("{file_path}.ir");
    match program.save_ir_to_disk(&ir_path) {
        Ok(_) => {}
        Err(__e) => {
            error!("Unable to Save.");
            return Err(VirtualMachineError::Io(io::Error::other(
                "Can't save the IR as byte stream of instructions",
            )));
        }
    };
    program.execute()?;
    Ok(())
}

fn debug(file_path: &str) -> ResultIgnoringOk {
    // fork from "run" function.
    run(file_path, true)?;
    Ok(())
}

fn interact(__file_path: &str) -> ResultIgnoringOk {
    // ignore argument(__file_path)
    __interact()?;
    Ok(())
}

fn __interact() -> ResultIgnoringOk {
    let mut memory = Memory::new();
    let mut program = Program::new(Vec::new());
    loop {
        let mut buffer = String::new();
        match stdin().read_line(&mut buffer) {
            Ok(v) => v,
            Err(_) => {
                error!("Error to read from console.");
                panic!();
            }
        };
        let instructions = parse(&buffer)?;
        program.set_instructions(instructions);
        program.reset_pc();
        program.set_memory(std::mem::take(&mut memory));
        program.set_debug(true);
        program.execute()?;
        memory = program.get_cloned_memory();
    }
    Ok(())
}

fn missing_file_path() -> ResultIgnoringOk {
    error!("Missing File Path!");
    Err(VirtualMachineError::Io(io::Error::other(
        "You may miss the argument: `file_path`",
    )))
}
