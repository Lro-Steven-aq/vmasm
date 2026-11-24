use std::fmt::Display;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValueParseError {
    InvalidInteger(String),
    InvalidPointer(usize),
}

impl Display for ValueParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInteger(i) => write!(f, "Value Parse Integer Error: when parsing: {}", *i),
            Self::InvalidPointer(ptr) => write!(f, "Value Parse Pointer Error: when parsing: {}", ptr),

        }
    }
}