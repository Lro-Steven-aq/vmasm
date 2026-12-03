use std::collections::HashMap;
use lazy_static::lazy_static;

use log::warn;
use vm_core::memory::Memory;

use crate::stdlib::{
    none::register_none,
    stdio::register_stdio,
    string::register_string,
    types::register_type
};

pub type BuiltinFunction = fn(&mut Memory);
pub(crate) type FunctionTable = HashMap<String, (BuiltinFunction, String)>;

lazy_static! {
    static ref FUNCTION_REGISTRY: FunctionTable = {
        let mut tmp = FunctionTable::new();
        tmp = initialize_builtin_functions(tmp);
        tmp
    };
}

/// Resolve a builtin name to its implementation and canonical name.
#[rustfmt::skip]
pub fn lookup(value: &str) -> Option<(BuiltinFunction, String)> {
    FUNCTION_REGISTRY.get(value).cloned()
}

pub fn register(table: &mut FunctionTable, name: impl AsRef<str>, func: BuiltinFunction) {
    let name = name.as_ref().to_string();
    if !table.contains_key(&name) {
        table.insert(name.clone(), (func, name));
    } else {
        warn!("[WARN] Function was declared: {name}");
    }
}

fn initialize_builtin_functions(mut registry: FunctionTable) -> FunctionTable {
    register_none(&mut registry);
    register_native(&mut registry);
    register_userlib(&mut registry);
    register_stdio(&mut registry);
    register_type(&mut registry);
    register_string(&mut registry);
    registry
}

fn register_native(registry: &mut FunctionTable) {
    // TODO
    /*load native library 
    Path: lib/native/{posible_prefix}<library_name>.{posible_extension_name} */
}

fn register_userlib(registry: &mut FunctionTable) {
    // TODO
    // see `extended_function` and `Function::recover(&mut self)`
    /*load functions defined by users
    Path: lib/<user_function_name>.{vmasm/ir} */
}

