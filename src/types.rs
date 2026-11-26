use std::{any, fmt::Debug};

use dyn_clone::{DynClone, clone_trait_object};

use crate::memory::Memory;

pub mod string;
pub mod typedef;

#[typetag::serde(tag = "type")]
pub trait Object: Send + Sync + Debug + DynClone + Printable + 'static {
    fn type_name(&self) -> &'static str;
    fn as_mut_any(&mut self) -> &mut dyn any::Any;
}

pub trait Printable {
    fn print(&self, memory: &mut Memory) -> ();
}

#[allow(dead_code)]
type DeserializeFn = fn() -> Result<Box<dyn Object>, String>;

/// 按类型名动态创建堆对象。新类型在这里注册。
pub fn deserialize(type_name: &str) -> Result<Box<dyn Object>, String> {
    let deserializer: DeserializeFn = match type_name.to_ascii_lowercase().as_str() {
        "string" => string::String::deserialize,
        _ => return Err(format!("Unknown heap type: {type_name}")),
    };
    deserializer()
}

clone_trait_object!(Object);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_string_type() {
        assert_eq!(deserialize("string").unwrap().type_name(), "String");
        assert!(deserialize("unknown").is_err());
    }
}
