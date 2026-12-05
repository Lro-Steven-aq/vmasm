use std::{fmt::Debug, fs, rc::Rc};

use log::{debug, error, warn};
use serde::{Deserialize, Serialize};
use vm_compiler::parse;
use vm_core::{
    error::{ResultIgnoringOk, VirtualMachineError},
    instruction::Instruction,
    memory::Memory,
};

use crate::program::Program;

type RawFunction = Rc<dyn Fn(&mut Memory) -> ResultIgnoringOk>;

#[derive(Clone, Serialize, Deserialize)]
pub struct FunctionPointer {
    #[serde(skip)]
    pub func: Option<RawFunction>,
    pub name: String,
}

impl FunctionPointer {
    pub fn new<F: Fn(&mut Memory) -> ResultIgnoringOk + 'static>(func: F, name: String) -> Self {
        Self {
            func: Some(Rc::new(func)),
            name: name,
        }
    }
}

pub type Function = FunctionPointer;

pub fn from_string_to_function(value: &str) -> Function {
    if let Some((entry, canonical)) = vm_stdlib::lookup(value) {
        match entry {
            vm_stdlib::BuiltinEntry::Rust(func) => {
                Function::new(move |memory| func(memory), canonical)
            }
            vm_stdlib::BuiltinEntry::C(func) => {
                let function_name = canonical.clone();
                Function::new(
                    move |memory| {
                        let code = unsafe { func(memory as *mut Memory, vm_stdlib::native_api()) };
                        if code == 0 {
                            Ok(())
                        } else {
                            Err(VirtualMachineError::RuntimeError(format!(
                                "Native function `{function_name}` returned error code {code}"
                            )))
                        }
                    },
                    canonical,
                )
            }
        }
    } else {
        extended_function(value)
    }
}

fn extended_function(function_name: &str) -> Function {
    Function {
        func: None,
        name: function_name.to_string(),
    }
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
    pub fn call(&self, memory: &mut Memory) -> ResultIgnoringOk {
        match &self.func {
            Some(f) => {
                f(memory)?;
                Ok(())
            }
            None => Err(VirtualMachineError::UnknownFunctionCalling(
                self.name.clone(),
            )),
        }
    }

    pub fn recover(&mut self, _memory: &mut Memory) -> ResultIgnoringOk {
        if self.func.is_some() {
            return Ok(());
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
                let content = match fs::read_to_string(&source_path) {
                    Ok(content) => content,
                    Err(e) => {
                        error!(
                            "Unable to load function `{}` from `{ir_path}` or `{source_path}`: {e}",
                            self.name
                        );
                        return Err(VirtualMachineError::UnknownFunctionCalling(
                            self.name.clone(),
                        ));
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
            Ok(())
        }));
        Ok(())
    }
}
