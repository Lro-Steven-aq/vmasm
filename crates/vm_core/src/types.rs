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
    fn print(&self, __memory: &mut Memory);
}

/// A heap type that can be created by `NEW <type> <args...>`.
/// 
/// Refer to the `Type`, not the instance of the `Type`.
pub trait HeapType: Object + Sized {
    const TYPE_NAME: &'static str;
    const ALIASES: &'static [&'static str] = &[];

    fn from_args(args: Vec<String>) -> Result<Self, VirtualMachineError>;
}

pub type TypeFactory =
    fn(Vec<String>) -> Result<Box<dyn Object>, VirtualMachineError>;

pub struct TypeRegistration {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub factory: TypeFactory,
}

#[linkme::distributed_slice]
pub static TYPE_REGISTRATIONS: [TypeRegistration] = [..];

/// Create a heap object by type name.
pub(crate) fn deserialize(
    type_name: &str,
    args: Vec<String>,
) -> Result<Box<dyn Object>, VirtualMachineError> {
    let mut found = None;
    for registration in TYPE_REGISTRATIONS.iter() {
        if registration.name == type_name
            || registration.aliases.contains(&type_name)
        {
            found = Some(registration);
            break;
        }
    }

    let registration = found.ok_or_else(|| {
        VirtualMachineError::DeserializePanic(format!(
            "Unknown heap type: {type_name}"
        ))
    })?;

    (registration.factory)(args)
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
