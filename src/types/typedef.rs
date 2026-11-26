use serde::{Deserialize, Serialize};

use crate::{memory::Memory, types::{Object, Printable}, value::Value};

/// typedef 定义出来的复合堆对象。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypedefObject {
    name: String,
    fields: Vec<Value>,
}

impl TypedefObject {
    pub fn new(name: String, fields: Vec<Value>) -> Self {
        Self { name, fields }
    }
}



#[typetag::serde(name = "typedef")]
impl Object for TypedefObject {
    fn type_name(&self) -> &'static str {
        "typedef"
    }

    fn as_mut_any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}


impl Printable for TypedefObject {
    fn print(&self, _memory: &mut Memory) {
        print!("<{}:{}>", self.name, self.fields.len());
    }
}