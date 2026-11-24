// use std::{any::Any, fmt::Debug};

use std::{fmt::Display, ops::{Add, Div, Mul, Sub}, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::{error, types::Object};


// pub type Value = i32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
pub enum Value {
    Integer(i32),
    Character(u8),
    Pointer(usize),
}

impl Value {
    fn as_offset(&self) -> i32 {
        match self {
            Value::Character(ch) => *ch as i32,
            Value::Integer(i) => *i,
            Value::Pointer(ptr) => *ptr as i32,
        }
    }
    fn offset(&self, offset: Value, __forward: bool) -> Value {
        let v = if __forward {
            self.as_offset() + offset.as_offset()
        } else {
            self.as_offset() - offset.as_offset()
        };
        match self {
            Self::Character(_) => Self::Character(v as u8),
            Self::Integer(_) => Self::Integer(v),
            Self::Pointer(_) => Self::Pointer(v as usize),
        }
    }
}

impl FromStr for Value {
    type Err = error::ValueParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        return Result::Ok(from_str(s));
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
        if let Value::Pointer(_) = rhs {
            return Value::default();
        }
        match self {
            Value::Character(_) => Value::Character((self.as_offset() * rhs.as_offset()) as u8),
            Value::Integer(_) => Value::Integer(self.as_offset() * rhs.as_offset()),
            Value::Pointer(_) => Self::default()
        }
    }
}

impl Div for Value {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        if let Value::Pointer(_) = rhs {
            return Value::default();
        }
        
        if Value::Character(0) == rhs {
            return Value::Character(u8::MAX);
        } else if Value::Integer(0) == rhs {
            return Value::Integer(i32::MAX);
        }

        match self {
            Value::Character(_) => Value::Character((self.as_offset() / rhs.as_offset()) as u8),
            Value::Integer(_) => Value::Integer(self.as_offset() / rhs.as_offset()),
            Value::Pointer(_) => Self::default()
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
    StackValue(Value),
    Object(Box<dyn Object>)
}

impl HeapValue {
    /// 栈上只能放 Value；堆对象用指针引用。
    pub fn as_value(&self, index: usize) -> Value {
        match self {
            Self::StackValue(value) => *value,
            Self::Object(_) => Value::Pointer(index),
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


////////////////////////////////
pub fn from_str(value: &str) -> Value {
    if value == "" {
        return Value::Integer(0);
    }
    // match value.parse::<Value>() {
    //     Ok(v) => v,
    //     Err(e) => {error!("Parse Error: {e}"); 0},
    // }
    if value.starts_with("p") || value.starts_with("P") {
        let mut ptr = value.to_string();
        ptr.remove(0);
        Value::Pointer(ptr.parse::<usize>().unwrap_or_default())
    } else if value.starts_with("c") || value.starts_with("C") {
        let mut ch = value.to_string();
        ch.remove(0);
        Value::Character(ch.parse::<char>().unwrap_or_default() as u8)
    } else {
        let int = value.to_string();
        Value::Integer(int.parse::<i32>().unwrap_or_default())
    }
}
