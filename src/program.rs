use std::collections::HashMap;

use crate::{instruction::Instruction, memory::Memory};



#[derive(Debug)]
pub struct Program {
    pc: i32,
    source: Vec<Instruction>,
    memory: Memory
}


impl Program {

    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self { 
            pc: 0, 
            source: instructions, 
            memory: Memory::new() 
        }
    }
    
    pub fn fetch() {

    }

    pub fn decode() {

    }

    pub fn execute() {

    }

    pub fn update_pc() {
        
    }
}