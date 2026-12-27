//! Binary IR encoder/decoder using the runtime constant pool.
//! 
//! The core of parse the binary file.

use vm_core::{
    constant_pool::ConstantPool,
    error::{Result, VirtualMachineError},
    instruction::Instruction,
};

/// To mark a file as binary IR file.
pub(super) const FILE_MARKER: [u8; 5] = [0x56, 0x4d, 0x41, 0x53, 0x4d];

/// The final byte is <VERSION>.
/// Version 2 uses runtime constant-pool indexes for instruction operands.
pub(super) const VERSION: u8 = 0x02;

/// helper: generate constants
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

/// If we use it to write a number, to get it, please use [Reader::u32] or [read_u32].
fn write_u32(bytes: &mut Vec<u8>, value: usize) -> Result<()> {
    let value = u32::try_from(value).map_err(|_| {
        VirtualMachineError::RuntimeError(
            "constant pool or code area exceeds u32".to_string(),
        )
    })?;
    bytes.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

pub(super) fn instructions_to_bytes(
    instructions: Vec<Instruction>,
    constant_pool: &ConstantPool,
) -> Result<Vec<u8>> {
    let mut code_area = Vec::new();
    for instruction in instructions {
        encode_instruction(instruction, &mut code_area)?;
    }

    let constant_bytes = constant_pool.to_bytes()?;

    let mut result = Vec::new();
    result.extend_from_slice(&FILE_MARKER);
    result.push(VERSION);
    write_u32(&mut result, constant_bytes.len())?;
    result.extend(constant_bytes);
    write_u32(&mut result, code_area.len())?;
    result.extend(code_area);
    Ok(result)
}

fn encode_instruction(instruction: Instruction, code_area: &mut Vec<u8>) -> Result<()> {
    match instruction {
        Instruction::NONE => code_area.push(NONE),
        Instruction::COPY() => code_area.push(COPY),
        Instruction::CLEAR() => code_area.push(CLEAR),
        Instruction::REMOVE() => code_area.push(REMOVE),
        Instruction::PUSH(index) => {
            code_area.push(PUSH);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::SWAP() => code_area.push(SWAP),
        Instruction::ADD() => code_area.push(ADD),
        Instruction::MINUS() => code_area.push(MINUS),
        Instruction::MULTIPLE() => code_area.push(MULTIPLY),
        Instruction::DIVIDE() => code_area.push(DIVIDE),
        Instruction::CMP() => code_area.push(CMP),
        Instruction::JUMP(index) => {
            code_area.push(JUMP);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::JUMPIFTRUE(index) => {
            code_area.push(JUMPIFTRUE);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::CALL(index) => {
            code_area.push(CALL);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::EXIT() => code_area.push(EXIT),
        Instruction::STORE(index) => {
            code_area.push(STORE);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::LOAD(index) => {
            code_area.push(LOAD);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::STOREI() => code_area.push(STOREI),
        Instruction::LOADI() => code_area.push(LOADI),
        Instruction::NEW(type_index, args_index) => {
            code_area.push(NEW);
            code_area.extend_from_slice(&type_index.to_le_bytes());
            code_area.extend_from_slice(&args_index.to_le_bytes());
        }
        Instruction::COMMENT() => code_area.push(COMMENT),
        Instruction::FREE(index) => {
            code_area.push(FREE);
            code_area.extend_from_slice(&index.to_le_bytes());
        }
        Instruction::FREEI() => code_area.push(FREEI),
    }
    Ok(())
}

pub(super) fn instructions_from_bytes(
    bytes: &[u8],
) -> Result<(Vec<Instruction>, ConstantPool)> {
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

    let pool_len = read_u32(bytes, header_len)? as usize;
    let pool_start = header_len + 4;
    let pool_end = pool_start
        .checked_add(pool_len)
        .ok_or_else(|| decode_error("constant pool length overflow"))?;
    if pool_end > bytes.len() {
        return Err(decode_error("constant pool exceeds file size"));
    }
    let constant_pool = ConstantPool::from_bytes(&bytes[pool_start..pool_end])?;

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

    let mut code = Reader::new(&bytes[code_start..code_end]);
    let mut instructions = Vec::new();
    while code.remaining() > 0 {
        let opcode = code.u8()?;
        instructions.push(decode_instruction(opcode, &mut code)?);
    }

    Ok((instructions, constant_pool))
}

fn decode_instruction(opcode: u8, code: &mut Reader<'_>) -> Result<Instruction> {
    let instruction = match opcode {
        NONE => Instruction::NONE,
        COPY => Instruction::COPY(),
        CLEAR => Instruction::CLEAR(),
        REMOVE => Instruction::REMOVE(),
        PUSH => Instruction::PUSH(code.u32()?),
        SWAP => Instruction::SWAP(),
        ADD => Instruction::ADD(),
        MINUS => Instruction::MINUS(),
        MULTIPLY => Instruction::MULTIPLE(),
        DIVIDE => Instruction::DIVIDE(),
        CMP => Instruction::CMP(),
        JUMP => Instruction::JUMP(code.u32()?),
        JUMPIFTRUE => Instruction::JUMPIFTRUE(code.u32()?),
        CALL => Instruction::CALL(code.u32()?),
        EXIT => Instruction::EXIT(),
        STORE => Instruction::STORE(code.u32()?),
        LOAD => Instruction::LOAD(code.u32()?),
        STOREI => Instruction::STOREI(),
        LOADI => Instruction::LOADI(),
        NEW => Instruction::NEW(code.u32()?, code.u32()?),
        COMMENT => Instruction::COMMENT(),
        FREE => Instruction::FREE(code.u32()?),
        FREEI => Instruction::FREEI(),
        unknown => {
            return Err(VirtualMachineError::UnknownInstruction(format!(
                "opcode {unknown}"
            )));
        }
    };
    Ok(instruction)
}

/// serve for `constant pool` & `VERSION`, NOT code_area.
fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| decode_error("u32 field offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| decode_error("u32 field exceeds file size"))?;
    Ok(u32::from_le_bytes(slice.try_into().unwrap()))
}

fn decode_error(message: impl Into<String>) -> VirtualMachineError {
    VirtualMachineError::RuntimeError(format!("Invalid IR: {}", message.into()))
}

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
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

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
}

#[cfg(test)]
mod test {
    use std::rc::Rc;

    use vm_core::{
        constant_pool::Constant,
        value::Value,
    };

    use super::*;

    fn sample() -> (Vec<Instruction>, ConstantPool) {
        let mut pool = ConstantPool::new();
        let integer = pool.push(Constant::Value(Value::Integer(89)));
        let float = pool.push(Constant::Value(Value::Float(1.5)));
        let character = pool.push(Constant::Value(Value::Character(b'H')));
        let pointer = pool.push(Constant::Value(Value::Pointer(42)));
        let call = pool.push(Constant::from_str("print"));
        let jump = pool.push(Constant::Value(Value::Pointer(7)));
        let store = pool.push(Constant::Value(Value::Pointer(3)));
        let load = pool.push(Constant::Value(Value::Pointer(4)));
        let type_name = pool.push(Constant::from_str("string"));
        let args = pool.push(Constant::TypeArgs(Rc::from(vec![
            Rc::<str>::from("hello"),
            Rc::<str>::from("world"),
        ])));
        let empty_args = pool.push(Constant::TypeArgs(Rc::from(Vec::<Rc<str>>::new())));
        let free = pool.push(Constant::Value(Value::Pointer(5)));

        let instructions = vec![
            Instruction::PUSH(integer),
            Instruction::PUSH(float),
            Instruction::PUSH(character),
            Instruction::PUSH(pointer),
            Instruction::COPY(),
            Instruction::CLEAR(),
            Instruction::REMOVE(),
            Instruction::SWAP(),
            Instruction::ADD(),
            Instruction::MINUS(),
            Instruction::MULTIPLE(),
            Instruction::DIVIDE(),
            Instruction::CMP(),
            Instruction::JUMP(jump),
            Instruction::JUMPIFTRUE(jump),
            Instruction::CALL(call),
            Instruction::EXIT(),
            Instruction::STORE(store),
            Instruction::LOAD(load),
            Instruction::STOREI(),
            Instruction::LOADI(),
            Instruction::NEW(type_name, args),
            Instruction::NEW(type_name, empty_args),
            Instruction::NONE,
            Instruction::COMMENT(),
            Instruction::FREE(free),
            Instruction::FREEI(),
        ];
        (instructions, pool)
    }

    #[test]
    fn test_instructions_constants() {
        assert_eq!(NEW, 19);
        assert_eq!(NONE, 0);
    }

    #[test]
    fn round_trip() {
        let (instructions, pool) = sample();
        let bytes = instructions_to_bytes(instructions.clone(), &pool).unwrap();
        let (decoded, decoded_pool) = instructions_from_bytes(&bytes).unwrap();
        assert_eq!(decoded, instructions);
        assert_eq!(decoded_pool, pool);
    }

    #[test]
    fn free_encode_and_decode_test() {
        let (instructions, pool) = sample();
        let free_instructions: Vec<Instruction> = instructions
            .iter()
            .filter(|instruction| matches!(instruction, Instruction::FREE(_)))
            .cloned()
            .collect();
        let bytes = instructions_to_bytes(free_instructions.clone(), &pool).unwrap();
        let (decoded, _) = instructions_from_bytes(&bytes).unwrap();
        assert_eq!(decoded, free_instructions);
    }
}
