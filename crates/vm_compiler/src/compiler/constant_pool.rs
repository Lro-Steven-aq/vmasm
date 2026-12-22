//! Utils: Push a string constant(for example: push, call,...) to the constants_pool.  
//! No errors, No panic.  
//! use `le_bytes`  

use vm_core::value::Value;

use super::instr::*;

pub(super) type ConstantPool = Vec<u8>;

pub(super) fn push_string_to_constants_pool(pool: &mut ConstantPool, value: String) -> usize {
    let index = pool.len();
    pool.push(STRING);
    let bytes = value.as_bytes();
    pool.extend_from_slice(&bytes.len().to_le_bytes());
    pool.extend_from_slice(bytes);
    index
}

pub(super) fn push_int_to_constants_pool(pool: &mut ConstantPool, value: i32) -> usize {
    let index = pool.len();
    pool.push(INTEGER);
    pool.extend_from_slice(&value.to_le_bytes());
    index
}

pub(super) fn push_char_to_constants_pool(pool: &mut ConstantPool, value: u8) -> usize {
    let index = pool.len();
    pool.push(CHARACTER);
    pool.extend_from_slice(&value.to_le_bytes());
    index
}

pub(super) fn push_pointer_to_constants_pool(pool: &mut ConstantPool, value: usize) -> usize {
    let index = pool.len();
    pool.push(POINTER);
    pool.extend_from_slice(&value.to_le_bytes());
    index
}

pub(super) fn push_float_to_constants_pool(pool: &mut ConstantPool, value: f64) -> usize {
    let index = pool.len();
    pool.push(FLOAT);
    pool.extend_from_slice(&value.to_le_bytes());
    index
}

pub(super) fn push_value_to_constants_pool(pool: &mut ConstantPool, value: Value) -> usize {
    match value {
        Value::Character(ch) => push_char_to_constants_pool(pool, ch),
        Value::Float(float) => push_float_to_constants_pool(pool, float),
        Value::Integer(integer) => push_int_to_constants_pool(pool, integer),
        Value::Pointer(ptr) => push_pointer_to_constants_pool(pool, ptr),
    }
}

pub(super) fn push_option_vector_string_to_constants_pool(
    pool: &mut ConstantPool,
    value: Option<Vec<String>>,
) -> usize {
    let index = pool.len();
    match value {
        None => pool.push(0x00), // No data.
        Some(values) => {
            pool.push(0x01); // Yes, there exist data
            pool.extend_from_slice(&values.len().to_le_bytes()); // length.  
            for value in values {
                push_string_to_constants_pool(pool, value);
            }
        }
    }

    index
}
