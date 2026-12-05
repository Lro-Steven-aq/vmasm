use std::{any, fmt::Debug};

use dyn_clone::{DynClone, clone_trait_object};

use crate::{error::VirtualMachineError, memory::Memory};

pub mod string;

#[typetag::serde(tag = "type")]
pub trait Object: Send + Sync + Debug + DynClone + Printable + 'static {
    fn type_name(&self) -> &'static str;
    fn as_mut_any(&mut self) -> &mut dyn any::Any;
}

pub trait Printable {
    fn print(&self, memory: &mut Memory) -> ();
}

type DeserializeFn = fn(Vec<String>) -> Result<Box<dyn Object>, VirtualMachineError>;

/// 按类型名动态创建堆对象。新类型在这里注册。
pub fn deserialize(
    type_name: &str,
    args: Vec<String>,
) -> Result<Box<dyn Object>, VirtualMachineError> {
    let deserializer: DeserializeFn = match type_name {
        "string" | "String" => string::String::deserialize,
        _ => {
            return Err(VirtualMachineError::DeserializePanic(format!(
                "Unknown heap type: {type_name}"
            )));
        }
    };
    deserializer(args)
}

clone_trait_object!(Object);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_string_type() {
        assert_eq!(deserialize("string", vec![]).unwrap().type_name(), "String");
        assert!(deserialize("unknown", vec![]).is_err());
    }
}
