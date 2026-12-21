use serde::{Deserialize, Serialize};

use crate::{control::StartPc, value};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    JUMP(StartPc),
    JUMPIFTRUE(StartPc),
    CALL(String),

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

    /// Load from memory.
    FREE(usize),
    FREEI(),
}
/*


*/
