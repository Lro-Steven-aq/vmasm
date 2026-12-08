use std::{any, ops::{Deref, DerefMut}, path::Path};

use serde::{Deserialize, Serialize};

use crate::{error::VirtualMachineError, memory::Memory};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct String {
    content: std::string::String,
}

impl String {
    pub fn new(content: impl Into<std::string::String>) -> Self {
        Self {
            content: content.into(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.content
    }

    /// 从 `NEW string ...` 的参数构造一个 String。
    pub fn deserialize(
        args: Vec<std::string::String>,
    ) -> Result<Box<dyn super::Object>, VirtualMachineError> {
        Ok(Box::new(<Self as super::HeapType>::from_args(args)?))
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
        write!(f, "{}", self.content)
    }
}

impl AsRef<Path> for String {
    fn as_ref(&self) -> &Path {
        Path::new(&self.content)
    }
}

impl Deref for String {
    type Target = std::string::String;
    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl DerefMut for String {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.content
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
    fn print(&self, __memory: &mut Memory) {
        print!("{}", self.content)
    }
}

impl super::HeapType for String {
    const TYPE_NAME: &'static str = "string";
    const ALIASES: &'static [&'static str] = &["String"];

    fn from_args(
        args: Vec<std::string::String>,
    ) -> Result<Self, VirtualMachineError> {
        Ok(Self::new(args.join(" ")))
    }
}

crate::register_type!(String);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_string_is_empty() {
        assert_eq!(String::default().as_str(), "");
        assert_eq!(String::new("hello").as_str(), "hello");
    }
}
