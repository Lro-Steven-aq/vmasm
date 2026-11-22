
use std::{collections::BTreeMap, io::{Write, stdin, stdout}};

use log::error;
use serde::{Deserialize, Serialize};

use crate::{builtin::BuiltinFunction, control::Block, value::Value};


///
/// Memory.0: 栈内存。
/// Memory.1: 堆内存。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Memory(Vec<Value>, BTreeMap<usize, Value>);


impl Memory {
    pub fn new() -> Self {
        Self(Vec::new(), BTreeMap::new())
    }

    fn last(&mut self) -> Value {
        match self.0.pop() {
            Some(v) => v,
            None => 0,
        }
    }

    pub fn add(&mut self) {
        let x = self.last();
        let y = self.last();
        self.0.push(x + y);
    }

    pub fn minus(&mut self) {
        let x = self.last();
        let y = self.last();
        self.0.push(x - y);
    }

    pub fn multiply(&mut self) {
        let x = self.last();
        let y = self.last();
        self.0.push(x * y);
    }

    pub fn divide(&mut self) {
        let x = self.last();
        let y = self.last();
        self.0.push(x / y);
    }

    pub fn cmp(&mut self) {
        let x = self.last();
        let y = self.last();
        if x < y {
            self.0.push(-1);
        } else if x > y {
            self.0.push(1);
        } else {
            self.0.push(0);
        }
    }

    pub fn copy(&mut self) {
        self.0.push(self.0.last().cloned().unwrap_or(0));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn remove(&mut self) {
        self.last();
    }

    pub fn push(&mut self, val: Box<Value>) {
        self.0.push(*val);
    }

    pub fn jump(&mut self, block: Block, pc: &mut usize) {
        *pc = block.start_pc;
    }

    pub fn jumpiftrue(&mut self, block: Block, pc: &mut usize) -> bool {
        // true
        if self.last() != 0 {
            self.jump(block, pc);
            true
        } else {
            false
        }
    }

    pub fn call(&mut self, function: BuiltinFunction) {
        match function {
            BuiltinFunction::PrintChar => {
                // println!("{}", self.0.pop().unwrap_or(0))
                let b = self.last();
                if b < 0 {
                    error!("Unable to Convert a Negative Number to Unicode");
                    panic!();
                } 

                let b = b as u32;
                if let Some(v) = char::from_u32(b) {
                    print!("{v}");
                    stdout().flush().expect("Error to flash the terminal.");
                }
            }

            BuiltinFunction::GetChar => {
                let stdin = stdin();
                let mut buffer = String::new();
                stdin.read_line(&mut buffer).unwrap();
                self.0.push(buffer.chars().next().unwrap() as i32);
            }

            BuiltinFunction::PrintNum => {
                let num = self.0.pop().unwrap_or(0);
                print!("{num}");
                stdout().flush().expect("Unable to Flush the Terminal.");
            }

            BuiltinFunction::GetNum => {
                let stdin = stdin();
                let mut buffer = String::new();
                stdin.read_line(&mut buffer).unwrap();
                let number = match buffer.trim().parse::<i32>() {
                    Ok(v) => v,
                    Err(e) => {
                        error!("Error to Read Number From Console: {e}");
                        panic!();
                    },
                };
                self.0.push(number);
            }

            BuiltinFunction::None => {
            }
        }
    }

    pub fn exit(&mut self) {
        
    }

    pub fn none(&self) {
    }

    pub fn store(&mut self, index: usize) {
        let v = self.last();

        self.1.insert(index, v);
    }

    pub fn load(&mut self, index: usize) {
        let v = match self.1.get(&index) {
            Some(v) => *v,
            None => {
                error!("Empty Value. Using Default Value.");
                0
            },
        };
        self.0.push(v);
        self.1.remove(&index);
    }

    pub fn storei(&mut self) {
        let value = self.last();
        let index = self.last();
        if index < 0 {
            error!("Negative Heap Address: {index}");
            return;
        }
        self.1.insert(index as usize, value);
    }

    pub fn loadi(&mut self) {
        let index = self.last();
        if index < 0 {
            error!("Negative Heap Address: {index}");
            self.0.push(0);
            return;
        }
        let value = self.1.get(&(index as usize)).copied().unwrap_or(0);
        self.0.push(value);
        self.1.remove(&(index as usize));
    }

}