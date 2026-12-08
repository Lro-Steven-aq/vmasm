use crate::registry::FunctionTable;


use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_json(registry: &mut FunctionTable) {
    
}