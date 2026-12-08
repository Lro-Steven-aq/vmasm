use log::warn;

use vm_core::{
    error::{ResultIgnoringOk, VirtualMachineError},
    memory::Memory,
    types::string,
    value::{HeapValue, Value},
};

use crate::{
    registry::{FunctionTable, register},
    utils::{get_value_as, get_value_as_mut},
};

/// Note: It would not write back.
fn get_string(memory: &mut Memory) -> Option<(string::String, usize)> {
    get_value_as(memory)
}

fn __get_string_mut(memory: &mut Memory) -> Option<(&mut string::String, usize)> {
    get_value_as_mut(memory)
}

fn string_length(memory: &mut Memory) -> ResultIgnoringOk {
    // read-only.
    let string = get_string(memory);
    match string {
        Some((string, _)) => {
            memory.stack.push(Value::Integer(string.length() as i32));
        }
        None => {
            return not_found();
        }
    }
    Ok(())
}

fn string_concat(memory: &mut Memory) -> ResultIgnoringOk {
    let string = get_string(memory);
    let other = get_string(memory).unwrap_or_default();
    match string {
        Some((mut string, __index)) => {
            string.concat(other.0);
            memory
                .heap
                .insert(__index, HeapValue::Object(Box::new(string)));
        }
        None => {
            return not_found();
        }
    }
    Ok(())
}

fn string_push_char(memory: &mut Memory) -> ResultIgnoringOk {
    let string = get_string(memory);
    let ch = match memory.pop_or_default() {
        Value::Character(ch) => ch as char,
        _ => '\0',
    };

    match string {
        Some((mut string, index)) => {
            string.push_char(ch);
            memory
                .heap
                .insert(index, HeapValue::Object(Box::new(string)));
        }
        None => {
            return not_found();
        }
    }
    Ok(())
}

/// # Panic Always!
fn not_found() -> ResultIgnoringOk {
    warn!("Not found!");
    Err(VirtualMachineError::EmptyStack)
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_string(registry: &mut FunctionTable) {
    for alias in ["std/string/length", "std/string/len"] {
        register(registry, alias, string_length);
    }

    for alias in [
        "std/string/concat",
        "std/string/add",
        "std/string/push_str",
        "std/string/push_string",
        "std/string/pushstring",
    ] {
        register(registry, alias, string_concat);
    }

    for alias in [
        "std/string/pushchar",
        "std/string/push_char",
        "std/string/pushch",
        "std/string/push",
    ] {
        register(registry, alias, string_push_char);
    }
}
