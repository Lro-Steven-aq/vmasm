use serde::{Deserialize, Serialize};

use crate::{builtin::BuiltinFunction, control::Block, value};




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
    CALL(BuiltinFunction),

    EXIT(),



    /// Heap Memory.
    STORE(usize),
    LOAD(usize),

    /// Indirect heap access: address comes from the stack.
    STOREI(),
    LOADI(),

}
/*
    

*/