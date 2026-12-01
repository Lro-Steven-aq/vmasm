use serde::{Deserialize, Serialize};

use crate::{builtin::{Function}, control::Block, value};




#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Instruction {
    NONE,

    COPY(),
    CLEAR(),
    REMOVE(),
    PUSH(value::Value),
    SWAP(),

    //

    ADD(),
    MINUS(),
    MULTIPLE(),
    DIVIDE(),

    // Compare: eq=0, gt=1, lt=-1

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
    NEW(String, Option<Vec<String>>),

    COMMENT(), // 注释指令
}
/*
    

*/