use serde::{Deserialize, Serialize};

use crate::Index;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Instruction {
    NONE,

    COPY(),
    CLEAR(),
    REMOVE(),
    PUSH(Index),
    SWAP(),

    //
    ADD(),
    MINUS(),
    MULTIPLE(),
    DIVIDE(),

    // Compare: eq=0, gt=1, lt=-1
    CMP(),

    //
    JUMP(Index),
    JUMPIFTRUE(Index),
    CALL(Index),

    EXIT(),

    /// Heap Memory.
    STORE(Index),
    LOAD(Index),

    /// Indirect heap access: address comes from the stack.
    STOREI(),
    LOADI(),

    /// Create a heap object by type name, push Pointer(addr).
    NEW(Index, Index),

    COMMENT(), // 注释指令

    /// Load from memory.
    FREE(Index),
    FREEI(),
}
/*


*/
