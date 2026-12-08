use vm_core::{error::ResultIgnoringOk, memory::Memory};

use crate::registry::{FunctionTable, register};

fn none(__memory: &mut Memory) -> ResultIgnoringOk {
    Ok(())
}

use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_none(registry: &mut FunctionTable) {
    for alias in ["none", "null", "nop", "nope"] {
        register(registry, alias, none);
    }
}
