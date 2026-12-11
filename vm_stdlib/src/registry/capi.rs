//! Native Function Registry module for C lib.
//! usage:
//! ```c
//! #include <vm_native.h>
//! static int32_t hello(VmMemory *memory, const VmApi *api) {
//!     return api->push_integer(memory, (int32_t)'H')
//! }
//! ```
//! 
//! TODO: More Api, for example typedef(heap), pointer operation, and so on.
//!       Make all of public methods/functions of `Memory` struct public!
use vm_core::{memory::Memory, value::Value};

#[repr(C)]
pub struct VmApi {
    pub push_integer: unsafe extern "C" fn(*mut Memory, i32) -> i32,
    pub push_float: unsafe extern "C" fn(*mut Memory, f64) -> i32,
    pub push_character: unsafe extern "C" fn(*mut Memory, u8) -> i32,
    pub push_pointer: unsafe extern "C" fn(*mut Memory, usize) -> i32,
    pub pop_integer: unsafe extern "C" fn(*mut Memory, *mut i32) -> i32,
    pub pop_float: unsafe extern "C" fn(*mut Memory, *mut f64) -> i32,
}

pub(super) static VM_API: VmApi = VmApi {
    push_integer: api_push_integer,
    push_float: api_push_float,
    push_character: api_push_character,
    push_pointer: api_push_pointer,
    pop_integer: api_pop_integer,
    pop_float: api_pop_float,
};

unsafe extern "C" fn api_push_integer(memory: *mut Memory, value: i32) -> i32 {
    match unsafe { memory.as_mut() } {
        Some(memory) => {
            if memory.push(Value::Integer(value)).is_ok() {
                0
            } else {
                2
            }
        }
        None => 1,
    }
}

unsafe extern "C" fn api_push_float(memory: *mut Memory, value: f64) -> i32 {
    match unsafe { memory.as_mut() } {
        Some(memory) => {
            if memory.push(Value::Float(value)).is_ok() {
                0
            } else {
                2
            }
        }
        None => 1,
    }
}

unsafe extern "C" fn api_push_character(memory: *mut Memory, value: u8) -> i32 {
    match unsafe { memory.as_mut() } {
        Some(memory) => {
            if memory.push(Value::Character(value)).is_ok() {
                0
            } else {
                2
            }
        }
        None => 1,
    }
}

unsafe extern "C" fn api_push_pointer(memory: *mut Memory, value: usize) -> i32 {
    match unsafe { memory.as_mut() } {
        Some(memory) => {
            if memory.push(Value::Pointer(value)).is_ok() {
                0
            } else {
                2
            }
        }
        None => 1,
    }
}

unsafe extern "C" fn api_pop_integer(memory: *mut Memory, out: *mut i32) -> i32 {
    if memory.is_null() || out.is_null() {
        return 1;
    }

    let memory = unsafe { &mut *memory };
    let value = match memory.pop() {
        Ok(value) => value,
        Err(_) => return 2,
    };
    let value = match value {
        Value::Integer(i) => i,
        Value::Character(ch) => ch as i32,
        Value::Float(f) => f as i32,
        Value::Pointer(ptr) => ptr as i32,
    };
    unsafe {
        *out = value;
    }
    0
}

unsafe extern "C" fn api_pop_float(memory: *mut Memory, out: *mut f64) -> i32 {
    if memory.is_null() || out.is_null() {
        return 1;
    }

    let memory = unsafe { &mut *memory };
    let value = match memory.pop() {
        Ok(value) => value,
        Err(_) => return 2,
    };
    let value = match value {
        Value::Integer(i) => i as f64,
        Value::Character(ch) => ch as f64,
        Value::Float(f) => f,
        Value::Pointer(ptr) => ptr as f64,
    };
    unsafe {
        *out = value;
    }
    0
}
