use std::{fmt::Debug, fs, io::{Write, stdin, stdout}, rc::Rc};

use log::{debug, error, warn};
use serde::{Deserialize, Serialize};

use crate::{instruction::Instruction, memory::Memory, parser::parse, program::Program, value::Value};




#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuiltinFunction {
    None,
    PrintChar,
    GetChar,
    PrintNum,
    GetNum
}

impl From<&str> for BuiltinFunction {
    fn from(value: &str) -> Self {
        match value {
            "none" | "" => Self::None,
            "print_char" | "printchar" | "printch" => Self::PrintChar,
            "get_char" | "getchar" | "getch" | "read_char" | "readchar" | "readch" => Self::GetChar,
            "print_num" | "printnum" | "print_number" | "printnumber" | "print" => Self::PrintNum,
            "get_num" | "getnum" | "get_number" | "getnumber" | "read_num" | "read_number" | "readnum" | "readnumber" => Self::GetNum, 
            _ => Self::None
        }
    }
}


#[derive(Clone, Serialize, Deserialize)]
pub struct FunctionPointer {
    #[serde(skip)] pub func: Option<Rc<dyn Fn(&mut Memory)>>,
    pub name: String,
}

impl FunctionPointer {
    pub fn new<F: Fn(&mut Memory) + 'static>(func: F, name: &str) -> Self {
        Self { func: Some(Rc::new(func)), name: name.to_string() }
    }
}


pub type Function = FunctionPointer;
pub fn from_string_to_function(value: &str) -> Function {
    match value {
        "none" | "" => Function::new(none, "none"),
        "print_char" | "printchar" | "printch" => Function::new(print_char, "print_char"),
        "get_char" | "getchar" | "getch" | "read_char" | "readchar" | "readch" => Function::new(read_char, "read_char"),
        "print_num" | "printnum" | "print_number" | "printnumber" | "print" => Function::new(print_number, "print_number"),
        "get_num" | "getnum" | "get_number" | "getnumber" | "read_num" | "read_number" | "readnum" | "readnumber" => Function::new(read_number, "read_number"), 
        _ => extended_function(value), // 拓展！
    }
}

fn none(__memory: &mut Memory) {
}

fn print_char(memory: &mut Memory) {
    let val = memory.pop();
    if let Value::Character(ch) = val {
        print!("{}", ch as char);
        match stdout().flush() {
            Ok(_) => {},
            Err(e) => {
                debug!("Flush error: {}", e);
            },
        };
    } else if let Value::Integer(i) = val {
        print!("{}", char::from_u32(i as u32).unwrap_or('\0'));
        match stdout().flush() {
            Ok(_) => {},
            Err(e) => {
                debug!("Flush error: {}", e);
            },
        };
    } else if let Value::Pointer(ptr) = val {
        print!("0x{}", ptr);
        match stdout().flush() {
            Ok(_) => {},
            Err(e) => {
                debug!("Flush error: {}", e);
            },
        };
    }
}

fn read_char(memory: &mut Memory) {
    let stdin = stdin();
    let mut buffer = String::new();
    match stdin.read_line(&mut buffer) {
        Ok(_) => {},
        Err(e) => {
            debug!("Error to read line: {e}");
        },
    };
    memory.push(Box::new(Value::Character(buffer.chars().next().unwrap() as u8)));
}

fn print_number(memory: &mut Memory) {
    if let Value::Integer(num) = memory.pop() {
        print!("{num}");
        stdout().flush().expect("Unable to Flush the Terminal.");
    }
}

fn read_number(memory: &mut Memory) {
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
    memory.push(Box::new(Value::Integer(number)));
}

fn extended_function(function_name: &str) -> Function {
    // 真正的加载发生在 Function::recover(&mut Memory)
    // 优先 lib/<name>.ir，没有则回退 lib/<name>.vmasm。
    // 不实现，直接在program.recover_functions()里面恢复时查找；因此，此次要设为None
    Function { func: None, name: function_name.to_string() }
}

impl Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<Function: {}>", self.name)
    }
}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        match (&self.func, &other.func) {
            (Some(x), Some(y)) => Rc::ptr_eq(x, y),
            (None, None) => true,
            _ => false,
        }
    }
}

impl Function {
    pub fn recover(&mut self, _memory: &mut Memory) {
        if self.func.is_some() {
            return;
        }

        // 内置函数：按名字重建闭包。
        let builtin = BuiltinFunction::from(self.name.as_str());
        if !matches!(builtin, BuiltinFunction::None)
            || self.name.is_empty()
            || self.name == "none"
        {
            *self = from_string_to_function(&self.name);
            return;
        }

        // 用户函数：优先 lib/<name>.ir，没有则回退 lib/<name>.vmasm。
        let ir_path = format!("lib/{}.ir", self.name);
        let source_path = format!("lib/{}.vmasm", self.name);

        let instructions = if let Ok(bytes) = fs::read(&ir_path) {
            match postcard::from_bytes::<Vec<Instruction>>(&bytes) {
                Ok(v) => Some(v),
                Err(e) => {
                    warn!("Invalid function IR `{ir_path}`: {e}");
                    None
                }
            }
        } else {
            None
        };

        let instructions = match instructions {
            Some(v) => v,
            None => {
                debug!("Loading function `{}` from `{source_path}`", self.name);
                match fs::read_to_string(&source_path) {
                    Ok(content) => parse(&content),
                    Err(e) => {
                        error!(
                            "Unable to load function `{}` from `{ir_path}` or `{source_path}`: {e}",
                            self.name
                        );
                        return;
                    }
                }
            }
        };

        self.func = Some(Rc::new(move |memory: &mut Memory| {
            let mut function = Program::new(instructions.clone());
            // 把调用者的内存交给函数执行，结束后再还回去。
            let caller_memory = std::mem::replace(memory, Memory::new());
            function.set_memory(caller_memory);
            function.recover_functions();
            function.execute();
            *memory = function.get_cloned_memory();
        }));
    }
}

