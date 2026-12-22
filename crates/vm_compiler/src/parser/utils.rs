//! This is the mod including the utils the `parser` needed.  
//! 
//! We only export-to-super.

use log::error;
use vm_core::{
    error::{Result, ValueParseError, VirtualMachineError}, instruction::Instruction, value,
};

use crate::parser::LabelMap;

pub(super) fn parse_none() -> Result<Instruction> {
    Ok(Instruction::NONE)
}

pub(super) fn parse_copy() -> Result<Instruction> {
    // its a copy command.
    // it has no argument.
    Ok(Instruction::COPY())
}

pub(super) fn parse_clear() -> Result<Instruction> {
    // clear command.
    Ok(Instruction::CLEAR())
}

pub(super) fn parse_remove() -> Result<Instruction> {
    // remove command.
    Ok(Instruction::REMOVE())
}

pub(super) fn parse_push(mut e: Vec<&str>) -> Result<Instruction> {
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

pub(super) fn parse_swap() -> Result<Instruction> {
    Ok(Instruction::SWAP())
}

pub(super) fn parse_add() -> Result<Instruction> {
    // add comand.
    Ok(Instruction::ADD())
}

pub(super) fn parse_minus() -> Result<Instruction> {
    Ok(Instruction::MINUS())
}

pub(super) fn parse_multiple() -> Result<Instruction> {
    Ok(Instruction::MULTIPLE())
}

pub(super) fn parse_divide() -> Result<Instruction> {
    Ok(Instruction::DIVIDE())
}

pub(super) fn parse_cmp() -> Result<Instruction> {
    Ok(Instruction::CMP())
}

pub(super) fn parse_jump(
    mut e: Vec<&str>,
    current_pc: usize,
    conditional: bool,
    label_map: &LabelMap,
) -> Result<Instruction> {
    e.remove(0);
    let target = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing Jump Target".to_string(),
            ));
        }
    };

    let target_pc = if let Some(pc) = label_map.get(target) {
        Some(*pc)
    } else if let Some(offset) = target.strip_prefix('+') {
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

pub(super) fn parse_call(mut e: Vec<&str>) -> Result<Instruction> {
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

pub(super) fn parse_exit() -> Result<Instruction> {
    Ok(Instruction::EXIT())
}

pub(super) fn parse_store(mut e: Vec<&str>) -> Result<Instruction> {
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

pub(super) fn parse_load(mut e: Vec<&str>) -> Result<Instruction> {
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

pub(super) fn parse_storei() -> Result<Instruction> {
    Ok(Instruction::STOREI())
}

pub(super) fn parse_loadi() -> Result<Instruction> {
    Ok(Instruction::LOADI())
}

pub(super) fn parse_new(mut e: Vec<&str>) -> Result<Instruction> {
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
pub(super) fn parse_comment() -> Result<Instruction> {
    Ok(Instruction::COMMENT())
}

pub(super) fn parse_freei() -> Result<Instruction> {
    Ok(Instruction::FREEI())
}

pub(super) fn parse_free(e: &Vec<&str>) -> Result<Instruction> {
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
