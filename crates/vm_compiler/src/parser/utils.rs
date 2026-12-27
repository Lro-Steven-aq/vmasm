//! This is the mod including the utils the `parser` needed.  
//! 
//! We only export-to-super.
//! 
//! each function easily `parse_xxx` and return itself.

use std::rc::Rc;

use log::error;
use vm_core::{
    constant_pool::{ConstantPool, Constant}, 
    error::{Result, ValueParseError, VirtualMachineError}, 
    instruction::Instruction, 
    value,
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

pub(super) fn parse_push(mut e: Vec<&str>, constant_pool: &mut ConstantPool) -> Result<Instruction> {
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
    let index = constant_pool.push(Constant::from_value(value::from_str(val)));
    Ok(Instruction::PUSH(index))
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
    constant_pool: &mut ConstantPool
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
    } else if let Some(offset) = target.strip_prefix('+') { // original meaning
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

    let index = constant_pool.push(Constant::from_value(value::Value::Pointer(block)));

    if conditional {
        Ok(Instruction::JUMPIFTRUE(index))
    } else {
        Ok(Instruction::JUMP(index))
    }
}

pub(super) fn parse_call(
    mut e: Vec<&str>,
    constant_pool: &mut ConstantPool,
) -> Result<Instruction> {
    e.remove(0);
    let function_name = match e.first() {
        Some(v) => *v,
        None => {
            return Err(VirtualMachineError::UnknownFunctionCalling(
                "Unknown Function.".to_string(),
            ));
        }
    };
    let index = constant_pool.push(Constant::from_str(function_name));
    Ok(Instruction::CALL(index))
}

pub(super) fn parse_exit() -> Result<Instruction> {
    Ok(Instruction::EXIT())
}

pub(super) fn parse_store(
    mut e: Vec<&str>,
    constant_pool: &mut ConstantPool,
) -> Result<Instruction> {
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
    let index = constant_pool.push(Constant::from_value(value::Value::Pointer(v)));
    Ok(Instruction::STORE(index))
}

pub(super) fn parse_load(
    mut e: Vec<&str>,
    constant_pool: &mut ConstantPool,
) -> Result<Instruction> {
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
    let index = constant_pool.push(Constant::from_value(value::Value::Pointer(v)));
    Ok(Instruction::LOAD(index))
}

pub(super) fn parse_storei() -> Result<Instruction> {
    Ok(Instruction::STOREI())
}

pub(super) fn parse_loadi() -> Result<Instruction> {
    Ok(Instruction::LOADI())
}

pub(super) fn parse_new(
    mut e: Vec<&str>,
    constant_pool: &mut ConstantPool,
) -> Result<Instruction> {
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

    let args: Vec<Rc<str>> = e.into_iter().map(Rc::from).collect();
    let type_index = constant_pool.push(Constant::from_str(type_name));
    let args_index = constant_pool.push(Constant::from_vec_strings(args));
    Ok(Instruction::NEW(type_index, args_index))
}

/// Do Nothing.
/// Only Returns a `Result<_>`, following the return_type with others.
pub(super) fn parse_comment() -> Result<Instruction> {
    Ok(Instruction::COMMENT())
}

pub(super) fn parse_freei() -> Result<Instruction> {
    Ok(Instruction::FREEI())
}

pub(super) fn parse_free(
    e: &Vec<&str>,
    constant_pool: &mut ConstantPool,
) -> Result<Instruction> {
    let index = match e.get(1) {
        Some(index) => match index.parse::<usize>() {
            Ok(value) => value,
            Err(e) => {
                return Err(VirtualMachineError::ParseValue(
                    ValueParseError::InvalidInteger(format!(
                        "Find: {index}, error: {e}"
                    )),
                ));
            }
        },
        None => {
            return Err(VirtualMachineError::RuntimeError(
                "Missing args".to_string(),
            ));
        }
    };
    let index = constant_pool.push(Constant::from_value(value::Value::Pointer(index)));
    Ok(Instruction::FREE(index))
}
