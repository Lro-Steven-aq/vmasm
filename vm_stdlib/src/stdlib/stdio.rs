use std::io::{Write, stdin, stdout};

use log::{debug, error};
use vm_core::{memory::Memory, types::Printable, value::Value};

pub fn print(memory: &mut Memory) {
    let val = memory.pop_or_default();
    val.print(memory);
    flush_stdio();
}

pub fn print_char(memory: &mut Memory) {
    let val = memory.pop_or_default();
    match val {
        Value::Integer(i) => print!("{}", char::from_u32(i as u32).unwrap_or('\0')),
        _ => val.print(memory),
    }
    flush_stdio();
}

pub fn read_char(memory: &mut Memory) {
    let stdin = stdin();
    let mut buffer = String::new();
    match stdin.read_line(&mut buffer) {
        Ok(_) => {},
        Err(e) => {
            error!("Io Error, Error to read a line: {e}");
            panic!()
        },
    };
    memory.stack.push(Value::Character(buffer.chars().next().unwrap() as u8));
}

pub fn print_number(memory: &mut Memory) {
    let val = memory.pop_or_default();
    match val {
        Value::Character(ch) => print!("{}", ch),
        _ => val.print(memory),
    };
    flush_stdio();
}

pub fn read_number(memory: &mut Memory) {
    let stdin = stdin();
    let mut buffer = String::new();
    stdin.read_line(&mut buffer).unwrap();
    let number = match buffer.trim().parse::<i32>() {
        Ok(n) => n,
        Err(e) => {
            error!("Parse Int Error: {e}, when parsing {buffer}");
            panic!()
        },
    };
    memory.stack.push(Value::Integer(number));
}

fn flush_stdio() {
    match stdout().flush() {
        Ok(_) => {},
        Err(e) => {
            debug!("Flush error: {}", e);
        },
    };
}
