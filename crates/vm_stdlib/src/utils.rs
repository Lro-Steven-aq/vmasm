//! Provide some util functions for `stdlib/*`

#![allow(unused)]
use log::{error, warn};

use vm_core::{
    error::{
        ResultIgnoringOk, 
        VirtualMachineError
    }, 
    memory::Memory, 
    types::Object, 
    value::{
        HeapValue, 
        Value
    },
};

/// get the copy of the last Object(using pointer), then, pop its pointer.
/// For Example, think the memory as: 
/// [..., Pointer(20)] | {..., 20: Object(String {content: "Hello"})}
/// then, after executing the util function, it turns to: 
/// [..., <other_data>] | {..., 20: Object(String {content: "Hello"})}
/// If you wanna change the original `Object` value, please use `memory` and the return value `(_, index)` 
/// directly sync the heap outside. 
/// ```ignore
/// let (mut val, index) = get_value_as::<vm_core::types::string::String>(memory);
/// // do some operation to `val`.
/// memory.heap.insert(index, val); // sync it manually.
/// ```
pub(crate) fn get_value_as<T: Object + Clone + Default>(memory: &mut Memory) -> Option<(T, usize)> {
    let x = memory.pop_or_default();
    let index = match x {
        Value::Pointer(ptr) => ptr,
        _ => {
            warn!("Expected Pointer, Found Others");
            0
        }
    };
    match memory.heap.get(index) {
        Ok(HeapValue::Object(obj)) => {
            // Memory & CPU occupied too much here.[Clone::clone]
            let mut obj = obj.clone(); // 修改副本，而非原指针。
            let any = obj.as_mut_any();
            let val = match any.downcast_mut::<T>() {
                Some(s) => s.clone(),
                None => T::default(),
            };
            Some((val, index))
        }
        Ok(HeapValue::StackValue(_)) => {
            warn!("Expected String, Found Basic Stack Value Types");
            None
        }
        Ok(HeapValue::Uninitialized) | Ok(HeapValue::Freed) => {
            warn!("Heap slot is not initialized or was freed");
            None
        }
        Err(_) => {
            warn!("Nothing was Found in Heap");
            None
        }
    }
}

/// get the mutable reference of the `Object`, then pop its pointer. 
/// /// For Example, think the memory as: 
/// [..., Pointer(20)] | {..., 20: Object(String {content: "Hello"})}
/// then, after executing the util function, it turns to: 
/// [..., <other_data>] | {..., 20: Object(String {content: "Hello"})}
/// especially if you wanna change it, not only READ it, but also WRITE it
/// ```ignore
/// let (mut val, index) = get_value_as::<vm_core::types::string::String>(memory);
/// // do some operation to `val`.
/// // automatically sync the `val`, because it's not a copied, it is a reference!
/// ```
/// As a result, we strongly suggest using this function if you need to change the `value` itself. 
/// 
pub(crate) fn get_value_as_mut<T: Object + Clone + Default>(
    memory: &mut Memory,
) -> Option<(&mut T, usize)> {
    let x = memory.pop_or_default();
    let index = match x {
        Value::Pointer(ptr) => ptr,
        _ => {
            warn!("Expected Pointer, Found Others");
            0
        }
    };
    match memory.heap.get_mut(index) {
        Some(HeapValue::Object(obj)) => {
            let any = obj.as_mut_any();
            let val = match any.downcast_mut::<T>() {
                Some(v) => v,
                None => {
                    warn!(
                        "Type Error: Expected {}, but failed",
                        std::any::type_name::<T>()
                    );
                    panic!()
                }
            };
            Some((val, index))
        }
        Some(HeapValue::StackValue(_)) => {
            warn!("Expected String, Found Basic Stack Value Types");
            None
        }
        Some(HeapValue::Uninitialized) | Some(HeapValue::Freed) => {
            warn!("Heap slot is not initialized or was freed");
            None
        }
        None => {
            warn!("Nothing was Found in Heap");
            None
        }
    }
}

/// formats a `Expected Error`, prints it to `stdout`, returns a `Result<(), VirtualMachineError>`
pub(crate) fn expect_error(expected: &str, msg: &str) -> ResultIgnoringOk {
    error!("Expected {expected}, found other: {msg}");
    Err(VirtualMachineError::EmptyStack)
}
