#![allow(unused)]
use log::{error, warn};

use vm_core::{
    error::{ResultIgnoringOk, VirtualMachineError}, memory::Memory, types::Object, value::{HeapValue, Value},
};

pub(crate) fn get_value_as<T: Object + Clone + Default>(memory: &mut Memory) -> Option<(T, usize)> {
    let x = memory.pop_or_default();
    let index = match x {
        Value::Pointer(ptr) => ptr,
        _ => {
            warn!("Expected Pointer, Found Others");
            0
        }
    };
    match memory.heap.get(&index) {
        Some(HeapValue::Object(obj)) => {
            let mut obj = obj.clone(); // 修改副本，而非原指针。
            let any = obj.as_mut_any();
            let val = match any.downcast_mut::<T>() {
                Some(s) => s.clone(),
                None => T::default(),
            };
            Some((val, index))
        }
        Some(HeapValue::StackValue(_)) => {
            warn!("Expected String, Found Basic Stack Value Types");
            None
        }
        None => {
            warn!("Nothing was Found in Heap");
            None
        }
    }
}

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
    match memory.heap.get_mut(&index) {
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
        None => {
            warn!("Nothing was Found in Heap");
            None
        }
    }
}

pub(crate) fn expect_error(expected: &str, msg: &str) -> ResultIgnoringOk {
    error!("Expected {expected}, found other: {msg}");
    Err(VirtualMachineError::EmptyStack)
}
