//! The general stack type

use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::value::Value;

type InnerStack = Vec<Value>;

const DEFAULT_STACK_LENGTH: usize = 40;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct StackMemory {
    stack: InnerStack,
}

impl StackMemory {
    pub fn new() -> Self {
        Self { 
            stack: InnerStack::with_capacity(DEFAULT_STACK_LENGTH)
        }
    }
}

/// Not safe to expose all inner api.  
/// 
/// I wanna got a day to fight with rust compiler: 
/// No [Deref] or [DerefMut] implementation for [StackMemory].
impl Deref for StackMemory {
    type Target = InnerStack;
    fn deref(&self) -> &Self::Target {
        &self.stack
    }
}

impl DerefMut for StackMemory {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.stack
    }
}