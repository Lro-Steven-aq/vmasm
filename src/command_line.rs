use std::fs;

use log::error;

use crate::{parser::parse, program::Program};

pub fn parse_command_line(mut command_line: Vec<String>) {
    command_line.remove(0);
    if command_line.is_empty() {
        println!(r#"
            Empty: No Arguments.
        "#)
    }

    let action = match command_line.get(0) {
        Some(v) => v.clone(),
        None => {
            error!("Missing Action Command!");
            panic!();
        },
    };


    let file_path = match command_line.get(1) {
        Some(v) => v.clone(),
        None => {
            error!("Missing File Path!");
            panic!();
        },
    };


    match action.to_lowercase().as_str() {
        "compile" | "build" => compile(file_path),
        "interprete" | "run" | "exec" => run(file_path),
        _ => error!("Unknown Action.")
    }
    

}



fn compile(file_path: String) {
    let code = match fs::read_to_string(&file_path) {
        Ok(v) => v,
        Err(_) => {
            error!("Unable to read from file: {}", &file_path);
            panic!();
        },
    };
    let instructions = parse(&code);
    let program = Program::new(instructions);
    let ir_path = format!("{file_path}.ir");
    match program.save_ir_to_disk(&ir_path) {
        Ok(_) => {},
        Err(e) => {
            error!("Unable to Save.");
            panic!("{}", e);
        },
    };
}

fn run(file_path: String) {
    match Program::load_from_disk(&file_path) {
        Ok(program) => run_binary(program),
        Err(_) => run_source(file_path),
    }
}

fn run_binary(mut program: Program) {
    program.execute();
}

fn run_source(file_path: String) {
    let content = match fs::read_to_string(&file_path) {
        Ok(v) => v,
        Err(e) => {
            error!("`{file_path}` is neither a valid IR nor a UTF-8 source file: {e}");
            return;
        }
    };
    let instructions = parse(&content);
    let mut program = Program::new(instructions);
    let ir_path = format!("{file_path}.ir");
    match program.save_ir_to_disk(&ir_path) {
        Ok(_) => {},
        Err(e) => {
            error!("Unable to Save.");
            panic!("{}", e)
        },
    };
    program.execute();
}