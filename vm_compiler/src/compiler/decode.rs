//! This Module provides utils and the helper functions/structs.
//! In this chain, any error can emerge.
use vm_core::value;

use super::instr::*;
use super::*;

#[derive(Debug, Clone)]
pub(super) enum Constant {
    Integer(i32),
    Character(u8),
    Pointer(usize),
    Float(f64),
    String(String),
}


pub(super) fn value_from_constant(constant: Constant) -> Result<value::Value> {
    match constant {
        Constant::Integer(value) => Ok(value::Value::Integer(value)),
        Constant::Character(value) => Ok(value::Value::Character(value)),
        Constant::Pointer(value) => Ok(value::Value::Pointer(value)),
        Constant::Float(value) => Ok(value::Value::Float(value)),
        Constant::String(_) => Err(decode_error("PUSH cannot use a string constant")),
    }
}

pub(super) fn read_constant(constants: &[u8], offset: usize) -> Result<Constant> {
    if offset >= constants.len() {
        return Err(decode_error(format!(
            "constant offset {offset} is out of bounds"
        )));
    }
    let mut reader = Reader::new(&constants[offset..]);
    read_constant_from(&mut reader)
}

pub(super) fn read_constant_from(reader: &mut Reader<'_>) -> Result<Constant> {
    let tag = reader.u8()?;
    match tag {
        INTEGER => Ok(Constant::Integer(reader.i32()?)),
        CHARACTER => Ok(Constant::Character(reader.u8()?)),
        POINTER => Ok(Constant::Pointer(reader.usize()?)),
        FLOAT => Ok(Constant::Float(reader.f64()?)),
        STRING => {
            let length = reader.usize()?;
            let bytes = reader.take(length)?;
            let value = std::str::from_utf8(bytes)
                .map_err(|_| decode_error("string constant is not valid UTF-8"))?;
            Ok(Constant::String(value.to_string()))
        }
        unknown => Err(decode_error(format!("unknown constant tag {unknown}"))),
    }
}

pub(super) fn read_string_constant(constants: &[u8], offset: usize) -> Result<String> {
    match read_constant(constants, offset)? {
        Constant::String(value) => Ok(value),
        _ => Err(decode_error("expected a string constant")),
    }
}

pub(super) fn read_pointer_constant(constants: &[u8], offset: usize) -> Result<usize> {
    match read_constant(constants, offset)? {
        Constant::Pointer(value) => Ok(value),
        _ => Err(decode_error("expected a pointer constant")),
    }
}

pub(super) fn read_optional_args(
    constants: &[u8],
    offset: usize,
) -> Result<Option<Vec<String>>> {
    if offset >= constants.len() {
        return Err(decode_error(format!(
            "argument offset {offset} is out of bounds"
        )));
    }
    let mut reader = Reader::new(&constants[offset..]);
    match reader.u8()? {
        0 => Ok(None),
        1 => {
            let count = reader.usize()?;
            if count > reader.remaining() {
                return Err(decode_error("argument count exceeds constant pool"));
            }
            let mut args = Vec::with_capacity(count);
            for _ in 0..count {
                match read_constant_from(&mut reader)? {
                    Constant::String(value) => args.push(value),
                    _ => return Err(decode_error("NEW argument is not a string")),
                }
            }
            Ok(Some(args))
        }
        marker => Err(decode_error(format!(
            "unknown optional-arguments marker {marker}"
        ))),
    }
}

pub(super) fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    if offset + 4 > bytes.len() {
        return Err(decode_error("u32 field exceeds file size"));
    }
    Ok(u32::from_le_bytes(
        bytes[offset..offset + 4].try_into().unwrap(),
    ))
}

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub(super) fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    pub(super) fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .ok_or_else(|| decode_error("read length overflow"))?;
        if end > self.bytes.len() {
            return Err(decode_error("unexpected end of IR data"));
        }
        let result = &self.bytes[self.position..end];
        self.position = end;
        Ok(result)
    }

    pub(super) fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub(super) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    pub(super) fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    #[doc = "if you mix `usize` and `u32`, it will occur an error. \
    if you use push_u32 to push the value(usize), you must use `.u32()? as usize`"]
    pub(super) fn usize(&mut self) -> Result<usize> {
        let size = std::mem::size_of::<usize>();
        let bytes = self.take(size)?;
        let mut array = [0u8; std::mem::size_of::<usize>()];
        array.copy_from_slice(bytes);
        Ok(usize::from_le_bytes(array))
    }

    pub(super) fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
}
