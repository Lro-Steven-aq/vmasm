use vm_core::{memory::Memory, value::Value};

pub fn as_integer(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };

    memory.stack.push(match val {
        Value::Character(ch) => Value::Integer(ch as i32),
        Value::Integer(i) => Value::Integer(i),
        Value::Pointer(ptr) => Value::Integer(ptr as i32),
    });
}

pub fn as_character(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };
    memory.stack.push(match val {
        Value::Character(ch) => Value::Character(ch),
        Value::Integer(i) => Value::Character(i as u8),
        Value::Pointer(ptr) => Value::Character(ptr as u8),
    });
}

pub fn as_pointer(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };
    memory.stack.push(match val {
        Value::Character(ch) => Value::Pointer(ch as usize),
        Value::Integer(i) => Value::Pointer(i as usize),
        Value::Pointer(ptr) => Value::Pointer(ptr),
    });
}
