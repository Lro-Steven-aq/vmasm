use std::fs;

use anyhow::Ok;
use serde::{Deserialize, Serialize};

use crate::{instruction::Instruction, memory::Memory};



#[derive(Debug, Serialize, Deserialize)]
pub struct Program {
    name: String,
    pc: usize,
    source: Vec<Instruction>,
    memory: Memory
}


impl Program {

    pub fn new(instructions: Vec<Instruction>, name: &str) -> Self {
        Self { 
            name: String::from(name),
            pc: 0, 
            source: instructions, 
            memory: Memory::new() 
        }
    }
    
    fn fetch(&self) -> Instruction {
        match self.source.get(self.pc) {
            Some(v) => v.clone(),
            None => Instruction::NONE,
        }
    }

    /// Return: Is End Of Instructions?
    fn __execute(&mut self) -> bool {
        let instruction = self.fetch();
        let mut jumped = false;
        match instruction {
            Instruction::ADD() => self.memory.add(),
            Instruction::CALL(function) => self.memory.call(function),
            Instruction::CLEAR() => self.memory.clear(),
            Instruction::COPY() => self.memory.copy(),
            Instruction::DIVIDE() => self.memory.divide(),
            Instruction::JUMP(block) => {
                self.memory.jump(block, &mut self.pc);
                jumped = true;
            }
            Instruction::JUMPIFTRUE(block) => jumped = self.memory.jumpiftrue(block, &mut self.pc),
            Instruction::MINUS() => self.memory.minus(),
            Instruction::MULTIPLE() => self.memory.multiply(),
            Instruction::NONE => self.memory.none(),
            Instruction::PUSH(val) => self.memory.push(val),
            Instruction::REMOVE() => self.memory.remove(),
        }
        if !jumped {
            self.update_pc();
        }

        if self.pc <= self.source.len() {
            false
        } else {
            true
        }
    }

    pub fn execute(&mut self) {
        loop {
            let is_eoi = self.__execute();
            if is_eoi {
                break;
            }
        }
    }

    fn update_pc(&mut self) {
        self.pc += 1;
    }

    pub fn save_ir_to_disk(&self) -> Result<(), anyhow::Error> {
        let bytes = postcard::to_stdvec(self)?;
        let mut path = self.name.clone();
        path.push_str(".ir");
        fs::write(path, bytes)?;
        Ok(())
    }

    pub fn load_from_disk(path: &str) -> Result<Self, anyhow::Error> {
        let bytes = fs::read(path)?;
        let program: Self = postcard::from_bytes(&bytes)?;
        Ok(program)
    }

}