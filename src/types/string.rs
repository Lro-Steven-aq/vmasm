use std::any;

use serde::{Deserialize, Serialize};

use crate::memory::Memory;


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct String {
    content: std::string::String,
}

impl String {
    pub fn new(content: impl Into<std::string::String>) -> Self {
        Self { content: content.into() }
    }

    pub fn as_str(&self) -> &str {
        &self.content
    }

    /// 目前 String 的默认加载结果为空串。
    pub fn deserialize() -> Result<Box<dyn super::Object>, std::string::String> {
        Ok(Box::new(Self::default()))
    }

    pub fn length(&self) -> usize {
        self.content.len()
    }

    pub fn concat(&mut self, other: String) {
        self.content.push_str(&other.content);
    }

    pub fn push_char(&mut self, ch: char) {
        self.content.push(ch);
    }

}

impl Default for String {
    fn default() -> Self {
        Self::new("")
    }
}

impl std::fmt::Display for String {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[typetag::serde(name = "string")]
impl super::Object for String {
    fn type_name(&self) -> &'static str {
        "String"
    }

    fn as_mut_any(&mut self) -> &mut dyn any::Any {
        self
    }
}

impl super::Printable for String {
    fn print(&self, __memory: &mut Memory) -> () {
        print!("{}", self.content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_string_is_empty() {
        assert_eq!(String::default().as_str(), "");
        assert_eq!(String::new("hello").as_str(), "hello");
    }
}