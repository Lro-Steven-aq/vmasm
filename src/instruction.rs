use crate::{builtin::BuiltinFunction, control::{Block, Condition}, value};




#[derive(Debug)]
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

    JUMP(Option<Condition>, Block),
    CALL(BuiltinFunction),


}
/*
    

*/