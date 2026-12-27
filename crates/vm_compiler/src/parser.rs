//! The main body of the parser to parse a possible &str 
//! as a [`Vec<Instruction>`] which is also called InstructionStream(Instructions).
//! 
//! See an example:
//! ```rust
//! use vm_core::instruction::Instruction;
//! use vm_compiler::parser::parse;
//! 
//! let (instructions, constant_pool) =
//!     parse("new string Hello, World").unwrap();
//! assert_eq!(instructions.len(), 1);
//! assert_eq!(instructions[0], Instruction::NEW(0, 1));
//! assert_eq!(constant_pool.len(), 2);
//! ```

mod utils;

use std::collections::HashMap;

use lazy_static::lazy_static;
use regex::Regex;
use vm_core::{
    error::{Result, VirtualMachineError}, 
    instruction::Instruction,
    constant_pool::{ConstantPool}
};
use self::utils::*;

type LabelMap = HashMap<String, usize>;
lazy_static! {
    static ref LABEL_PATTERN: Regex =
        Regex::new(r"^\s*([A-Za-z_][A-Za-z0-9_]*)\s*:(.*)$").unwrap();
}

/// From &str to [`Vec<Instruction>`], simple api, and easy to use.
/// 
/// Separate fn `parse` to fn `second_parse` and fn `first_parse`, 
/// in order to process the `label jump`.
pub fn parse(input: &str) -> Result<(Vec<Instruction>, ConstantPool)> {
    let mut constant_pool = ConstantPool::new();
    let label_map = first_parse(input)?;

    Ok((
        second_parse(input, label_map, &mut constant_pool)?,
        constant_pool
    ))
}

/// scan for preprocessing `jump <LABEL>`:: 
/// Give the label a id and insert it, give it to the `second_parse`.
/// Because it's a compiltime attribute.
fn first_parse(input: &str) -> Result<LabelMap> {
    let mut label_map = LabelMap::new();
    let mut pc = 0usize;

    for line in input.split("\n") {
        if let Some(captures) = LABEL_PATTERN.captures(line) {
            let name = captures.get(1).unwrap().as_str();
            if label_map.insert(name.to_string(), pc).is_some() {
                return Err(VirtualMachineError::RuntimeError(format!(
                    "Duplicate label: {name}"
                )));
            }

            let rest = captures.get(2).unwrap().as_str().trim();
            if !rest.is_empty() {
                pc += 1;
            }
        } else {
            pc += 1;
        }
    }

    Ok(label_map)
}

fn second_parse(input: &str, label_map: LabelMap, constant_pool: &mut ConstantPool) -> Result<Vec<Instruction>> {
    let mut result = Vec::<Instruction>::new();
    for line in input.split("\n") {
        let line_to_parse = if let Some(captures) = LABEL_PATTERN.captures(line) {
            let rest = captures.get(2).unwrap().as_str().trim();
            if rest.is_empty() {
                continue;
            }
            rest
        } else {
            line.trim()
        };

        let current_pc = result.len();
        result.push(parse_one_line(line_to_parse, current_pc, &label_map, &mut *constant_pool)?);
    }

    Ok(result)
}

fn get_command<'a>(e: &Vec<&'a str>) -> &'a str {
    match e.first() {
        Some(v) => v,
        None => "",
    }
}

/// inner implementation
/// Not the hot spot
fn parse_one_line(line: &str, current_pc: usize, label_map: &LabelMap, constant_pool: &mut ConstantPool) -> Result<Instruction> {
    let e = line.split(" ").collect::<Vec<&str>>();
    let __tmp = get_command(&e).to_lowercase();
    let command = __tmp.as_str();
    let instruction = match command {
        /*
        there are too many aliases for the same instruction.
        also, the builtin functions are as well.
         */
        "none" | "nope" | "null" | "" => parse_none(),
        "copy" | "cp" | "dup" | "duplicate" => parse_copy(),
        "clear" | "cls" => parse_clear(),
        "remove" | "pop" | "delete" | "rm" | "del" => parse_remove(),
        "push" => parse_push(e, constant_pool),
        "swap" => parse_swap(),
        "add" | "+" => parse_add(),
        "minus" | "sub" | "-" => parse_minus(),
        "multiple" | "mul" | "*" => parse_multiple(),
        "divide" | "div" | "/" => parse_divide(),
        "cmp" => parse_cmp(),
        "jump" | "jmp" => parse_jump(e, current_pc, false, label_map, constant_pool),
        "jumpiftrue" | "jnz" => parse_jump(e, current_pc, true, label_map, constant_pool),
        "call" => parse_call(e, constant_pool),
        "exit" | "quit" | "halt" => parse_exit(),
        "store" => parse_store(e, constant_pool),
        "load" => parse_load(e, constant_pool),
        "storei" | "store_indirect" => parse_storei(),
        "loadi" | "load_indirect" => parse_loadi(),
        "new" => parse_new(e, constant_pool),
        "#" => parse_comment(),
        "free" => parse_free(&e, constant_pool),
        "freei" => parse_freei(),

        _ => unknown_instruction(command),
    }?;
    Ok(instruction)
}

fn unknown_instruction(command: &str) -> Result<Instruction> {
    Err(VirtualMachineError::UnknownInstruction(command.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vm_core::{
        constant_pool::Constant,
        value::Value,
    };

    #[test]
    fn label_only_line() {
        let (program, pool) = parse("start:\npush 1\njump start").unwrap();
        assert_eq!(program, vec![
            Instruction::PUSH(0),
            Instruction::JUMP(1),
        ]);
        assert_eq!(pool.get(0), &Constant::Value(Value::Integer(1)));
        assert_eq!(pool.get(1), &Constant::Value(Value::Pointer(0)));
    }

    #[test]
    fn label_with_instruction_on_same_line() {
        let (program, pool) = parse("start: push 1\njump start").unwrap();
        assert_eq!(program, vec![
            Instruction::PUSH(0),
            Instruction::JUMP(1),
        ]);
        assert_eq!(pool.get(0), &Constant::Value(Value::Integer(1)));
        assert_eq!(pool.get(1), &Constant::Value(Value::Pointer(0)));
    }

    #[test]
    fn label_after_instruction() {
        let (program, pool) = parse("push 1\nstart: push 2\njump start").unwrap();
        assert_eq!(program, vec![
            Instruction::PUSH(0),
            Instruction::PUSH(1),
            Instruction::JUMP(2),
        ]);
        assert_eq!(pool.get(0), &Constant::Value(Value::Integer(1)));
        assert_eq!(pool.get(1), &Constant::Value(Value::Integer(2)));
        assert_eq!(pool.get(2), &Constant::Value(Value::Pointer(1)));
    }

    #[test]
    fn numeric_jump_still_works() {
        let (program, pool) = parse("push 1\njump +1").unwrap();
        assert_eq!(program, vec![
            Instruction::PUSH(0),
            Instruction::JUMP(1),
        ]);
        assert_eq!(pool.get(0), &Constant::Value(Value::Integer(1)));
        assert_eq!(pool.get(1), &Constant::Value(Value::Pointer(2)));
    }

    #[test]
    fn duplicate_label_is_rejected() {
        assert!(parse("start:\nstart:").is_err());
    }
}
