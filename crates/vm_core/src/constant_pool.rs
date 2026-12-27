//! Runtime Constant Pool
//!
//! [Instruction(s)](crate::instruction::Instruction) only store `u32` indexes.
//! The index is cast to `usize` to find a [Constant] in this pool.
//! 
//! ```rust
//! use vm_core::constant_pool::*;
//! 
//! let mut pool = ConstantPool::new();
//! let constant = Constant::from_str("Hello ");
//! pool.push(constant.clone());
//! assert_eq!(pool.len(), 1);
//! assert_eq!(pool.get(0), &constant);
//! ```

#![allow(clippy::len_without_is_empty)]

use std::rc::Rc;

use crate::{
    error::{Result, VirtualMachineError},
    value::Value,
    Index,
};

pub type String = Rc<str>;
type List<T> = [T];
pub type TypeArgs = Rc<List<String>>;

type Bytes = [u8];

const CONSTANT_STRING: u8 = 0;
const CONSTANT_INTEGER: u8 = 1;
const CONSTANT_TYPE_ARGS: u8 = 2;
const CONSTANT_VALUE: u8 = 3;

const VALUE_INTEGER: u8 = 0;
const VALUE_FLOAT: u8 = 1;
const VALUE_CHARACTER: u8 = 2;
const VALUE_POINTER: u8 = 3;

/// The Unit of constant.
/// ```rust
/// use vm_core::constant_pool::*;
/// let constant = Constant::from_i32(99);
/// match constant {
///     Constant::Integer(99) => {},
///     _ => panic!("Value Not the Same!"),
/// }
/// assert_eq!(constant.to_bytes().unwrap(), vec![1, 99, 0, 0, 0]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    String(String),
    Integer(i32),
    TypeArgs(TypeArgs),
    Value(Value),
}

/// A [Vec] manager, managing [Constant].
/// 
/// Including [ConstantPool::to_bytes] and [Constant::from_bytes], 
/// easy to deserialize.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ConstantPool {
    pool: Vec<Constant>,
}

impl Constant {
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        match self {
            Constant::String(value) => {
                bytes.push(CONSTANT_STRING);
                push_string(&mut bytes, value)?;
            }
            Constant::Integer(value) => {
                bytes.push(CONSTANT_INTEGER);
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            Constant::TypeArgs(values) => {
                bytes.push(CONSTANT_TYPE_ARGS);
                let count = u32::try_from(values.len()).map_err(|_| {
                    VirtualMachineError::RuntimeError("TypeArgs too large".to_string())
                })?;
                bytes.extend_from_slice(&count.to_le_bytes());
                for value in values.iter() {
                    push_string(&mut bytes, value)?;
                }
            }
            Constant::Value(value) => {
                bytes.push(CONSTANT_VALUE);
                match value {
                    Value::Integer(value) => {
                        bytes.push(VALUE_INTEGER);
                        bytes.extend_from_slice(&value.to_le_bytes());
                    }
                    Value::Float(value) => {
                        bytes.push(VALUE_FLOAT);
                        bytes.extend_from_slice(&value.to_le_bytes());
                    }
                    Value::Character(value) => {
                        bytes.push(VALUE_CHARACTER);
                        bytes.push(*value);
                    }
                    Value::Pointer(value) => {
                        bytes.push(VALUE_POINTER);
                        let value = u64::try_from(*value).map_err(|_| {
                            VirtualMachineError::RuntimeError(
                                "Pointer too large".to_string(),
                            )
                        })?;
                        bytes.extend_from_slice(&value.to_le_bytes());
                    }
                }
            }
        }
        Ok(bytes)
    }

    pub fn from_bytes(bytes: &Bytes) -> Result<(Self, usize)> {
        let tag = read_u8(bytes, 0)?;
        let constant = match tag {
            CONSTANT_STRING => {
                let (value, used) = read_string(bytes, 1)?;
                (Constant::String(value), 1 + used)
            }
            CONSTANT_INTEGER => {
                let value = read_i32(bytes, 1)?;
                (Constant::Integer(value), 5)
            }
            CONSTANT_TYPE_ARGS => {
                let count = read_u32(bytes, 1)? as usize;
                let mut position = 5;
                let mut values = Vec::with_capacity(count);
                for _ in 0..count {
                    let (value, used) = read_string(bytes, position)?;
                    values.push(value);
                    position += used;
                }
                (Constant::TypeArgs(Rc::from(values)), position)
            }
            CONSTANT_VALUE => {
                let value_tag = read_u8(bytes, 1)?;
                let (value, used) = match value_tag {
                    VALUE_INTEGER => (Value::Integer(read_i32(bytes, 2)?), 5),
                    VALUE_FLOAT => (Value::Float(read_f64(bytes, 2)?), 9),
                    VALUE_CHARACTER => (Value::Character(read_u8(bytes, 2)?), 2),
                    VALUE_POINTER => {
                        let value = read_u64(bytes, 2)?;
                        let value = usize::try_from(value).map_err(|_| {
                            VirtualMachineError::RuntimeError(
                                "Pointer too large".to_string(),
                            )
                        })?;
                        (Value::Pointer(value), 9)
                    }
                    unknown => {
                        return Err(VirtualMachineError::RuntimeError(format!(
                            "Unknown value tag: {unknown}"
                        )));
                    }
                };
                (Constant::Value(value), 1 + used)
            }
            unknown => {
                return Err(VirtualMachineError::RuntimeError(format!(
                    "Unknown constant tag: {unknown}"
                )));
            }
        };
        Ok(constant)
    }
}

#[allow(clippy::should_implement_trait)]
impl Constant {
    pub fn from_str(string: &str) -> Self {
        Self::String(Rc::<str>::from(string))
    }

    pub fn from_i32(int: i32) -> Self {
        Self::Integer(int)
    }

    pub fn from_vec_strings(args: Vec<String>) -> Self {
        Self::TypeArgs(Rc::from(args))
    }

    pub fn from_value(value: Value) -> Self {
        Self::Value(value)
    }
}

impl ConstantPool {
    pub fn new() -> Self {
        Self { pool: Vec::new() }
    }

    #[must_use]
    pub fn get(&self, index: Index) -> &Constant {
        &self.pool[index as usize]
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.pool.len()
    }

    #[must_use]
    pub fn get_checked(&self, index: Index) -> Option<&Constant> {
        self.pool.get(index as usize)
    }

    #[must_use]
    pub fn push(&mut self, constant: Constant) -> Index {
        self.pool.push(constant);
        usize_to_u32(self.pool.len() - 1)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let count = u32::try_from(self.pool.len()).map_err(|_| {
            VirtualMachineError::RuntimeError("Constant pool too large".to_string())
        })?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&count.to_le_bytes());
        for constant in &self.pool {
            bytes.extend(constant.to_bytes()?);
        }
        Ok(bytes)
    }

    pub fn from_bytes(bytes: &Bytes) -> Result<Self> {
        let count = read_u32(bytes, 0)? as usize;
        let mut position = 4;
        let mut pool = Vec::with_capacity(count);
        for _ in 0..count {
            let (constant, used) = Constant::from_bytes(&bytes[position..])?;
            pool.push(constant);
            position += used;
        }
        if position != bytes.len() {
            return Err(VirtualMachineError::RuntimeError(
                "Trailing bytes in constant pool".to_string(),
            ));
        }
        Ok(Self { pool })
    }
}

/// Utilities functions to operate the bytes.
fn push_string(bytes: &mut Vec<u8>, value: &str) -> Result<()> {
    let length = u32::try_from(value.len()).map_err(|_| {
        VirtualMachineError::RuntimeError("String too large".to_string())
    })?;
    bytes.extend_from_slice(&length.to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
    Ok(())
}

/// Utilities functions to operate the bytes.
fn read_string(bytes: &Bytes, offset: usize) -> Result<(String, usize)> {
    let length = read_u32(bytes, offset)? as usize;
    let start = offset
        .checked_add(4)
        .ok_or_else(|| VirtualMachineError::RuntimeError("Offset overflow".to_string()))?;
    let end = start
        .checked_add(length)
        .ok_or_else(|| VirtualMachineError::RuntimeError("String length overflow".to_string()))?;
    if end > bytes.len() {
        return Err(VirtualMachineError::RuntimeError(
            "Unexpected end of constant bytes".to_string(),
        ));
    }
    let value = std::str::from_utf8(&bytes[start..end]).map_err(|_| {
        VirtualMachineError::RuntimeError("Invalid UTF-8 string constant".to_string())
    })?;
    Ok((Rc::from(value), 4 + length))
}

/// Utilities functions to operate the bytes.
fn read_u8(bytes: &Bytes, offset: usize) -> Result<u8> {
    bytes.get(offset).copied().ok_or_else(|| {
        VirtualMachineError::RuntimeError("Unexpected end of constant bytes".to_string())
    })
}

/// Utilities functions to operate the bytes.
fn read_u32(bytes: &Bytes, offset: usize) -> Result<u32> {
    let end = offset.checked_add(4).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Offset overflow".to_string())
    })?;
    let slice = bytes.get(offset..end).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Unexpected end of constant bytes".to_string())
    })?;
    Ok(u32::from_le_bytes(slice.try_into().unwrap()))
}

/// Utilities functions to operate the bytes.
fn read_i32(bytes: &Bytes, offset: usize) -> Result<i32> {
    let end = offset.checked_add(4).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Offset overflow".to_string())
    })?;
    let slice = bytes.get(offset..end).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Unexpected end of constant bytes".to_string())
    })?;
    Ok(i32::from_le_bytes(slice.try_into().unwrap()))
}

/// Utilities functions to operate the bytes.
fn read_f64(bytes: &Bytes, offset: usize) -> Result<f64> {
    let end = offset.checked_add(8).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Offset overflow".to_string())
    })?;
    let slice = bytes.get(offset..end).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Unexpected end of constant bytes".to_string())
    })?;
    Ok(f64::from_le_bytes(slice.try_into().unwrap()))
}

/// Utilities functions to operate the bytes.
fn read_u64(bytes: &Bytes, offset: usize) -> Result<u64> {
    let end = offset.checked_add(8).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Offset overflow".to_string())
    })?;
    let slice = bytes.get(offset..end).ok_or_else(|| {
        VirtualMachineError::RuntimeError("Unexpected end of constant bytes".to_string())
    })?;
    Ok(u64::from_le_bytes(slice.try_into().unwrap()))
}

/// Utilities functions to operate the bytes.
fn usize_to_u32(v: usize) -> Index {
    assert!(v <= u32::MAX as usize, "Constant Pool Overflow!");
    v as Index
}


/// Unit test set.
#[cfg(test)]
#[allow(unused_must_use)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn constant_test() {
        let c = Constant::String(Rc::<str>::from("Test Value"));
        assert!(matches!(c, Constant::String(_)));
        let mut constant_pool = ConstantPool::new();
        constant_pool.push(c);
        constant_pool.get(0);
    }

    #[test]
    fn constant_round_trip() {
        let mut pool = ConstantPool::new();
        pool.push(Constant::String(Rc::from("hello")));
        pool.push(Constant::Integer(42));
        pool.push(Constant::TypeArgs(Rc::from(vec![
            Rc::<str>::from("a"),
            Rc::<str>::from("b"),
        ])));
        pool.push(Constant::Value(Value::Integer(7)));
        pool.push(Constant::Value(Value::Float(1.5)));
        pool.push(Constant::Value(Value::Character(b'x')));
        pool.push(Constant::Value(Value::Pointer(9)));

        let bytes = pool.to_bytes().unwrap();
        let decoded = ConstantPool::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, pool);
    }
}
