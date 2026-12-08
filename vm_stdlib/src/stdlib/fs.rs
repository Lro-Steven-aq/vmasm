//! Namespace: std/fs/

#![allow(clippy::single_element_loop)]
use std::fs;
use vm_core::{FALSE, TRUE, error::ResultIgnoringOk, memory::Memory, value::Value};

use crate::{registry::{FunctionTable, register}, utils};



fn read_to_string(memory: &mut Memory) -> ResultIgnoringOk {
    let (path, _) = match utils::get_value_as::<vm_core::types::string::String>(memory) {
        Some(v) => v,
        None => {
            return utils::expect_error("string `Pointer`", "");
        },
    };
    let content = fs::read_to_string(path)?;
    memory.new_object("string", &Some(Vec::from([
        content
    ])))?;

    Ok(())
}

fn exist(memory: &mut Memory) -> ResultIgnoringOk {
    let (filepath, _) = match utils::get_value_as::<vm_core::types::string::String>(memory) {
        Some(v) => v,
        None => {
            return utils::expect_error("String `pointer`", "");
        },
    };
    let existed = fs::exists(filepath)?;
    if existed {
        memory.push(Value::Integer(TRUE))?;
    } else {
        memory.push(Value::Integer(FALSE))?;
    }
    Ok(())
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_fs(registry: &mut FunctionTable) {
    
    for alias in [
        "std/fs/read_to_string",
        "std/fs/read_string"
    ] {
        register(registry, alias, read_to_string);
    }

    for alias in [
        "std/fs/exist"
    ] {
        register(registry, alias, exist);
    }
}