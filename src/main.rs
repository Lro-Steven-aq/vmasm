use std::env;

use log::error;
use vm::{command_line::parse_command_line, program::Program};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().filter("VM_LOG").default_filter_or("debug")).init();

    let args = env::args().collect::<Vec<String>>();
    parse_command_line(args);
}


#[test] 
fn test() {
    env_logger::Builder::from_env(env_logger::Env::default().filter("VM_LOG").default_filter_or("debug")).init();
    let content = r#"
        PUSH 9
        PUSH 6
        ADD
        CALL PRINTNUM
    "#;
    let instructions = vm::parser::parse(content);
    println!("{:?}", instructions);
    let mut program = Program::new(instructions, "test");
    match program.save_ir_to_disk() {
        Ok(_) => {},
        Err(_) => {
            error!("Error to save IR Code");
        },
    }
    program.execute();


    //from disk.
    match Program::load_from_disk("test.ir") {
        Ok(p) => p,
        Err(_) => {panic!("Load Error")},
    }.execute();
}