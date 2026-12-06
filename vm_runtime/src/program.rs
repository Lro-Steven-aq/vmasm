use std::{collections::HashMap, fs};

use log::debug;
use vm_core::{
    error::{BinaryProgramLoadError, Result, ResultIgnoringOk},
    instruction::Instruction,
    memory::Memory,
};

use crate::builtin::{Function, from_string_to_function};

pub struct Program {
    pc: usize,
    source: Vec<Instruction>,
    memory: Memory,
    functions: HashMap<String, Function>,

    debug: bool,
}

impl Program {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            pc: 0,
            source: instructions,
            memory: Memory::new(),
            functions: HashMap::new(),

            debug: false,
        }
    }

    pub fn set_debug(&mut self, debug: bool) {
        self.debug = debug;
    }

    pub fn get_cloned_memory(&self) -> Memory {
        self.memory.clone()
    }

    pub fn set_memory(&mut self, memory: Memory) {
        self.memory = memory;
    }

    fn fetch(&self) -> Instruction {
        match self.source.get(self.pc) {
            Some(v) => v.clone(),
            None => Instruction::NONE,
        }
    }

    /// Return: Is End Of Instructions?
    fn __step(&mut self) -> Result<bool> {
        let instruction = self.fetch();
        let mut jumped = false;
        match &instruction {
            Instruction::ADD() => self.memory.add()?,
            Instruction::CALL(name) => self.call_function(name)?,
            Instruction::CLEAR() => self.memory.clear()?,
            Instruction::COPY() => self.memory.copy()?,
            Instruction::DIVIDE() => self.memory.divide()?,
            Instruction::SWAP() => self.memory.swap()?,
            Instruction::CMP() => self.memory.cmp()?,
            Instruction::JUMP(block) => {
                self.memory.jump(block.clone(), &mut self.pc)?;
                jumped = true;
            }
            Instruction::JUMPIFTRUE(block) => {
                jumped = self.memory.jumpiftrue(block.clone(), &mut self.pc)?
            }
            Instruction::MINUS() => self.memory.minus()?,
            Instruction::MULTIPLE() => self.memory.multiply()?,
            Instruction::NONE => self.memory.none(),
            Instruction::PUSH(val) => self.memory.push(*val)?,
            Instruction::REMOVE() => self.memory.remove()?,
            Instruction::EXIT() => {
                self.memory.exit();
                return Ok(true);
            }
            Instruction::STORE(index) => self.memory.store(*index)?,
            Instruction::LOAD(index) => self.memory.load(*index)?,
            Instruction::STOREI() => self.memory.storei()?,
            Instruction::LOADI() => self.memory.loadi()?,
            Instruction::NEW(type_name, args) => self.memory.new_object(type_name, args)?,
            Instruction::COMMENT() => { /*ignored */ }
        }
        self.debug(&instruction);

        self.update_pc(jumped);

        if self.pc <= self.source.len() {
            Ok(false)
        } else {
            Ok(true)
        }
    }

    pub fn execute(&mut self) -> ResultIgnoringOk {
        loop {
            let is_eoi = self.__step()?;
            if is_eoi {
                break Ok(());
            }
        }
    }

    fn update_pc(&mut self, jumped: bool) {
        if !jumped {
            self.pc += 1;
        }
    }

    pub fn step(&mut self) -> ResultIgnoringOk {
        self.__step()?;
        Ok(())
    }

    pub fn save_ir_to_disk(
        &self,
        file_name: &str,
    ) -> std::result::Result<(), BinaryProgramLoadError> {
        let bytes = postcard::to_stdvec(&self.source)?;
        fs::write(file_name, bytes)?;
        Ok(())
    }

    pub fn load_from_disk(path: &str) -> std::result::Result<Self, BinaryProgramLoadError> {
        let bytes = fs::read(path)?;
        let instructions = postcard::from_bytes::<Vec<Instruction>>(&bytes)?;
        let program = Program::new(instructions);
        Ok(program)
    }

    fn debug(&self, instruction: &Instruction) {
        if self.debug && !matches!(instruction, &Instruction::NONE) {
            debug!("{:?}", self.memory);
        }
    }

    fn resolve_function(&mut self, name: &str) -> ResultIgnoringOk {
        if self.functions.contains_key(name) {
            return Ok(());
        }

        let mut function = from_string_to_function(name);
        function.recover(&mut self.memory)?;
        self.functions.insert(name.to_string(), function);
        Ok(())
    }

    fn call_function(&mut self, name: &str) -> ResultIgnoringOk {
        self.resolve_function(name)?;
        let function = self.functions.get(name).cloned().ok_or_else(|| {
            vm_core::error::VirtualMachineError::UnknownFunctionCalling(name.to_string())
        })?;
        function.call(&mut self.memory)
    }

    pub fn recover_functions(&mut self) -> ResultIgnoringOk {
        let mut names = Vec::new();
        for instruction in &self.source {
            if let Instruction::CALL(func) = instruction {
                names.push(func.clone());
            }
        }

        for name in names {
            self.resolve_function(&name)?;
        }
        Ok(())
    }

    pub fn reset_pc(&mut self) {
        self.pc = 0;
    }

    pub fn set_pc(&mut self, pc: usize) {
        self.pc = pc;
    }

    pub fn current_pc(&self) -> usize {
        self.pc
    }

    pub fn current_memory(&self) -> &Memory {
        &self.memory
    }

    pub fn current_memory_mut(&mut self) -> &mut Memory {
        &mut self.memory
    }

    pub fn set_instructions(&mut self, instructions: Vec<Instruction>) {
        self.source = instructions;
        self.functions.clear();
    }

    // pub fn filter_none(&mut self) {
    //     let mut instructions = Vec::new();
    //     for instruction in &self.source {
    //         if !matches!(instruction, &Instruction::NONE) {
    //             instructions.push(instruction.clone());
    //         }
    //     }
    //     self.source = instructions;
    // }

    pub fn is_empty(&mut self) -> bool {
        // self.filter_none();
        self.source.is_empty()
    }
}
