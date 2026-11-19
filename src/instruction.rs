use crate::{control::{Block, Condition}, value::Value};




#[derive(Debug)]
pub enum Instruction {
    NONE,

    MOVE(Box<dyn Value>),
    COPY(),
    CLEAR(),
    REMOVE(),

    //

    ADD(Box<dyn Value>),
    MINUS(Box<dyn Value>),
    MULTIPLE(Box<dyn Value>),
    DEVIDE(Box<dyn Value>),

    //

    JUMP(Option<Condition>, Block),



}


// ///
// /// [Opcode, Argument1, Argument2]
// #[derive(Debug)]
// pub enum Instruction {
//     NONE,

//     MOVE,
//     COPY,
//     CLEAR,
//     REMOVE,

//     //

//     ADD,
//     MINUS,
//     MULTIPLE,
//     DEVIDE,

//     //

//     JUMP,



// }