use serde::{Deserialize, Serialize};

use crate::{builtin::BuiltinFunction, control::{Block, Condition}, value};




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

    //

    JUMP(Block),
    JUMPIFTRUE(Block),
    CALL(BuiltinFunction),


}
/*
    

*/