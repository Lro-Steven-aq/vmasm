//! The `Heap Memory` Object.
//!
//! A slot can be:
//! - `Uninitialized`: available or allocated but not written yet
//! - `StackValue` / `Object`: a live value
//! - `Freed`: explicitly released; accessing it is a use-after-free

#![allow(clippy::len_without_is_empty)]

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    error::{Result, ResultIgnoringOk, VirtualMachineError}, value::HeapValue,
};

const DEFAULT_HEAP_MEMORY_SIZE: usize = 80;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct HeapMemory {
    heap: Vec<HeapValue>,
    free_list: BTreeSet<usize>,
}

/// [`HeapMemory::new`] and [`HeapMemory::allocate`]
impl HeapMemory {
    pub fn new() -> Self {
        Self {
            heap: Vec::with_capacity(DEFAULT_HEAP_MEMORY_SIZE),
            free_list: BTreeSet::new(),
        }
    }

    /// Allocate a new slot, reusing a previously freed/uninitialized slot if possible.
    ///
    /// The returned slot is left as `Uninitialized`; the caller must write it
    /// before reading it.
    #[inline]
    pub fn allocate(&mut self) -> usize {
        if let Some(index) = self.free_list.iter().next().copied() {
            self.free_list.remove(&index);
            self.heap[index] = HeapValue::Uninitialized;
            index
        } else {
            let index = self.heap.len();
            self.heap.push(HeapValue::Uninitialized);
            index
        }
    }
}

/// [`HeapMemory::set`] and [`HeapMemory::expand_to`]
impl HeapMemory {
    /// Write a value to a slot.
    ///
    /// Writing an `Uninitialized` or occupied slot is allowed, because the VM
    /// permits arbitrary pointers as long as the user ensures the slot has a
    /// value. Writing a `Freed` slot is a use-after-free.
    #[inline]
    pub fn set(&mut self, index: usize, value: HeapValue) -> Result<()> {
        assert!(!matches!(value, HeapValue::Uninitialized), "You set a value `Uninitialized`, what do you mean?");
        assert!(!matches!(value, HeapValue::Freed), "Did you mean `heap_memory.free(index)?`");
        if self.heap.len() <= index {
            self.expand_to(index);
        }

        // errors
        match self.heap.get(index) {
            Some(HeapValue::Freed) => {
                return Err(VirtualMachineError::UseAfterFree(index));
            }
            Some(_) => {}
            None => return Err(VirtualMachineError::HeapOutOfIndex(index)),
        }

        // This index is no longer available for allocation.
        self.free_list.remove(&index);
        self.heap[index] = value;
        Ok(())
    }

    fn expand_to(&mut self, target: usize) {
        let old_size = self.heap.len();
        let new_size = target
            .saturating_add(1)
            .max(self.heap.len().saturating_mul(2))
            .max(DEFAULT_HEAP_MEMORY_SIZE);
        self.heap.resize(new_size, HeapValue::Uninitialized);

        // `for` loop here, maybe it's not suitable. 
        for index in old_size..new_size {
            self.free_list.insert(index);
        }
    }
}

/// [`HeapMemory::free`]
impl HeapMemory {
    #[inline]
    pub fn free(&mut self, index: usize) -> ResultIgnoringOk {
        match self.heap.get(index) {
            Some(HeapValue::StackValue(_)) | Some(HeapValue::Object(_)) => {
                self.heap[index] = HeapValue::Freed;
                self.free_list.insert(index);
                Ok(())
            }
            Some(HeapValue::Freed) => Err(VirtualMachineError::DoubleFree(index)),
            Some(HeapValue::Uninitialized) => {
                Err(VirtualMachineError::HeapUninitialized(index))
            }
            None => Err(VirtualMachineError::HeapOutOfIndex(index)),
        }
    }
}

/// [`HeapMemory::clear`], [`HeapMemory::get`], [`HeapMemory::get_mut`], and [`HeapMemory::len`]
impl HeapMemory {
    pub fn clear(&mut self) {
        self.heap.clear();
        self.free_list.clear();
    }

    /// Read a slot.
    ///
    /// `Freed` is a use-after-free; `Uninitialized` is also invalid.
    #[inline]
    pub fn get(&self, index: usize) -> Result<HeapValue> {
        match self.heap.get(index) {
            Some(HeapValue::StackValue(_)) | Some(HeapValue::Object(_)) => {
                Ok(self.heap[index].clone())
            }
            Some(HeapValue::Freed) => Err(VirtualMachineError::UseAfterFree(index)),
            Some(HeapValue::Uninitialized) => {
                Err(VirtualMachineError::HeapUninitialized(index))
            }
            None => Err(VirtualMachineError::HeapOutOfIndex(index)),
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut HeapValue> {
        match self.heap.get_mut(index) {
            Some(slot)
                if !matches!(
                    slot,
                    HeapValue::Freed | HeapValue::Uninitialized
                ) =>
            {
                Some(slot)
            }
            _ => None,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.heap.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::{error::VirtualMachineError, value::Value};

    use super::*;

    #[test]
    fn heap_memory_test_allocate() {
        let mut memory = HeapMemory::new();
        let a = memory.allocate();
        assert_eq!(a, 0);
        memory
            .set(a, HeapValue::StackValue(Value::Integer(90)))
            .unwrap();
        println!("{memory:?}");
        assert_eq!(memory.allocate(), a + 1);
        memory.free(a).unwrap();
        let o_a = memory.allocate();
        assert_eq!(a, o_a);
    }

    #[test]
    fn heap_memory_test_allocate_next() {
        let mut memory = HeapMemory::new();
        let s_value = HeapValue::StackValue(Value::Character(99));
        let s = memory.allocate();
        memory.set(s, s_value).unwrap();
        memory.free(s).unwrap();
        let d = memory.allocate();
        assert_eq!(s, d);
        assert!(matches!(
            memory.get(d),
            Err(VirtualMachineError::HeapUninitialized(_))
        ));
    }

    #[test]
    fn heap_memory_test_allocate_next2() {
        let mut memory = HeapMemory::new();
        let a = memory.allocate();
        memory
            .set(100, HeapValue::StackValue(Value::Integer(90)))
            .unwrap();
        let b = memory.allocate();
        assert_eq!(a + 1, b);
    }

    #[test]
    fn heap_memory_test_use_after_free() {
        let mut memory = HeapMemory::new();
        let a = memory.allocate();
        memory
            .set(a, HeapValue::StackValue(Value::Integer(90)))
            .unwrap();

        memory.free(a).unwrap();
        assert!(matches!(
            memory.get(a),
            Err(VirtualMachineError::UseAfterFree(_))
        ));
        assert!(matches!(
            memory.set(a, HeapValue::StackValue(Value::Integer(1))),
            Err(VirtualMachineError::UseAfterFree(_))
        ));

        // Reusing the slot is allowed; it starts uninitialized again.
        let b = memory.allocate();
        assert_eq!(a, b);
        assert!(matches!(
            memory.get(b),
            Err(VirtualMachineError::HeapUninitialized(_))
        ));
        memory
            .set(b, HeapValue::StackValue(Value::Integer(2)))
            .unwrap();
        assert!(matches!(
            memory.get(b),
            Ok(HeapValue::StackValue(Value::Integer(2)))
        ));
    }

    #[test]
    fn heap_memory_test_uninitialized() {
        let mut memory = HeapMemory::new();
        memory
            .set(5, HeapValue::StackValue(Value::Integer(90)))
            .unwrap();
        assert!(matches!(
            memory.get(0),
            Err(VirtualMachineError::HeapUninitialized(0))
        ));
        assert!(matches!(
            memory.free(0),
            Err(VirtualMachineError::HeapUninitialized(0))
        ));
    }

    #[test]
    #[should_panic]
    fn heap_memory_test_allocate_g_allocate() {
        let mut memory = HeapMemory::new();
        let a = memory.allocate();
        memory.set(a, HeapValue::Uninitialized).unwrap();
    }

}
