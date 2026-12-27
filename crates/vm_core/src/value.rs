// use std::{any::Any, fmt::Debug};

use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Rem, Sub},
    str::FromStr,
};

use serde::{Deserialize, Serialize};

use log::error;

use crate::{
    error,
    memory::Memory,
    types::{Object, Printable},
};

// pub type Value = i32;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Value {
    Integer(i32),
    Float(f64),
    Character(u8),
    Pointer(usize),
}

impl Value {
    fn as_offset(&self) -> i64 {
        match self {
            Value::Character(ch) => *ch as i64,
            Value::Integer(i) => *i as i64,
            Value::Pointer(ptr) => *ptr as i64,
            Value::Float(f) => *f as i64,
        }
    }

    fn as_f64(&self) -> f64 {
        match self {
            Value::Character(ch) => *ch as f64,
            Value::Integer(i) => *i as f64,
            Value::Pointer(ptr) => *ptr as f64,
            Value::Float(f) => *f,
        }
    }

    fn is_float(&self) -> bool {
        matches!(self, Self::Float(_))
    }

    pub fn is_zero(&self) -> bool {
        match self {
            Self::Character(ch) => *ch == 0,
            Self::Integer(i) => *i == 0,
            Self::Pointer(ptr) => *ptr == 0,
            Self::Float(f) => *f == 0.0,
        }
    }

    fn offset(&self, offset: Value, __forward: bool) -> Value {
        if self.is_float() || offset.is_float() {
            let v = if __forward {
                self.as_f64() + offset.as_f64()
            } else {
                self.as_f64() - offset.as_f64()
            };
            return Self::Float(v);
        }

        let v = if __forward {
            self.as_offset() + offset.as_offset()
        } else {
            self.as_offset() - offset.as_offset()
        };
        match self {
            Self::Character(_) => Self::Character(v as u8),
            Self::Integer(_) => Self::Integer(v as i32),
            Self::Pointer(_) => Self::Pointer(v as usize),
            Self::Float(_) => Self::Float(v as f64),
        }
    }
    pub fn as_i32(&self) -> i32 {
        match self {
            Self::Integer(v) => *v,
            _ => 0,
        }
    }
}

impl FromStr for Value {
    type Err = error::ValueParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Result::Ok(from_str(s))
    }
}

impl Default for Value {
    fn default() -> Self {
        Self::Integer(0)
    }
}

impl Add for Value {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        self.offset(rhs, true)
    }
}

impl Sub for Value {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        self.offset(rhs, false)
    }
}

impl Mul for Value {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        if matches!(self, Value::Pointer(_)) || matches!(rhs, Value::Pointer(_)) {
            return Value::default();
        }

        if self.is_float() || rhs.is_float() {
            return Self::Float(self.as_f64() * rhs.as_f64());
        }

        match self {
            Value::Character(_) => Value::Character((self.as_offset() * rhs.as_offset()) as u8),
            Value::Integer(_) => Value::Integer((self.as_offset() * rhs.as_offset()) as i32),
            Value::Float(f) => Value::Float(f * rhs.as_f64()),
            Value::Pointer(_) => Self::default(),
        }
    }
}

impl Div for Value {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        if matches!(self, Value::Pointer(_)) || matches!(rhs, Value::Pointer(_)) || rhs.is_zero() {
            return Value::default();
        }

        if self.is_float() || rhs.is_float() {
            return Self::Float(self.as_f64() / rhs.as_f64());
        }

        match self {
            Value::Character(_) => Value::Character((self.as_offset() / rhs.as_offset()) as u8),
            Value::Integer(_) => Value::Integer((self.as_offset() / rhs.as_offset()) as i32),
            Value::Float(f) => Value::Float(f / rhs.as_f64()),
            Value::Pointer(_) => Self::default(),
        }
    }
}

impl Rem for Value {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output {
        if matches!(self, Value::Pointer(_)) || matches!(rhs, Value::Pointer(_)) || rhs.is_zero() {
            return Value::default();
        }

        if self.is_float() || rhs.is_float() {
            return Self::Float(self.as_f64() % rhs.as_f64());
        }

        match self {
            Value::Character(_) => Value::Character((self.as_offset() % rhs.as_offset()) as u8),
            Value::Integer(_) => Value::Integer((self.as_offset() % rhs.as_offset()) as i32),
            Value::Float(f) => Value::Float(f % rhs.as_f64()),
            Value::Pointer(_) => Self::default(),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum HeapValue {
    /// The slot has never been initialized.
    Uninitialized,
    
    /// The slot was freed. Writing or reading it is a use-after-free.
    Freed,
    StackValue(Value),
    Object(Box<dyn Object>),
}

impl HeapValue {
    /// 栈上只能放 Value；堆对象用指针引用。
    pub fn as_value(&self, index: usize) -> Value {
        match self {
            Self::StackValue(value) => *value,
            Self::Object(_) => Value::Pointer(index),
            Self::Uninitialized | Self::Freed => {
                unreachable!("a guarded heap slot cannot be converted to a value")
            }
        }
    }
}

impl From<Value> for HeapValue {
    fn from(value: Value) -> Self {
        Self::StackValue(value)
    }
}

impl Default for HeapValue {
    fn default() -> Self {
        Self::StackValue(Value::Integer(0))
    }
}

impl Display for HeapValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Printable for Value {
    fn print(&self, memory: &mut Memory) {
        match self {
            Self::Character(ch) => print!("{}", (*ch) as char),
            Self::Integer(i) => print!("{}", *i),
            Self::Float(f) => print!("{}", f),
            Self::Pointer(ptr) => match memory.heap.get(*ptr) {
                Ok(HeapValue::StackValue(value)) => value.print(memory),
                Ok(HeapValue::Object(object)) => object.print(memory),
                Ok(HeapValue::Uninitialized) | Ok(HeapValue::Freed) => {
                    unreachable!("heap.get must reject guarded slots")
                }
                Err(error) => {
                    error!("Null Pointer Exception: {error}");
                    panic!("{error}")
                }
            },
        }
    }
}

////////////////////////////////
pub fn from_str(value: &str) -> Value {
    if value.is_empty() {
        return Value::Integer(0);
    }

    if value.starts_with("p") || value.starts_with("P") {
        let mut ptr = value.to_string();
        ptr.remove(0);
        Value::Pointer(ptr.parse::<usize>().unwrap_or_default())
    } else if value.starts_with("c") || value.starts_with("C") {
        let mut ch = value.to_string();
        ch.remove(0);
        Value::Character(ch.parse::<char>().unwrap_or_default() as u8)
    } else if value.contains(".") {
        let float = value.parse::<f64>().unwrap_or_default();
        Value::Float(float)
    } else {
        let int = value.to_string();
        Value::Integer(int.parse::<i32>().unwrap_or_default())
    }
}
