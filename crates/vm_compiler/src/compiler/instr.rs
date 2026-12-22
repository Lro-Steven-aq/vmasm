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
    value,
};

use super::constant_pool::*;
use super::decode::*;

/// To mark a file as binary ir file.
pub(super) const FILE_MARKER: [u8; 5] = [0x56, 0x4d, 0x41, 0x53, 0x4d];

/// The final byte is <VERSION>.
/// In VM version eq 1.11.0, the VERSION is 1.
pub(super) const VERSION: u8 = 0x02; // Update the IR version, the label-jump is a breaking change

/// Gen the constants for instructions.
macro_rules! gen_consts {
    ($($name:ident = $val:expr), * $(,)?) => {
        $(
            pub(super) const $name: u8 = $val;
        )*
    };
}
gen_consts! {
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
    FREE = 21,
    FREEI = 22,
}

/// Generate the types in the constant_pool.
gen_consts! {
    INTEGER = 0x00,
    CHARACTER = 0x01,
    POINTER = 0x02,
    FLOAT = 0x03,
    STRING = 0x04,
}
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

/// it also should return `RuntimeConstantPool`, avoiding parsing the `&[u8]` again.
pub(super) fn instructions_from_bytes(bytes: &[u8]) -> Result<Vec<Instruction>> {
    /// check the header/marker of the file
    let header_len = FILE_MARKER.len() + 1;
    if bytes.len() < header_len {
        return Err(decode_error("file is shorter than the header"));
    }
    if bytes[..FILE_MARKER.len()] != FILE_MARKER {
        return Err(decode_error("missing VMASM file marker"));
    }
    if bytes[FILE_MARKER.len()] != VERSION {
        return Err(decode_error(format!(
            "unsupported IR version {}, expected {}",
            bytes[FILE_MARKER.len()],
            VERSION
        )));
    }

    /// process constant_pool here.
    let pool_len = read_u32(bytes, header_len)? as usize;
    let pool_start = header_len + 4;
    let pool_end = pool_start
        .checked_add(pool_len)
        .ok_or_else(|| decode_error("constant pool length overflow"))?;
    if pool_end > bytes.len() {
        return Err(decode_error("constant pool exceeds file size"));
    }

    let code_len = read_u32(bytes, pool_end)? as usize;
    let code_start = pool_end
        .checked_add(4)
        .ok_or_else(|| decode_error("code area offset overflow"))?;
    let code_end = code_start
        .checked_add(code_len)
        .ok_or_else(|| decode_error("code area length overflow"))?;
    if code_end > bytes.len() {
        return Err(decode_error("code area exceeds file size"));
    }
    if code_end != bytes.len() {
        return Err(decode_error("trailing bytes after code area"));
    }

    // Constant offsets are absolute within the pool, including its 4-byte header.
    let constants = &bytes[header_len..pool_end];
    let mut code = Reader::new(&bytes[code_start..code_end]);
    let mut instructions = Vec::new();

    while code.remaining() > 0 {
        let opcode = code.u8()?;
        let instruction = decode_instruction(opcode, constants, &mut code)?;
        instructions.push(instruction);
    }

    Ok(instructions)
}


pub(super) fn decode_error(message: impl Into<String>) -> VirtualMachineError {
    VirtualMachineError::RuntimeError(format!("Invalid IR: {}", message.into()))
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
        Instruction::FREE(index) => {
            let index = push_pointer_to_constants_pool(constants_pool, index);
            code_area.push(FREE);
            push_u32(code_area, index);
        }
        Instruction::FREEI() => {
            code_area.push(FREEI);
        }
    }
    Ok(())
}

fn decode_instruction<'a>(
    opcode: u8, 
    constants: &[u8], 
    code: &mut Reader<'a>
) -> Result<Instruction> {
    let instruction = match opcode {
        NONE => Instruction::NONE,
        COPY => Instruction::COPY(),
        CLEAR => Instruction::CLEAR(),
        REMOVE => Instruction::REMOVE(),
        PUSH => {
            let index = code.u32()? as usize;
            Instruction::PUSH(value_from_constant(read_constant(constants, index)?)?)
        }
        SWAP => Instruction::SWAP(),
        ADD => Instruction::ADD(),
        MINUS => Instruction::MINUS(),
        MULTIPLY => Instruction::MULTIPLE(),
        DIVIDE => Instruction::DIVIDE(),
        CMP => Instruction::CMP(),
        JUMP => {
            let index = code.u32()? as usize;
            Instruction::JUMP(read_pointer_constant(constants, index)?)
        }
        JUMPIFTRUE => {
            let index = code.u32()? as usize;
            Instruction::JUMPIFTRUE(read_pointer_constant(constants, index)?)
        }
        CALL => {
            let index = code.u32()? as usize;
            Instruction::CALL(read_string_constant(constants, index)?)
        }
        EXIT => Instruction::EXIT(),
        STORE => {
            let index = code.u32()? as usize;
            Instruction::STORE(read_pointer_constant(constants, index)?)
        }
        LOAD => {
            let index = code.u32()? as usize;
            Instruction::LOAD(read_pointer_constant(constants, index)?)
        }
        STOREI => Instruction::STOREI(),
        LOADI => Instruction::LOADI(),
        NEW => {
            let type_index = code.u32()? as usize;
            let args_index = code.u32()? as usize;
            Instruction::NEW(
                read_string_constant(constants, type_index)?,
                read_optional_args(constants, args_index)?,
            )
        }
        COMMENT => Instruction::COMMENT(),
        FREE => {
            let index = code.u32()? as usize;
            Instruction::FREE(read_pointer_constant(constants, index)?)
        }
        FREEI => Instruction::FREEI(),
        unknown => {
            return Err(VirtualMachineError::UnknownInstruction(format!(
                "opcode {unknown}"
            )));
        }
    };
    Ok(instruction)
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

    #[test]
    fn round_trip() {
        let instructions = vec![
            Instruction::PUSH(Value::Integer(89)),
            Instruction::PUSH(Value::Float(1.5)),
            Instruction::PUSH(Value::Character(b'H')),
            Instruction::PUSH(Value::Pointer(42)),
            Instruction::COPY(),
            Instruction::CLEAR(),
            Instruction::REMOVE(),
            Instruction::SWAP(),
            Instruction::ADD(),
            Instruction::MINUS(),
            Instruction::MULTIPLE(),
            Instruction::DIVIDE(),
            Instruction::CMP(),
            Instruction::JUMP(7),
            Instruction::JUMPIFTRUE(8),
            Instruction::CALL("print".to_string()),
            Instruction::EXIT(),
            Instruction::STORE(3),
            Instruction::LOAD(4),
            Instruction::STOREI(),
            Instruction::LOADI(),
            Instruction::NEW(
                "string".to_string(),
                Some(vec!["hello".to_string(), "world".to_string()]),
            ),
            Instruction::NEW("string".to_string(), None),
            Instruction::NONE,
            Instruction::COMMENT(),
        ];

        let bytes = instructions_to_bytes(instructions.clone()).unwrap();
        let decoded = instructions_from_bytes(&bytes).unwrap();
        assert_eq!(decoded, instructions);
    }

    #[test]
    fn free_encode_and_decode_test() {
        let instruction = Instruction::FREE(0);
        let bytes = instructions_to_bytes(vec![instruction.clone()]).unwrap();
        let actual_value = instructions_from_bytes(&bytes).unwrap();
        assert_eq!(actual_value.len(), 1);
        assert_eq!(actual_value, vec![instruction]);
        assert!(
            match actual_value.first() {
                Some(&Instruction::FREE(0)) => true,
                _ => false
            }
        );
    }
}
