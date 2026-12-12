//! Generate the constants for handwriting  
//! the `compilation` to bytecode.  
//! Filetype: Binary IR code.
//! ```json
//! {
//!     file_head: "VMASM".to_bytes().concat("<VERSION>"),
//!     constants: {
//!         [mark the size of the constant area]
//!         [`00` means int, `01` means char, `02` means pointer, `03` means float]
//!         0: "print",
//!         1: "std/time/timestamp",
//!         2: 99
//!     },
//!     body: [
//!         [mark the length of instructions.]
//!         (Instruction::PUSH, index_of_<constants>),      // 00 04 00 02
//!         (Instr.., index_of_<>),
//!         ...
//!     ],
//! }
//! ```
#![allow(unused)]

use vm_core::{
    error::{Result, VirtualMachineError},
    instruction::Instruction,
};

use super::constant_pool::*;

/// To mark a file as binary ir file.
pub(super) const FILE_MARKER: [u8; 5] = [0x56, 0x4d, 0x41, 0x53, 0x4d];

/// The final byte is <VERSION>.
/// In VM version eq 1.11.0, the VERSION is 1.
pub(super) const VERSION: u8 = 0x01;

pub(super) const INTEGER: u8 = 0x00;
pub(super) const CHARACTER: u8 = 0x01;
pub(super) const POINTER: u8 = 0x02;
pub(super) const FLOAT: u8 = 0x03;
pub(super) const STRING: u8 = 0x04;

/// Gen the constants for instructions.
macro_rules! gen_consts {
    ($($name:ident = $val:expr), * $(,)?) => {
        $(
            pub(super) const $name: u8 = $val;
        )*
    };
}
gen_consts!(
    NONE = 0,
    COPY = 1,
    CLEAR = 2,
    REMOVE = 3,
    PUSH = 4,
    SWAP = 5,
    ADD = 6,
    MINUS = 7,
    MULTIPLY = 8,
    DIVIDE = 9,
    CMP = 10,
    JUMP = 11,
    JUMPIFTRUE = 12,
    CALL = 13,
    EXIT = 14,
    STORE = 15,
    LOAD = 16,
    STOREI = 17,
    LOADI = 18,
    NEW = 19,
    COMMENT = 20,
);

/// Write a `usize` as a little-endian `u32`, returning an error on overflow.
fn push_u32(code_area: &mut Vec<u8>, value: usize) -> Result<()> {
    let value = u32::try_from(value).map_err(|_| {
        VirtualMachineError::RuntimeError(
            "constant offset or code length exceeds u32".to_string(),
        )
    })?;
    code_area.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

pub(super) fn instructions_to_bytes(instructions: Vec<Instruction>) -> Result<Vec<u8>> {
    let mut code_area = Vec::new();

    let mut constants_pool = ConstantPool::new();
    // NOTE 1: reserve the 4-byte pool header before computing offsets.
    constants_pool.extend_from_slice(&[0u8; 4]);

    for instruction in instructions {
        encode_instructions(instruction, &mut constants_pool, &mut code_area)?;
    }

    // NOTE 4: this header is the pool byte length, not the constant count.
    let pool_len = u32::try_from(constants_pool.len() - 4).map_err(|_| {
        VirtualMachineError::RuntimeError("constant pool exceeds u32".to_string())
    })?;
    constants_pool[0..4].copy_from_slice(&pool_len.to_le_bytes());

    // NOTE 5: the code-area length is u32 and is written before the code bytes.
    let code_len = u32::try_from(code_area.len()).map_err(|_| {
        VirtualMachineError::RuntimeError("code area exceeds u32".to_string())
    })?;

    let mut result = Vec::new();
    result.extend_from_slice(&FILE_MARKER);
    result.push(VERSION);
    result.extend(constants_pool);
    result.extend_from_slice(&code_len.to_le_bytes());
    result.extend(code_area);
    Ok(result)
}

pub(super) fn instructions_from_bytes(bytes: &[u8]) -> Vec<Instruction> {
    // TODO.
    unimplemented!()
}

fn encode_instructions(
    instruction: Instruction,
    constants_pool: &mut ConstantPool,
    code_area: &mut Vec<u8>,
) -> Result<()> {
    // NOTE 2: push_u32 replaces `usize as u8`, so offsets cannot truncate.
    // NOTE 3: &mut ConstantPool and &mut Vec<u8> avoid moving them per instruction.
    match instruction {
        Instruction::CALL(func) => {
            let index = push_string_to_constants_pool(constants_pool, func);
            code_area.push(CALL);
            push_u32(code_area, index)?;
        }
        Instruction::JUMP(target_pc) => {
            let index = push_pointer_to_constants_pool(constants_pool, target_pc);
            code_area.push(JUMP);
            push_u32(code_area, index)?;
        }
        Instruction::ADD() => {
            code_area.push(ADD);
        }
        Instruction::CLEAR() => {
            code_area.push(CLEAR);
        }
        Instruction::CMP() => {
            code_area.push(CMP);
        }
        Instruction::COMMENT() => {
            code_area.push(COMMENT);
        }
        Instruction::COPY() => {
            code_area.push(COPY);
        }
        Instruction::DIVIDE() => {
            code_area.push(DIVIDE);
        }
        Instruction::EXIT() => {
            code_area.push(EXIT);
        }
        Instruction::JUMPIFTRUE(target_pc) => {
            let index = push_pointer_to_constants_pool(constants_pool, target_pc);
            code_area.push(JUMPIFTRUE);
            push_u32(code_area, index)?;
        }
        Instruction::LOAD(i) => {
            let index = push_pointer_to_constants_pool(constants_pool, i);
            code_area.push(LOAD);
            push_u32(code_area, index)?;
        }
        Instruction::LOADI() => {
            code_area.push(LOADI);
        }
        Instruction::MINUS() => {
            code_area.push(MINUS);
        }
        Instruction::MULTIPLE() => {
            code_area.push(MULTIPLY);
        }
        Instruction::NEW(_type, args) => {
            let index_of_type = push_string_to_constants_pool(constants_pool, _type);
            let index_of_args =
                push_option_vector_string_to_constants_pool(constants_pool, args);
            code_area.push(NEW);
            push_u32(code_area, index_of_type)?;
            push_u32(code_area, index_of_args)?;
        }
        Instruction::NONE => {
            code_area.push(NONE);
        }
        Instruction::PUSH(value) => {
            let index = push_value_to_constants_pool(constants_pool, value);
            code_area.push(PUSH);
            push_u32(code_area, index)?;
        }
        Instruction::REMOVE() => {
            code_area.push(REMOVE);
        }
        Instruction::STORE(i) => {
            let index = push_pointer_to_constants_pool(constants_pool, i);
            code_area.push(STORE);
            push_u32(code_area, index)?;
        }
        Instruction::STOREI() => {
            code_area.push(STOREI);
        }
        Instruction::SWAP() => {
            code_area.push(SWAP);
        }
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use std::fs;

    use vm_core::value::Value;

    use super::*;

    #[test]
    fn test_instructions_constants() {
        assert_eq!(NEW, 19);
        assert_eq!(NONE, 0);
    }

    #[test]
    fn test_encode_instruction() {
        let instruction = Instruction::PUSH(Value::Integer(89));
        let (mut constants_pool, mut code_area) = (ConstantPool::new(), Vec::new());
        encode_instructions(instruction, &mut constants_pool, &mut code_area).unwrap();
        assert!(constants_pool.contains(&89));
        assert!(code_area.contains(&PUSH));
        println!("{code_area:?}");
    }

    #[test]
    fn write() {
        let instruction = Instruction::PUSH(Value::Integer(89));
        let bytes = instructions_to_bytes(vec![instruction]).unwrap();
        fs::write("./test", bytes).unwrap();
        fs::remove_file("./test").unwrap();
    }
}
