//! The main place to manage the memory.
//! 
//! Provide a general enter of the operator, 
//! can be directly `memory.add()` to take action to the memory. 
//! And it's a mapping of IR. 

mod heap;
mod stack;

use serde::{Deserialize, Serialize};

use crate::{
    control::{StartPc}, error::{Result, ResultIgnoringOk, VirtualMachineError}, value::{HeapValue, Value},
};

pub use heap::HeapMemory;
pub use stack::StackMemory;
///
/// Memory.0: 栈内存。
/// Memory.1: 堆内存。
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Memory {
    pub stack: StackMemory,
    pub heap: HeapMemory,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            stack: StackMemory::new(), // pre-allocate.
            heap: HeapMemory::new(),
        }
    }

    fn __pop(&mut self) -> Result<Value> {
        match self.stack.pop() {
            Some(v) => Ok(v),
            None => Err(VirtualMachineError::EmptyStack),
        }
    }

    pub fn pop(&mut self) -> Result<Value> {
        self.__pop()
    }

    pub fn add(&mut self) -> Result<()> {
        let x = self.__pop()?;
        let y = self.__pop()?;
        self.stack.push(x + y);
        Ok(())
    }

    pub fn minus(&mut self) -> Result<()> {
        let x = self.__pop()?;
        let y = self.__pop()?;
        self.stack.push(x - y);
        Ok(())
    }

    pub fn multiply(&mut self) -> Result<()> {
        let x = self.__pop()?;
        let y = self.__pop()?;
        self.stack.push(x * y);
        Ok(())
    }

    pub fn divide(&mut self) -> Result<()> {
        let x = self.__pop()?;
        let y = self.__pop()?;
        if y.is_zero() {
            return Err(VirtualMachineError::ZeroDivision);
        }
        self.stack.push(x / y);
        Ok(())
    }

    pub fn cmp(&mut self) -> Result<()> {
        let x = self.__pop()?;
        let y = self.__pop()?;
        if x < y {
            self.stack.push(Value::Integer(-1));
        } else if x > y {
            self.stack.push(Value::Integer(1));
        } else {
            self.stack.push(Value::Integer(0));
        }
        Ok(())
    }

    pub fn copy(&mut self) -> ResultIgnoringOk {
        let val = match self.stack.last().cloned() {
            Some(v) => v,
            None => return Err(VirtualMachineError::EmptyStack),
        };
        self.stack.push(val);
        Ok(())
    }

    pub fn clear(&mut self) -> ResultIgnoringOk {
        self.stack.clear();
        self.heap.clear();
        Ok(())
    }

    pub fn remove(&mut self) -> ResultIgnoringOk {
        self.__pop()?;
        Ok(())
    }

    pub fn push(&mut self, val: Value) -> ResultIgnoringOk {
        self.stack.push(val);
        Ok(())
    }

    pub fn jump(&mut self, start_pc: StartPc, pc: &mut usize) -> ResultIgnoringOk {
        *pc = start_pc;
        Ok(())
    }

    pub fn jumpiftrue(&mut self, block: StartPc, pc: &mut usize) -> Result<bool> {
        // true
        let val = if self.__pop()? != Value::Integer(0) {
            self.jump(block, pc)?;
            true
        } else {
            false
        };
        Ok(val)
    }

    pub fn swap(&mut self) -> ResultIgnoringOk {
        let x = self.__pop()?;
        let y = self.__pop()?;
        self.stack.push(x);
        self.stack.push(y);
        Ok(())
    }

    pub fn exit(&mut self) {}

    pub fn none(&self) {}

    pub fn store(&mut self, index: usize) -> ResultIgnoringOk {
        let v = self.__pop()?;

        self.heap.set(index, v.into())?;
        Ok(())
    }

    pub fn load(&mut self, index: usize) -> ResultIgnoringOk {
        let v = match self.heap.get(index) {
            Ok(HeapValue::StackValue(v)) => v,
            Ok(HeapValue::Object(_)) => Value::Pointer(index),
            Ok(HeapValue::Uninitialized) | Ok(HeapValue::Freed) => {
                unreachable!("heap.get must reject guarded slots")
            }
            Err(error) => return Err(error),
        };
        self.stack.push(v);
        Ok(())
    }

    pub fn storei(&mut self) -> ResultIgnoringOk {
        let value = self.__pop()?;
        let index = self.__pop()?;
        if index < Value::Integer(0) {
            return Err(VirtualMachineError::RuntimeError(format!(
                "Negative index: {}",
                index.as_i32()
            )));
        }
        let index = match index {
            Value::Integer(i) => i,
            Value::Character(ch) => ch as i32,
            Value::Pointer(ptr) => ptr as i32,
            Value::Float(f) => f as i32,
        } as usize;

        self.heap.set(index, value.into())?;
        Ok(())
    }

    pub fn loadi(&mut self) -> ResultIgnoringOk {
        let index = self.__pop()?;
        if index < Value::Integer(0) {
            return Err(VirtualMachineError::RuntimeError(format!(
                "Negative index: {}",
                index.as_i32()
            )));
        }
        let index = if let Value::Integer(i) = index { i } else { 0 } as usize;
        let value = match self.heap.get(index) {
            Ok(va) => va.as_value(index),
            Err(error) => return Err(error),
        };
        self.stack.push(value);
        Ok(())
    }

    /// 按类型名创建堆对象，并把指针压栈。
    pub fn new_object(&mut self, type_name: &str, args: &Option<Vec<String>>) -> ResultIgnoringOk {
        let args = args.clone().unwrap_or_default();
        match crate::types::deserialize(type_name, args) {
            Ok(object) => {
                let index = self.allocate();
                self.heap.set(index, HeapValue::Object(object))?;
                self.stack.push(Value::Pointer(index));
            }
            Err(e) => {
                return Err(VirtualMachineError::RuntimeError(format!(
                    "Type missing, maybe it hasn't been registered: {e}"
                )));
            }
        }
        Ok(())
    }

    /// A simple wrapper of HeapMemory.  
    /// Use given index, and free it.
    pub fn free(&mut self, index: usize) -> ResultIgnoringOk {
        self.heap.free(index)?;
        Ok(())
    }

    /// Just like `storei`/`loadi`, 
    /// it free the memory indirectly.
    pub fn freei(&mut self) -> ResultIgnoringOk {
        let value = self.pop()?;
        let index = match value {
            Value::Integer(int) => int as usize,
            Value::Pointer(ptr) => ptr,
            typ => return Err(VirtualMachineError::TypeNotMatch { 
                expected: "Value::Integer".to_string(), 
                found: format!("{typ}") 
            })
        };
        self.free(index)
    }
}

impl Memory {

    fn allocate(&mut self) -> usize {
        self.heap.allocate()
    }

    /// additional functions for registry:
    pub fn pop_or_default(&mut self) -> Value {
        self.stack.pop().unwrap_or_default()
    }
}

#[cfg(test)]
#[allow(unused)]
mod tests {
    use super::*;

    #[test]
    fn new_string_object_pushes_pointer() {
        let mut memory = Memory::new();
        memory.new_object("string", &None);

        assert_eq!(memory.stack.last(), Some(&Value::Pointer(0)));
        assert!(matches!(memory.heap.get(0), Ok(HeapValue::Object(_))));
    }

    #[test]
    fn load_object_returns_pointer() {
        let mut memory = Memory::new();
        memory.new_object("string", &None);
        memory.pop_or_default();

        memory.load(0);
        assert_eq!(memory.stack.last(), Some(&Value::Pointer(0)));
    }
}
