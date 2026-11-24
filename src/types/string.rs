use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct String {
    content: std::string::String,
}

#[typetag::serde(name = "string")]
impl super::Object for String {

    fn type_name(&self) -> &'static str {
        "String"
    }
}