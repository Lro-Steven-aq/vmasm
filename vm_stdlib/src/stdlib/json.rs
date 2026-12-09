use crate::registry::FunctionTable;


// struct JsonObject {}

use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_json(__registry: &mut FunctionTable) {
    // provide functions for (de)serializing json string and JSON Object
}