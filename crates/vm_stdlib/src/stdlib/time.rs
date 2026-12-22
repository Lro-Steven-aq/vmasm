//! Namespace: std/time/

use chrono::Local;
use vm_core::{
    error::{ResultIgnoringOk}, memory::Memory, value::{Value}
};

use crate::{registry::{FunctionTable, register}, utils};



/// alias `timestamp`
fn get_timestamp(memory: &mut Memory) -> ResultIgnoringOk {
    let now = Local::now();
    memory.push(Value::Integer(now.timestamp() as i32))?;
    Ok(())
}

/// alias `timestamp_to_string`<br>
/// Format: `%Y-%m-%d %H:%M:%S`<br>
/// Input Stack: ..., Integer(xxx), Pointer(ptr_to_formatter)]<br>
/// Output Stack: ..., Integer(xxx), Pointer(ptr_to_formatted_string)]<br>
fn timestamp_to_human_readable_string(memory: &mut Memory) -> ResultIgnoringOk {
    let now = Local::now();
    if let Some((format, _)) = utils::get_value_as::<vm_core::types::string::String>(memory) {
        memory.new_object("string", &Some(Vec::from([
            now.format(&format.to_string()).to_string()
        ])))?;
    } else {
        utils::expect_error("string `pointer`", "")?;
    }

    Ok(())
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_time(registry: &mut FunctionTable) {

    for alias in [
        "std/time/timestamp",
        "std/time/get_timestamp",
        "std/time/gettimestamp"
    ] {
        register(registry, alias, get_timestamp);
    }

    for alias in [
        "std/time/timestamp_to_human_readable_string",
        "std/time/timestamp_to_string",
        "std/time/timestamp_to_hr_string"
    ] {
        register(registry, alias, timestamp_to_human_readable_string);
    }
    
}

