use serde::{Deserialize, Serialize};

use crate::{builtin::{Function}, control::Block, value};




#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Instruction {
    NONE,

    COPY(),
    CLEAR(),
    REMOVE(),
    PUSH(Box<value::Value>),

    //

    ADD(),
    MINUS(),
    MULTIPLE(),
    DIVIDE(),

    // CMP

    CMP(),

    //

    JUMP(Block),
    JUMPIFTRUE(Block),
    CALL(Function),

    EXIT(),



    /// Heap Memory.
    STORE(usize),
    LOAD(usize),

    /// Indirect heap access: address comes from the stack.
    STOREI(),
    LOADI(),

    /// Create a heap object by type name, push Pointer(addr).
    NEW(String),
    TYPEDEF(String),
    ENDTYPEDEF(),

}
/*
    

*/