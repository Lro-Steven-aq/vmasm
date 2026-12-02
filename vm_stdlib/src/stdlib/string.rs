
use log::warn;

use vm_core::{
    memory::Memory,
    types::string,
    value::{HeapValue, Value},
};

use crate::utils::{get_value_as, get_value_as_mut};

/// Note: It would not write back.
fn get_string(memory: &mut Memory) -> Option<(string::String, usize)> {
    get_value_as(memory)
}

fn __get_string_mut(memory: &mut Memory) -> Option<(&mut string::String, usize)> {
    get_value_as_mut(memory)
}

pub fn string_length(memory: &mut Memory) {
    // read-only.
    let string = get_string(memory);
    match string {
        Some((string, _)) => {
            memory.stack.push(Value::Integer(string.length() as i32));
        }
        None => {
            not_found()
        }
    }
}

pub fn string_concat(memory: &mut Memory) {
    let string = get_string(memory);
    let other = get_string(memory).unwrap_or_default();
    match string {
        Some((mut string, __index)) => {
            string.concat(other.0);
            memory.heap.insert(__index, HeapValue::Object(Box::new(string)));
        }
        None => {
            not_found()
        }
    }
    
}

pub fn string_push_char(memory: &mut Memory) {
    let string = get_string(memory);
    let ch = match memory.pop_or_default() {
        Value::Character(ch) => {ch as char},
        _ => '\0',
    };

    match string {
        Some((mut string, index)) => {
            string.push_char(ch);
            memory.heap.insert(index, HeapValue::Object(Box::new(string)));
        },
        None => {
            not_found()
        }
    }
}


/// # Panic Always!
fn not_found() -> ! {
    warn!("Not found!");
    panic!()
}

