use std::{fmt::Debug, fs, io::{Write, stdin, stdout}, rc::Rc};

use log::{debug, error, warn};
use serde::{Deserialize, Serialize};

use crate::{
    error::{ResultIgnoringOk, VirtualMachineError}, instruction::Instruction, memory::Memory, parser::parse, program::Program, types::Printable, value::Value
};

mod stdlib;
mod utils;

type RawFunction = Rc<dyn Fn(&mut Memory)>;

#[derive(Clone, Serialize, Deserialize)]
pub struct FunctionPointer {
    #[serde(skip)] pub func: Option<RawFunction>,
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
        "print" => Function::new(print, "print"), 
        "print_char" | "printchar" | "printch" => Function::new(print_char, "print_char"),
        "get_char" | "getchar" | "getch" | "read_char" | "readchar" | "readch" => Function::new(read_char, "read_char"),
        "print_num" | "printnum" | "print_number" | "printnumber" => Function::new(print_number, "print_number"),
        "get_num" | "getnum" | "get_number" | "getnumber" | "read_num" | "read_number" | "readnum" | "readnumber" => Function::new(read_number, "read_number"), 

        "std/type/as_int" | "std/type/as_integer" | "std/type/asint" | "std/type/asinteger" => Function::new(as_integer, "as_integer"),
        "stdtype/as_char" | "std/type/as_character" | "std/type/aschar" | "std/type/ascharacter" => Function::new(as_character, "as_character"),
        "std/type/as_ptr" | "std/type/as_pointer" | "std/type/asptr" | "std/type/aspointer" => Function::new(as_pointer, "as_pointer"),

        "std/string/length" | "std/string/len" => Function::new(stdlib::string::string_length, "string/length"),
        "std/string/concat" | "string/add" => Function::new(stdlib::string::string_concat, "string/concat"),
        "std/string/pushchar" | "std/string/push_char" | "std/string/pushch" | "std/string/push" => Function::new(stdlib::string::string_push_char, "string/push_char"),
        _ => extended_function(value), // 拓展！
    }
}

fn none(__memory: &mut Memory) {
}

fn print(memory: &mut Memory) {
    let val = memory.pop_or_default();
    val.print(memory);
    flush_stdio();
}

fn print_char(memory: &mut Memory) {
    let val = memory.pop_or_default();
    match val {
        Value::Integer(i) => print!("{}", char::from_u32(i as u32).unwrap_or('\0')),
        _ => val.print(memory),
    }
    flush_stdio();
}

fn read_char(memory: &mut Memory) {
    let stdin = stdin();
    let mut buffer = String::new();
    match stdin.read_line(&mut buffer) {
        Ok(_) => {},
        Err(e) => {
            error!("Io Error, Error to read a line: {e}");
            panic!()
        },
    };
    memory.stack.push(Value::Character(buffer.chars().next().unwrap() as u8));
}

fn print_number(memory: &mut Memory) {
    let val = memory.pop_or_default();
    match val {
        Value::Character(ch) => print!("{}", ch),
        _ => val.print(memory),
    };
    flush_stdio();
}

fn read_number(memory: &mut Memory) {
    let stdin = stdin();
    let mut buffer = String::new();
    match stdin.read_line(&mut buffer) {
        Ok(_) => {},
        Err(e) => {
            error!("Io Error, Error to read a line: {e}");
            panic!()
        },
    };
    let number = match buffer.trim().parse::<i32>() {
        Ok(n) => n,
        Err(e) => {
            error!("Parse Int Error: {e}, when parsing {buffer}");
            panic!()
        },
    };
    memory.stack.push(Value::Integer(number));
}

fn as_integer(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };

    memory.stack.push(
        match val {
            Value::Character(ch) => Value::Integer(ch as i32),
            Value::Integer(i) => Value::Integer(i),
            Value::Pointer(ptr) => Value::Integer(ptr as i32),
        }
    )
}

fn as_character(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };
    memory.stack.push(
        match val {
            Value::Character(ch) => Value::Character(ch),
            Value::Integer(i) => Value::Character(i as u8),
            Value::Pointer(ptr) => Value::Character(ptr as u8),
        }
    );
}

fn as_pointer(memory: &mut Memory) {
    let val = match memory.stack.pop() {
        Some(v) => v,
        None => return,
    };
    memory.stack.push(
        match val {
            Value::Character(ch) => Value::Pointer(ch as usize),
            Value::Integer(i) => Value::Pointer(i as usize),
            Value::Pointer(ptr) => Value::Pointer(ptr),
        }
    );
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

    #[allow(unused)]
    pub fn recover(&mut self, _memory: &mut Memory) -> ResultIgnoringOk {
        if self.func.is_some() {
            return Ok(());
        }

        // 内置函数不会到这里来，数学可证。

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
                let content = match fs::read_to_string(&source_path) {
                    Ok(content) => content,
                    Err(e) => {
                        error!(
                            "Unable to load function `{}` from `{ir_path}` or `{source_path}`: {e}",
                            self.name
                        );
                        return Err(VirtualMachineError::UnknownFunctionCalling(self.name.clone()));
                    }
                };
                let instructions = parse(&content)?;

                // 先编译成 IR，后续调用直接读 IR。
                let program = Program::new(instructions.clone());
                if let Err(e) = program.save_ir_to_disk(&ir_path) {
                    warn!("Unable to save function IR `{ir_path}`: {e}");
                }

                instructions
            }
        };

        let function_name = self.name.clone();
        self.func = Some(Rc::new(move |memory: &mut Memory| {
            let mut function = Program::new(instructions.clone());
            // 把调用者的内存交给函数执行，结束后再还回去。
            let caller_memory = std::mem::take(memory);
            function.set_memory(caller_memory);
            if let Err(e) = function.recover_functions() {
                error!("Function `{function_name}` recovery failed: {e}");
            }
            if let Err(e) = function.execute() {
                error!("Function `{function_name}` execution failed: {e}");
            }
            *memory = function.get_cloned_memory();
        }));
        Ok(())
    }
}

fn flush_stdio() {
    match stdout().flush() {
        Ok(_) => {},
        Err(e) => {
            error!("Error to flash the stdio: {e}")
        },
    }
}
