use log::warn;

use crate::{memory::Memory, types::Object, value::{HeapValue, Value}};



pub fn get_value_as<T: Object + Clone + Default>(memory: &mut Memory) -> Option<(T, usize)> {
    let x = memory.pop();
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
            let string = match any.downcast_mut::<T>() {
                Some(s) => {s.clone()},
                None => {T::default()},
            };
            Some((string, index))
        },
        Some(HeapValue::StackValue(_)) => {
            warn!("Expected String, Found Basic Stack Value Types");
            None
        },
        None => {
            warn!("Nothing was Found in Heap");
            None
        },
    }
}