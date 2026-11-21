
use std::io::{Write, stdin, stdout};

use log::error;
use serde::{Deserialize, Serialize};

use crate::{builtin::BuiltinFunction, control::Block, value::Value};



#[derive(Debug, Serialize, Deserialize)]
pub struct Memory(Vec<Value>);


impl Memory {
    pub fn new() -> Self {
        Self(Vec::new())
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

    pub fn copy(&mut self) {
        self.0.push(self.0.last().cloned().unwrap_or(0));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn remove(&mut self) {
        self.0.pop();
    }

    pub fn push(&mut self, val: Box<Value>) {
        self.0.push(*val);
    }

    pub fn jump(&mut self, block: Block, pc: &mut usize) {
        *pc = block.start_pc;
    }

    pub fn jumpiftrue(&mut self, block: Block, pc: &mut usize) -> bool {
        // true
        if self.0.pop().unwrap_or(0) != 0 {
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
                let b = self.0.pop().unwrap_or(0);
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

    pub fn none(&self) {
    }
}