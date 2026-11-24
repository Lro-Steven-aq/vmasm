
use std::collections::BTreeMap;

use log::error;
use serde::{Deserialize, Serialize};

use crate::{builtin::Function, control::Block, value::{HeapValue, Value}};


///
/// Memory.0: 栈内存。
/// Memory.1: 堆内存。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Memory {
    stack: Vec<Value>,
    heap: BTreeMap<usize, HeapValue>,
}


impl Memory {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            heap: BTreeMap::new(),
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
            Some(v) => {
                if let HeapValue::StackValue(v) = v {
                    *v
                } else {
                    Value::default()
                }
            },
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
        let value = self.heap.get(&index).cloned().unwrap_or_default();
        self.stack.push(value.as_value_or_default());
    }


    /// additional functions for registry: 
    pub fn pop(&mut self) -> Value {
        self.stack.pop().unwrap_or_default()
    }

}