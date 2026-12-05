use vm_core::{error::ResultIgnoringOk, memory::Memory};

use crate::registry::{FunctionTable, register};

fn none(__memory: &mut Memory) -> ResultIgnoringOk {
    Ok(())
}

pub(crate) fn register_none(registry: &mut FunctionTable) {
    for alias in [
        "none",
        "null",
        "nop",
        "nope"
    ] {
        register(registry, alias, none);
    }
}