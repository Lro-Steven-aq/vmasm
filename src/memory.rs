use std::{any::Any, collections::HashMap};



#[derive(Debug)]
pub struct Memory(HashMap<String, Box<dyn Any>>);