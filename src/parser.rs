use log::{error, info};

use crate::{builtin::BuiltinFunction, instruction::Instruction, value};



pub fn parse(input: &str) -> Vec<Instruction> {
    let mut result = Vec::<Instruction>::new();
    for line in input.split("\n") {
        result.push(parse_one_line(line.trim()));
    }

    result
}


fn fail(msg: &str) {
    error!("Error to parse this: {msg}");
    panic!()
}

fn get_command<'a>(e: &Vec<&'a str>) -> &'a str {
    match e.first() {
        Some(v) => *v,
        None => "",
    }
}

fn parse_one_line(line: &str) -> Instruction {
    let e = line.split(" ").collect::<Vec<&str>>();
    let command = get_command(&e).to_lowercase();
    match command.as_str() {
        "none" | "nope" | "null" => parse_none(),
        "copy" | "cp" | "dup" | "duplicate" => parse_copy(),
        "clear" | "cls" => parse_clear(),
        "remove" | "delete" | "rm" | "del" => parse_remove(),
        "push" => parse_push(e.clone()),
        "add" | "+" => parse_add(),
        "minus" | "-" => parse_minus(),
        "multiple" | "mul" | "*" => parse_multiple(),
        "divide" | "div" | "/" => parse_divide(),
        "jump" | "jmp" => parse_jump(),
        "call" => parse_call(e.clone()),

        _ => Instruction::NONE
    }
}

fn parse_none() -> Instruction {
    Instruction::NONE
}

fn parse_copy() -> Instruction {
    // its a copy command.
    // it has no argument.
    Instruction::COPY()
}

fn parse_clear() -> Instruction {
    // clear command.
    Instruction::CLEAR()
}

fn parse_remove() -> Instruction {
    // remove command.
    Instruction::REMOVE()
}

fn parse_push(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let val = match e.first() {
        Some(v) => *v,
        None => "",
    };
    let value = if val == "" {
        0
    } else {
        value::from_str(val)
    };
    Instruction::PUSH(Box::new(value))
}

fn parse_add() -> Instruction {
    // add comand.
    Instruction::ADD()
}

fn parse_minus() -> Instruction {
    Instruction::MINUS()
}

fn parse_multiple() -> Instruction {
    Instruction::MULTIPLE()
}

fn parse_divide() -> Instruction {
    Instruction::DIVIDE()
}

fn parse_jump() -> Instruction {
    error!("Unimplemented!");
    Instruction::NONE
}

fn parse_call(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let function_name = match e.first() {
        Some(v) => *v,
        None => "none",
    };
    let func = BuiltinFunction::from(function_name.to_lowercase().as_str());
    Instruction::CALL(func)
}