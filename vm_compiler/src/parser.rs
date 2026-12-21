use log::error;

use vm_core::{
    error::{Result, ValueParseError, VirtualMachineError}, instruction::Instruction, value,
};

pub fn parse(input: &str) -> Result<Vec<Instruction>> {
    let mut result = Vec::<Instruction>::new();
    for line in input.split("\n") {
        let current_pc = result.len();
        result.push(parse_one_line(line.trim(), current_pc)?);
    }

    Ok(result)
}

fn get_command<'a>(e: &Vec<&'a str>) -> &'a str {
    match e.first() {
        Some(v) => v,
        None => "",
    }
}

fn parse_one_line(line: &str, current_pc: usize) -> Result<Instruction> {
    let e = line.split(" ").collect::<Vec<&str>>();
    let __tmp = get_command(&e).to_lowercase();
    let command = __tmp.as_str();
    let instruction = match command {
        "none" | "nope" | "null" | "" => parse_none(),
        "copy" | "cp" | "dup" | "duplicate" => parse_copy(),
        "clear" | "cls" => parse_clear(),
        "remove" | "pop" | "delete" | "rm" | "del" => parse_remove(),
        "push" => parse_push(e),
        "swap" => parse_swap(e),
        "add" | "+" => parse_add(),
        "minus" | "sub" | "-" => parse_minus(),
        "multiple" | "mul" | "*" => parse_multiple(),
        "divide" | "div" | "/" => parse_divide(),
        "cmp" => parse_cmp(),
        "jump" | "jmp" => parse_jump(e, current_pc, false),
        "jumpiftrue" | "jnz" => parse_jump(e, current_pc, true),
        "call" => parse_call(e),
        "exit" | "quit" | "halt" => parse_exit(),
        "store" => parse_store(e),
        "load" => parse_load(e),
        "storei" | "store_indirect" => parse_storei(),
        "loadi" | "load_indirect" => parse_loadi(),
        "new" => parse_new(e),
        "#" => parse_comment(),
        "free" => parse_free(&e),
        "freei" => parse_freei(),

        _ => unknown_instruction(command),
    }?;
    Ok(instruction)
}

fn parse_none() -> Result<Instruction> {
    Ok(Instruction::NONE)
}

fn parse_copy() -> Result<Instruction> {
    // its a copy command.
    // it has no argument.
    Ok(Instruction::COPY())
}

fn parse_clear() -> Result<Instruction> {
    // clear command.
    Ok(Instruction::CLEAR())
}

fn parse_remove() -> Result<Instruction> {
    // remove command.
    Ok(Instruction::REMOVE())
}

fn parse_push(mut e: Vec<&str>) -> Result<Instruction> {
    e.remove(0);
    let val = match e.first() {
        Some(v) => *v,
        None => "",
    };
    if val.is_empty() {
        return Err(VirtualMachineError::RuntimeError(
            "Missing an argument of `push`".to_string(),
        ));
    }
    Ok(Instruction::PUSH(value::from_str(val)))
}

fn parse_swap(__e: Vec<&str>) -> Result<Instruction> {
    Ok(Instruction::SWAP())
}

fn parse_add() -> Result<Instruction> {
    // add comand.
    Ok(Instruction::ADD())
}

fn parse_minus() -> Result<Instruction> {
    Ok(Instruction::MINUS())
}

fn parse_multiple() -> Result<Instruction> {
    Ok(Instruction::MULTIPLE())
}

fn parse_divide() -> Result<Instruction> {
    Ok(Instruction::DIVIDE())
}

fn parse_cmp() -> Result<Instruction> {
    Ok(Instruction::CMP())
}

fn parse_jump(mut e: Vec<&str>, current_pc: usize, conditional: bool) -> Result<Instruction> {
    e.remove(0);
    let target = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing Jump Target".to_string(),
            ));
        }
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
        Some(pc) => pc,
        None => {
            error!("Invalid Jump Target: {target}");
            return Err(VirtualMachineError::RuntimeError(
                "Invalid Jump Target".to_string(),
            ));
        }
    };

    if conditional {
        Ok(Instruction::JUMPIFTRUE(block))
    } else {
        Ok(Instruction::JUMP(block))
    }
}

fn parse_call(mut e: Vec<&str>) -> Result<Instruction> {
    e.remove(0);
    let function_name = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::UnknownFunctionCalling(
                "Unknown Function.".to_string(),
            ));
        }
    };
    Ok(Instruction::CALL(function_name.to_lowercase()))
}

fn parse_exit() -> Result<Instruction> {
    Ok(Instruction::EXIT())
}

fn parse_store(mut e: Vec<&str>) -> Result<Instruction> {
    e.remove(0);
    let x = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing Argument(s)".to_string(),
            ));
        }
    };
    let v = match x.parse::<usize>() {
        Ok(v) => v,
        Err(_) => {
            error!("Expect int value, found other type.");
            0
        }
    };
    Ok(Instruction::STORE(v))
}

fn parse_load(mut e: Vec<&str>) -> Result<Instruction> {
    e.remove(0);
    let x = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing Argument(s)".to_string(),
            ));
        }
    };
    let v = match x.parse::<usize>() {
        Ok(v) => v,
        Err(_) => {
            error!("Expect int value, found other type.");
            0
        }
    };
    Ok(Instruction::LOAD(v))
}

fn parse_storei() -> Result<Instruction> {
    Ok(Instruction::STOREI())
}

fn parse_loadi() -> Result<Instruction> {
    Ok(Instruction::LOADI())
}

fn parse_new(mut e: Vec<&str>) -> Result<Instruction> {
    e.remove(0);
    let type_name = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing type name".to_string(),
            ));
        }
    };
    e.remove(0);

    let __candidate_args: Vec<String> = e.into_iter().map(String::from).collect();
    let args: Option<Vec<String>> = if __candidate_args.is_empty() {
        None
    } else {
        Some(__candidate_args)
    };

    Ok(Instruction::NEW(type_name.to_string(), args))
}

/// Do Nothing.
/// Only Returns a `Result<_>`, following the return_type with others.
fn parse_comment() -> Result<Instruction> {
    Ok(Instruction::COMMENT())
}

fn parse_freei() -> Result<Instruction> {
    Ok(Instruction::FREEI())
}

fn parse_free(e: &Vec<&str>) -> Result<Instruction> {
    if let Some(index) = e.first() {
        let index = match index.parse() {
            Ok(v) => v,
            Err(e) => return Err(VirtualMachineError::ParseValue(
                ValueParseError::InvalidInteger(format!("Find: {index}, error: {e}"))
            )),
        };
        Ok(Instruction::FREE(index))
    } else {
        Err(VirtualMachineError::RuntimeError("Missing args".to_string()))
    }
}

fn unknown_instruction(command: &str) -> Result<Instruction> {
    Err(VirtualMachineError::UnknownInstruction(command.to_string()))
}
