use std::fmt::Display;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValueParseError {
    InvalidInteger(String),
    InvalidPointer(usize),
}

impl Display for ValueParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInteger(i) => write!(f, "Value Parse Integer Error: when parsing: {}", *i),
            Self::InvalidPointer(ptr) => {
                write!(f, "Value Parse Pointer Error: when parsing: {}", ptr)
            }
        }
    }
}

/// The whole, core Error of the whole VM.
/// 
/// provides:
///     - parse error,
///     - instruction error,
///     - memory error,
///     - common runtime error.
/// 
#[derive(Debug, Error)]
pub enum VirtualMachineError {
    #[error("Unknown Instruction: {0}")]
    UnknownInstruction(String),

    #[error("Divided by zero")]
    ZeroDivision,

    #[error("The stack is empty(length of it is 0)")]
    EmptyStack,

    #[error("Can not find the Onject in heap memory with index: {0}")]
    HeapOutOfIndex(usize),

    #[error("Use after free: heap index {0}")]
    UseAfterFree(usize),

    #[error("Heap slot is uninitialized: {0}")]
    HeapUninitialized(usize),

    #[error("Double Freed: {0}")]
    DoubleFree(usize),

    #[error("Type not match, expected {expected}, found {found}")]
    TypeNotMatch { expected: String, found: String },

    #[error("Unknown function is called, name: {0}")]
    UnknownFunctionCalling(String),

    #[error("Io exception: {0}")]
    Io(#[from] std::io::Error),

    #[error("Error to parse: {0}")]
    ParseValue(#[from] self::ValueParseError),

    #[error("Unable to deserialize this. Info: {0}")]
    DeserializePanic(String),

    #[error("Network Error")]
    NetworkError(String),

    #[error("Runtime exception: {0}")]
    RuntimeError(String),
}

pub type Result<OkType> = std::result::Result<OkType, VirtualMachineError>;
pub type ResultIgnoringOk = Result<()>;

#[derive(Debug, Error)]
pub enum BinaryProgramLoadError {
    #[error("Maybe file type not satisified: {0}")]
    FileTypeLoad(Box<dyn std::error::Error>),

    #[error("Error to write to file: {0}")]
    AccessToWrite(#[from] std::io::Error),
}
