//! Namespace: std/net/

//! functions: 
//!     build_request -> RequestObject
//!                         get/post -> ResponseObject
//! 
//! Note that: Objects should be registered in vm_core/, but it will increase the difficulty when maintaining the `stdlib`. 
//! It should be standalone with the `core object`.
//! As a result, I need to add a dynamic `Type Loader`. 
//! But, how to implement it? Should i use macros? 
//! Just like:
//! ```rust
//! register_type!(NewType);
//! ```
//! And:
//! ```rust
//! register_types![Type1, Type2, Type3, ...];
//! ```
//! OR, I can try `build.rs` before building the project?
//! 
//! Macros are very good, but how to implement it?
//! And do i need to open a new crate for it?
//! 

use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};
use vm_core::{error::{ResultIgnoringOk, VirtualMachineError}, memory::Memory, types::{HeapType, Object, Printable}};

use crate::{registry::{FunctionTable, register}, utils::{self, get_value_as}};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RequestObject {
    url: String,
    header: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ResponseObject {
    content: Vec<u8>,
}

impl HeapType for RequestObject {
    const TYPE_NAME: &'static str = "RequestObject";
    const ALIASES: &'static [&'static str] = &["Request", "request", "req"];
    fn from_args(args: Vec<String>) -> Result<Self, vm_core::error::VirtualMachineError> {
        // first: url
        let url = match args.first().ok_or(Err(vm_core::error::VirtualMachineError::RuntimeError("Missing Argument".to_string()))) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let method = match args.get(1).ok_or(Err(vm_core::error::VirtualMachineError::RuntimeError("Missing Argument".to_string()))) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let header = args.get(1).cloned().unwrap_or_else(String::default);

        Ok(Self {url: url.to_string(), header})
    }
}
impl HeapType for ResponseObject {
    const TYPE_NAME: &'static str = "ResponseObject";
    const ALIASES: &'static [&'static str] = &["Response", "response", "res"];
    fn from_args(__args: Vec<String>) -> Result<Self, vm_core::error::VirtualMachineError> {
        Err(VirtualMachineError::RuntimeError("Can't `new` from code".to_string()))
    }
}

#[typetag::serde(name = "RequestObject")]
impl Object for RequestObject {
    fn as_mut_any(&mut self) ->  &mut dyn std::any::Any {
        self
    }
    fn type_name(&self) ->  &'static str {
        Self::TYPE_NAME
    }
}
#[typetag::serde(name = "ResponseObject")]
impl Object for ResponseObject {
    fn as_mut_any(&mut self) ->  &mut dyn std::any::Any {
        self
    }
    fn type_name(&self) ->  &'static str {
        Self::TYPE_NAME
    }
}

impl Printable for RequestObject {
    fn print(&self, __memory: &mut vm_core::memory::Memory) {
        print!("<RequestObject> {}", self.url)
    }
}
impl Printable for ResponseObject {
    fn print(&self, __memory: &mut vm_core::memory::Memory) {
        let mut hasher = DefaultHasher::new();
        self.content.hash(&mut hasher);
        let hash_value = hasher.finish();
        print!("<Response:{}>{:?}", hash_value, self.content)
    }
}

vm_core::register_types!(RequestObject, ResponseObject);

fn build_request(memory: &mut Memory) -> ResultIgnoringOk {
    let url = match get_value_as::<vm_core::types::string::String>(memory) {
        Some(v) => v.0.to_string(),
        None => return utils::expect_error("String Ptr", ""),
    };
    let header = match get_value_as::<vm_core::types::string::String>(memory) {
        Some(v) => v.0.to_string(),
        None => String::default(),
    };
    memory.new_object("RequestObject", &Some(vec![
        /*URL */ url,
        /*Option: HEADER */ header,
    ]))?;
    Ok(())
}

/*Add Some `Methods`: get/post for ReqObj latter*/
pub(crate) fn register_net(registry: &mut FunctionTable) {
    register(registry, "std/net/build_request", build_request);
}
