use vm_core::memory::Memory;

use crate::registry::{FunctionTable, register};

fn none(__memory: &mut Memory) {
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