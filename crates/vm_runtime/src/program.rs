use std::{collections::HashMap, fs};

use log::{debug, error};
use vm_core::{
    constant_pool::{Constant, ConstantPool},
    error::{BinaryProgramLoadError, Result, ResultIgnoringOk, VirtualMachineError},
    instruction::Instruction,
    memory::Memory,
    value::Value,
    Index,
};

use crate::builtin::{Function, from_string_to_function};

/// The Unit Executable And Controllable Struct.
/// The Core Struct. 
/// it stands for a executable ir code set and it's metadata.
pub struct Program {
    pc: usize,
    source: Vec<Instruction>,
    constant_pool: ConstantPool,
    memory: Memory,
    functions: HashMap<String, Function>,

    debug: bool,
}

impl Program {
    pub fn new(instructions: Vec<Instruction>, constant_pool: ConstantPool) -> Self {
        Self {
            pc: 0,
            source: instructions,
            constant_pool,
            memory: Memory::new(),
            functions: HashMap::new(),

            debug: false,
        }
    }

    /// expose it to `vm_debugger` crate.
    pub fn set_debug(&mut self, debug: bool) {
        self.debug = debug;
    }

    /// expose it for the Memory of User's Function. 
    pub fn get_cloned_memory(&self) -> Memory {
        self.memory.clone()
    }

    /// expose it for the Memory of User's Function. 
    pub fn set_memory(&mut self, memory: Memory) {
        self.memory = memory;
    }

    fn fetch(&self) -> Instruction {
        match self.source.get(self.pc) {
            Some(v) => v.clone(),
            None => Instruction::NONE,
        }
    }

    fn constant(&self, index: Index) -> Result<&Constant> {
        self.constant_pool
            .get_checked(index)
            .ok_or_else(|| VirtualMachineError::RuntimeError(format!(
                "Constant index {index} is out of bounds"
            )))
    }

    fn constant_string(&self, index: Index) -> Result<String> {
        match self.constant(index)? {
            Constant::String(value) => Ok(value.to_string()),
            _ => Err(VirtualMachineError::RuntimeError(format!(
                "Constant {index} is not a string"
            ))),
        }
    }

    fn constant_value(&self, index: Index) -> Result<Value> {
        match self.constant(index)? {
            Constant::Value(value) => Ok(*value),
            Constant::Integer(value) => Ok(Value::Integer(*value)),
            _ => Err(VirtualMachineError::RuntimeError(format!(
                "Constant {index} is not a value"
            ))),
        }
    }

    fn constant_index(&self, index: Index) -> Result<usize> {
        match self.constant(index)? {
            Constant::Value(Value::Integer(value)) => Ok(*value as usize),
            Constant::Value(Value::Pointer(value)) => Ok(*value),
            Constant::Integer(value) => Ok(*value as usize),
            _ => Err(VirtualMachineError::RuntimeError(format!(
                "Constant {index} is not an index"
            ))),
        }
    }

    fn constant_args(&self, index: Index) -> Result<Option<Vec<String>>> {
        match self.constant(index)? {
            Constant::TypeArgs(values) => Ok(Some(
                values.iter().map(|value| value.to_string()).collect(),
            )),
            _ => Err(VirtualMachineError::RuntimeError(format!(
                "Constant {index} is not TypeArgs"
            ))),
        }
    }

    /// ## Returns: Is End Of Instructions?
    /// (private implementation)
    fn __step(&mut self, instruction: &Instruction) -> Result<bool> {
        let mut jumped = false;
        match &instruction {
            Instruction::ADD() => self.memory.add()?,
            Instruction::CALL(index) => {
                let name = self.constant_string(*index)?;
                self.call_function(&name)?;
            }
            Instruction::CLEAR() => self.memory.clear()?,
            Instruction::COPY() => self.memory.copy()?,
            Instruction::DIVIDE() => self.memory.divide()?,
            Instruction::SWAP() => self.memory.swap()?,
            Instruction::CMP() => self.memory.cmp()?,
            Instruction::JUMP(index) => {
                let target = self.constant_index(*index)?;
                self.memory.jump(target, &mut self.pc)?;
                jumped = true;
            }
            Instruction::JUMPIFTRUE(index) => {
                let target = self.constant_index(*index)?;
                jumped = self.memory.jumpiftrue(target, &mut self.pc)?
            }
            Instruction::MINUS() => self.memory.minus()?,
            Instruction::MULTIPLE() => self.memory.multiply()?,
            Instruction::NONE => self.memory.none(),
            Instruction::PUSH(index) => {
                let value = self.constant_value(*index)?;
                self.memory.push(value)?;
            }
            Instruction::REMOVE() => self.memory.remove()?,
            Instruction::EXIT() => {
                self.memory.exit();
                return Ok(true);
            }
            Instruction::STORE(index) => {
                let heap_index = self.constant_index(*index)?;
                self.memory.store(heap_index)?;
            }
            Instruction::LOAD(index) => {
                let heap_index = self.constant_index(*index)?;
                self.memory.load(heap_index)?;
            }
            Instruction::STOREI() => self.memory.storei()?,
            Instruction::LOADI() => self.memory.loadi()?,
            Instruction::NEW(type_index, args_index) => {
                let type_name = self.constant_string(*type_index)?;
                let args = self.constant_args(*args_index)?;
                self.memory.new_object(&type_name, &args)?;
            }
            Instruction::COMMENT() => { /*ignored */ }
            Instruction::FREE(index) => {
                let heap_index = self.constant_index(*index)?;
                self.memory.free(heap_index)?;
            }
            Instruction::FREEI() => self.memory.freei()?,
        }
        self.debug(instruction);

        self.update_pc(jumped);

        if self.pc <= self.source.len() {
            Ok(false)
        } else {
            Ok(true)
        }
    }

    /// runs all of the `instructions`
    pub fn execute(&mut self) -> ResultIgnoringOk {
        loop {
            let is_eoi = self.__step(&self.fetch())?;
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

    pub fn step(&mut self) -> Result<bool> {
        self.__step(&self.fetch())
    }

    /// also: save the compiled code.  
    /// In Version 1.11.0, it hasn't have any compatibility!  
    /// it means that neo-build vm_runtime have no ability to run the binary code(even it can run in previous version).  
    /// But we can make sure the source(*.vmasm) is compatible.  
    /// For example, you write VMASM in the version 1.9, you can compile it and run it again in the latest version!   
    pub fn save_ir_to_disk(
        &self,
        file_name: &str,
    ) -> std::result::Result<(), BinaryProgramLoadError> {
        let bytes = match vm_compiler::compile(self.source.clone(), self.constant_pool.clone()) {
            Ok(bytes) => {
                bytes
            },
            Err(e) => {
                error!("compilation error: {e}!!");
                panic!();
            },
        };
        match fs::write(file_name, bytes) {
            Ok(_) => {},
            Err(e) => {
                return Err(BinaryProgramLoadError::AccessToWrite(e));
            },
        }
        Ok(())
    }

    /// also: load from the disk as Instructions (Vec\<Instruction\>)  
    /// In Version 1.11.0, it hasn't have any compatibility!  
    /// it means that neo-build vm_runtime have no ability to run the binary code(even it can run in previous version).  
    /// But we can make sure the source(*.vmasm) is compatible.  
    /// For example, you write VMASM in the version 1.9, you can compile it and run it again in the latest version!   
    pub fn load_from_disk(path: &str) -> std::result::Result<Self, BinaryProgramLoadError> {
        let bytes = fs::read(path)?;
        let (instructions, constant_pool) = match vm_compiler::load(&bytes) {
            Ok(program) => program,
            Err(e) => {
                error!("Error: {e}");
                panic!();
            },
        };
        let program = Program::new(instructions, constant_pool);
        Ok(program)
    }

    /// Debug mode is taking a peek of memory.
    fn debug(&self, instruction: &Instruction) {
        if self.debug && !matches!(instruction, &Instruction::NONE) {
            debug!("{:?}", self.memory);
        }
    }

    /// check the function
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

    /// try to recover each function.
    pub fn recover_functions(&mut self) -> ResultIgnoringOk {
        let mut names = Vec::new();
        for instruction in &self.source {
            if let Instruction::CALL(index) = instruction {
                names.push(self.constant_string(*index)?);
            }
        }

        for name in names {
            self.resolve_function(&name)?;
        }
        Ok(())
    }

}

/// For `vm_debugger`, 
/// we need to expose these API.
impl Program {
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

    pub fn set_instructions(&mut self, instructions: Vec<Instruction>, constant_pool: ConstantPool) {
        self.source = instructions;
        self.constant_pool = constant_pool;
        self.functions.clear();
    }

    #[deprecated]
    pub fn is_empty(&mut self) -> bool {
        // self.filter_none();
        self.source.is_empty()
    }

    pub fn instructions_length(&self) -> usize {
        self.source.len()
    }

    pub fn get_instructions(&self) -> Vec<Instruction> {
        self.source.clone()
    }
}