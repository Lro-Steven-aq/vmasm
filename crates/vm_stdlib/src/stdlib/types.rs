use vm_core::{
    error::{ResultIgnoringOk, VirtualMachineError},
    memory::Memory,
    value::Value,
};

use crate::registry::{FunctionTable, register};

fn as_integer(memory: &mut Memory) -> ResultIgnoringOk {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return Err(VirtualMachineError::EmptyStack),
    };

    memory.stack.push(match val {
        Value::Character(ch) => Value::Integer(ch as i32),
        Value::Integer(i) => Value::Integer(i),
        Value::Pointer(ptr) => Value::Integer(ptr as i32),
        Value::Float(f) => Value::Integer(f as i32),
    });
    Ok(())
}

fn as_character(memory: &mut Memory) -> ResultIgnoringOk {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return Err(VirtualMachineError::EmptyStack),
    };
    memory.stack.push(match val {
        Value::Character(ch) => Value::Character(ch),
        Value::Integer(i) => Value::Character(i as u8),
        Value::Pointer(ptr) => Value::Character(ptr as u8),
        Value::Float(f) => Value::Character(f as u8),
    });
    Ok(())
}

fn as_pointer(memory: &mut Memory) -> ResultIgnoringOk {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return Err(VirtualMachineError::EmptyStack),
    };
    memory.stack.push(match val {
        Value::Character(ch) => Value::Pointer(ch as usize),
        Value::Integer(i) => Value::Pointer(i as usize),
        Value::Pointer(ptr) => Value::Pointer(ptr),
        Value::Float(f) => Value::Pointer(f as usize),
    });
    Ok(())
}

fn as_float(memory: &mut Memory) -> ResultIgnoringOk {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return Err(VirtualMachineError::EmptyStack),
    };
    memory.stack.push(match val {
        Value::Character(ch) => Value::Float(ch as f64),
        Value::Integer(i) => Value::Float(i as f64),
        Value::Pointer(ptr) => Value::Float(ptr as f64),
        Value::Float(f) => Value::Float(f),
    });
    Ok(())
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_type(registry: &mut FunctionTable) {
    for alias in [
        "std/type/as_int",
        "std/type/as_integer",
        "std/type/asint",
        "std/type/asinteger",
    ] {
        register(registry, alias, as_integer);
    }

    for alias in [
        "std/type/as_char",
        "std/type/as_character",
        "std/type/aschar",
        "std/type/ascharacter",
    ] {
        register(registry, alias, as_character);
    }

    for alias in [
        "std/type/as_ptr",
        "std/type/as_pointer",
        "std/type/asptr",
        "std/type/aspointer",
    ] {
        register(registry, alias, as_pointer);
    }

    for alias in ["std/type/as_float", "std/type/asfloat"] {
        register(registry, alias, as_float);
    }
}
