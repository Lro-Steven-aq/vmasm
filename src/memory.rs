
use std::collections::BTreeMap;

use log::error;
use serde::{Deserialize, Serialize};

use crate::{
    builtin::Function, control::Block, instruction::Instruction, types::{Object, Printable, typedef::TypedefObject}, value::{HeapValue, Value},
};


///
/// Memory.0: 栈内存。
/// Memory.1: 堆内存。
/// Memory.2: typedef 类型注册表。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Memory {
    pub stack: Vec<Value>,
    pub heap: BTreeMap<usize, HeapValue>,
    pub typedefs: BTreeMap<String, Vec<Instruction>>,
}


impl Memory {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            heap: BTreeMap::new(),
            typedefs: BTreeMap::new(),
        }
    }

    fn pop_or_default(&mut self) -> Value {
        self.stack.pop().unwrap_or_default()
    }

    pub fn add(&mut self) {
        let x = self.pop_or_default();
        let y = self.pop_or_default();
        self.stack.push(x + y);
    }

    pub fn minus(&mut self) {
        let x = self.pop_or_default();
        let y = self.pop_or_default();
        self.stack.push(x - y);
    }

    pub fn multiply(&mut self) {
        let x = self.pop_or_default();
        let y = self.pop_or_default();
        self.stack.push(x * y);
    }

    pub fn divide(&mut self) {
        let x = self.pop_or_default();
        let y = self.pop_or_default();
        self.stack.push(x / y);
    }

    pub fn cmp(&mut self) {
        let x = self.pop_or_default();
        let y = self.pop_or_default();
        if x < y {
            self.stack.push(Value::Integer(-1));
        } else if x > y {
            self.stack.push(Value::Integer(1));
        } else {
            self.stack.push(Value::Integer(0));
        }
    }

    pub fn copy(&mut self) {
        self.stack.push(self.stack.last().cloned().unwrap_or_default());
    }

    pub fn clear(&mut self) {
        self.stack.clear();
    }

    pub fn remove(&mut self) {
        self.pop_or_default();
    }

    pub fn push(&mut self, val: Box<Value>) {
        self.stack.push(*val);
    }

    pub fn jump(&mut self, block: Block, pc: &mut usize) {
        *pc = block.start_pc;
    }

    pub fn jumpiftrue(&mut self, block: Block, pc: &mut usize) -> bool {
        // true
        if self.pop_or_default() != Value::Integer(0) {
            self.jump(block, pc);
            true
        } else {
            false
        }
    }

    pub fn call(&mut self, function: Function) {
        match function.func {
            Some(f) => {
                f(self);
            },
            None => {
                error!("Null Function Calling!");
                panic!();
            },
        }
    }

    pub fn exit(&mut self) {   
    }

    pub fn none(&self) {
    }

    pub fn store(&mut self, index: usize) {
        let v = self.pop_or_default();

        self.heap.insert(index, v.into());
    }

    pub fn load(&mut self, index: usize) {
        let v = match self.heap.get(&index) {
            Some(HeapValue::StackValue(v)) => *v,
            Some(HeapValue::Object(_)) => Value::Pointer(index),
            None => {
                error!("Empty Value. Using Default Value.");
                Value::Integer(0)
            },
        };
        self.stack.push(v);
    }

    pub fn storei(&mut self) {
        let value = self.pop_or_default();
        let index = self.pop_or_default();
        if index < Value::Integer(0) {
            error!("Negative Heap Address: {index}");
            return;
        }
        let index = match index {
            Value::Integer(i) => i,
            Value::Character(ch) => ch as i32,
            Value::Pointer(ptr) => ptr as i32,
        } as usize;

        self.heap.insert(index, value.into());
    }

    pub fn loadi(&mut self) {
        let index = self.pop_or_default();
        if index < Value::Integer(0) {
            error!("Negative Heap Address: {index}");
            self.stack.push(Value::Integer(0));
            return;
        }
        let index = if let Value::Integer(i) = index {
            i
        } else {
            0           
        } as usize;
        let value = self.heap.get(&index);
        self.stack.push(match value {
            Some(v) => v.as_value(index),
            None => Value::Integer(0),
        });
    }

    /// 按类型名创建堆对象，并把指针压栈。
    pub fn new_object(&mut self, type_name: &str) {
        match crate::types::deserialize(type_name) {
            Ok(object) => {
                let index = self.next_heap_index();
                self.heap.insert(index, HeapValue::Object(object));
                self.stack.push(Value::Pointer(index));
            }
            Err(e) => error!("Unable to load heap type `{type_name}`: {e}"),
        }
    }

    pub fn register_typedef(&mut self, name: String, body: Vec<Instruction>) {
        self.typedefs.insert(name.to_lowercase(), body);
    }

    pub fn get_typedef(&self, name: &str) -> Option<&Vec<Instruction>> {
        self.typedefs.get(&name.to_lowercase())
    }

    /// typedef 实例化：把构造出的字段打包成 TypedefObject，压入指针。
    pub fn new_typedef_object(&mut self, name: &str, fields: Vec<Value>) {
        let index = self.next_heap_index();
        self.heap.insert(
            index,
            HeapValue::Object(Box::new(TypedefObject::new(name.to_string(), fields))),
        );
        self.stack.push(Value::Pointer(index));
    }

    fn next_heap_index(&self) -> usize {
        let mut index = 0;
        while self.heap.contains_key(&index) {
            index += 1;
        }
        index
    }


    /// additional functions for registry: 
    pub fn pop(&mut self) -> Value {
        self.stack.pop().unwrap_or_default()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_string_object_pushes_pointer() {
        let mut memory = Memory::new();
        memory.new_object("string");

        assert_eq!(memory.stack.last(), Some(&Value::Pointer(0)));
        assert!(matches!(memory.heap.get(&0), Some(HeapValue::Object(_))));
    }

    #[test]
    fn load_object_returns_pointer() {
        let mut memory = Memory::new();
        memory.new_object("string");
        memory.pop();

        memory.load(0);
        assert_eq!(memory.stack.last(), Some(&Value::Pointer(0)));
    }
}