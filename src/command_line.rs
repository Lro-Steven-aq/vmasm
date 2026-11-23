use std::{fs, io::stdin};

use log::error;

use crate::{memory::Memory, parser::parse, program::Program};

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
        None => String::new(),
    };


    match action.to_lowercase().as_str() {
        "compile" | "build" => compile(file_path),
        "interprete" | "run" | "exec" => run(file_path, false),
        "debug" | "dbg" => debug(file_path),
        "interact" => interact(file_path),
        _ => error!("Unknown Action.")
    }
    

}



fn compile(file_path: String) {
    if file_path.is_empty() {
        missing_file_path();
    }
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

fn run(file_path: String, debug: bool) {
    if file_path.is_empty() {
        missing_file_path();
    }
    match Program::load_from_disk(&file_path) {
        Ok(program) => run_binary(program, debug),
        Err(_) => run_source(file_path, debug),
    }
}

fn run_binary(mut program: Program, debug: bool) {
    program.recover_functions();
    program.set_debug(debug);
    program.execute();
}

fn run_source(file_path: String, debug: bool) {
    let content = match fs::read_to_string(&file_path) {
        Ok(v) => v,
        Err(e) => {
            error!("`{file_path}` is neither a valid IR nor a UTF-8 source file: {e}");
            return;
        }
    };
    let instructions = parse(&content);
    let mut program = Program::new(instructions);
    program.recover_functions();
    program.set_debug(debug);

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

fn debug(file_path: String) {
    // fork from "run" function.
    run(file_path, true);
}

fn interact(__file_path: String) {
    // ignore argument(__file_path)
    __interact();
}

fn __interact() {
    
    let mut memory = Memory::new();
    loop {
        let mut buffer = String::new();
        match stdin().read_line(&mut buffer) {
            Ok(v) => v,
            Err(_) => {
                error!("Error to read from console.");
                panic!();
            },
        };
        let instructions = parse(&buffer);
        let mut program = Program::new(instructions);
        program.set_memory(memory.clone());
        program.set_debug(true);
        program.execute();
        memory = program.get_cloned_memory();
    }
}

fn missing_file_path() -> ! {
    error!("Missing File Path!");
    panic!();
}