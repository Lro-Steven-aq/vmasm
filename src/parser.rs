use log::error;

use crate::{builtin, control::Block, instruction::Instruction, value::{self, Value}};



pub fn parse(input: &str) -> Vec<Instruction> {
    let mut result = Vec::<Instruction>::new();
    for line in input.split("\n") {
        let current_pc = result.len();
        result.push(parse_one_line(&line.trim(), current_pc));
    }

    result
}


fn get_command<'a>(e: &Vec<&'a str>) -> &'a str {
    match e.first() {
        Some(v) => *v,
        None => "",
    }
}

fn parse_one_line(line: &str, current_pc: usize) -> Instruction {
    let e = line.split(" ").collect::<Vec<&str>>();
    let command = get_command(&e).to_lowercase();
    match command.as_str() {
        "none" | "nope" | "null" => parse_none(),
        "copy" | "cp" | "dup" | "duplicate" => parse_copy(),
        "clear" | "cls" => parse_clear(),
        "remove" | "pop" | "delete" | "rm" | "del" => parse_remove(),
        "push" => parse_push(e.clone()),
        "add" | "+" => parse_add(),
        "minus" | "sub" | "-" => parse_minus(),
        "multiple" | "mul" | "*" => parse_multiple(),
        "divide" | "div" | "/" => parse_divide(),
        "cmp" => parse_cmp(),
        "jump" | "jmp" => parse_jump(e.clone(), current_pc, false),
        "jumpiftrue" | "jnz" => parse_jump(e.clone(), current_pc, true),
        "call" => parse_call(e.clone()),
        "exit" | "quit" | "halt" => parse_exit(),
        "store" => parse_store(e.clone()),
        "load" => parse_load(e.clone()),
        "storei" | "store_indirect" => Instruction::STOREI(),
        "loadi" | "load_indirect" => Instruction::LOADI(),
        "new" => parse_new(e.clone()),
        "typedef" => parse_typedef(e.clone()),
        "endtypedef" => parse_endtypedef(e.clone()),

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
        Value::default()
    } else {
        value::from_str(&val)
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

fn parse_cmp() -> Instruction {
    Instruction::CMP()
}

fn parse_jump(mut e: Vec<&str>, current_pc: usize, conditional: bool) -> Instruction {
    e.remove(0);
    let target = match e.first() {
        Some(v) => *v,
        None => "",
    };

    let target_pc = if let Some(offset) = target.strip_prefix('+') {
        offset
            .parse::<usize>()
            .ok()
            .and_then(|offset| current_pc.checked_add(offset))
    } else if let Some(offset) = target.strip_prefix('-') {
        offset
            .parse::<usize>()
            .ok()
            .and_then(|offset| current_pc.checked_sub(offset))
    } else {
        target
            .parse::<usize>()
            .ok()
            .and_then(|line| line.checked_sub(1))
    };

    let block = match target_pc {
        Some(pc) => Block {
            start_pc: pc,
            end_pc: pc, // end_pc 暂不参与跳转
        },
        None => {
            error!("Invalid Jump Target: {target}");
            return Instruction::NONE;
        }
    };

    if conditional {
        Instruction::JUMPIFTRUE(block)
    } else {
        Instruction::JUMP(block)
    }
}

fn parse_call(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let function_name = match e.first() {
        Some(v) => *v,
        None => "none",
    };
    let func = builtin::from_string_to_function(function_name.to_lowercase().as_str());
    Instruction::CALL(func)
}

fn parse_exit() -> Instruction {
    Instruction::EXIT()
}

fn parse_store(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let x = match e.first() {
        Some(v) => *v,
        None => {
            error!("Missing Argument(s)!");
            panic!();
        },
    };
    let v = match x.parse::<usize>() {
        Ok(v) => v,
        Err(_) => {
            error!("Expect int value, found other type.");
            0
        },
    };
    Instruction::STORE(v)
}

fn parse_load(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let x = match e.first() {
        Some(v) => *v,
        None => {
            error!("Missing Argument(s)!");
            panic!();
        },
    };
    let v = match x.parse::<usize>() {
        Ok(v) => v,
        Err(_) => {
            error!("Expect int value, found other type.");
            0
        },
    };
    Instruction::LOAD(v)
}

fn parse_new(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let type_name = match e.first() {
        Some(v) => *v,
        None => {
            return Instruction::NONE;
        },
    };
    Instruction::NEW(type_name.to_string())
}

fn parse_typedef(mut e: Vec<&str>) -> Instruction {
    e.remove(0);
    let new_type_name = match e.first().copied() {
        Some(name) => name,
        None => {
            return Instruction::NONE;
        },
    };
    Instruction::TYPEDEF(new_type_name.to_string())
}

fn parse_endtypedef(mut __e: Vec<&str>) -> Instruction {
    Instruction::ENDTYPEDEF()
}
