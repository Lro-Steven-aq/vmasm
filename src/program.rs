use std::fs;

use anyhow::Ok;
use log::debug;

use crate::{instruction::Instruction, memory::Memory};



pub struct Program {
    pc: usize,
    source: Vec<Instruction>,
    pub memory: Memory,

    debug: bool
}


impl Program {

    pub fn new(instructions: Vec<Instruction>) -> Self {
        let mut memory = Memory::new();

        // 预扫描 typedef 定义，把构造体注册到 Memory。
        let mut index = 0;
        while index < instructions.len() {
            if let Instruction::TYPEDEF(name) = &instructions[index] {
                let body_start = index + 1;
                let mut body_end = body_start;
                while body_end < instructions.len()
                    && !matches!(&instructions[body_end], Instruction::ENDTYPEDEF())
                {
                    body_end += 1;
                }
                memory.register_typedef(
                    name.clone(),
                    instructions[body_start..body_end].to_vec(),
                );
                index = body_end;
            }
            index += 1;
        }

        Self { 
            pc: 0, 
            source: instructions, 
            memory: memory,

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
    fn __execute(&mut self) -> bool {
        let instruction = self.fetch();
        let mut jumped = false;
        match instruction.clone() {
            Instruction::ADD() => self.memory.add(),
            Instruction::CALL(function) => self.memory.call(function),
            Instruction::CLEAR() => self.memory.clear(),
            Instruction::COPY() => self.memory.copy(),
            Instruction::DIVIDE() => self.memory.divide(),
            Instruction::CMP() => self.memory.cmp(),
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
            Instruction::EXIT() => {
                self.memory.exit();
                return true;
            }
            Instruction::STORE(index) => self.memory.store(index),
            Instruction::LOAD(index) => self.memory.load(index),
            Instruction::STOREI() => self.memory.storei(),
            Instruction::LOADI() => self.memory.loadi(),
            Instruction::NEW(type_name) => self.new_heap_object(&type_name),
            Instruction::TYPEDEF(_) => {
                self.define_type();
            }
            Instruction::ENDTYPEDEF() => self.memory.none(),
        }
        self.debug(instruction.clone());
        
        self.update_pc(jumped);
        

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

    fn update_pc(&mut self, jumped: bool) {
        if !jumped {
            self.pc += 1;
        }
    }

    fn define_type(&mut self) {
        // 定义体不应作为普通代码执行，直接跳到 ENDTYPEDEF 之后。
        let mut end = self.pc + 1;
        while end < self.source.len() && !matches!(&self.source[end], Instruction::ENDTYPEDEF()) {
            end += 1;
        }
        self.pc = end;
    }

    pub fn save_ir_to_disk(&self, file_name: &str) -> Result<(), anyhow::Error> {
        let bytes = postcard::to_stdvec(&self.source)?;
        fs::write(file_name, bytes)?;
        Ok(())
    }

    pub fn load_from_disk(path: &str) -> Result<Self, anyhow::Error> {
        let bytes = fs::read(path)?;
        let instructions = postcard::from_bytes::<Vec<Instruction>>(&bytes)?;
        let program = Program::new(instructions);
        Ok(program)
    }

    fn debug(&self, instruction: Instruction) {
        if self.debug && !matches!(instruction, Instruction::NONE) {
            debug!("{:?}", self.memory);
        }
    }

    pub fn recover_functions(&mut self) {
        for instruction in self.source.iter_mut() {
            if let Instruction::CALL(f) = instruction {
                if f.func.is_none() {
                    f.recover(&mut self.memory);
                }
            }
        }
    }

    /// 内建类型走类型注册表；typedef 类型执行其构造体，并把字段打包成堆对象。
    fn new_heap_object(&mut self, type_name: &str) {
        let body = self.memory.get_typedef(type_name).cloned();

        let Some(body) = body else {
            self.memory.new_object(type_name);
            return;
        };

        let base = self.memory.stack.len();
        let mut constructor = Program::new(body);
        let caller_memory = std::mem::replace(&mut self.memory, Memory::new());
        constructor.set_memory(caller_memory);
        constructor.recover_functions();
        constructor.execute();

        let mut memory = constructor.get_cloned_memory();
        let fields = if memory.stack.len() > base {
            memory.stack.split_off(base)
        } else {
            Vec::new()
        };
        memory.new_typedef_object(type_name, fields);
        self.memory = memory;
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;
    use crate::value::{HeapValue, Value};

    #[test]
    fn typedef_builds_heap_record() {
        let source = "\
typedef NewType
new string
new string
endtypedef
new NewType";
        let mut program = Program::new(parse(source));
        program.execute();

        assert_eq!(program.memory.stack.last(), Some(&Value::Pointer(2)));
        match program.memory.heap.get(&2) {
            Some(HeapValue::Object(object)) => assert_eq!(object.type_name(), "typedef"),
            other => panic!("expected typedef object, got {other:?}"),
        }
    }
}