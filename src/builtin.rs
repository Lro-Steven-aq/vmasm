use serde::{Deserialize, Serialize};




#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuiltinFunction {
    None,
    PrintChar,
    GetChar,
    PrintNum,
    GetNum
}

impl From<&str> for BuiltinFunction {
    fn from(value: &str) -> Self {
        match value {
            "none" | "" => Self::None,
            "print_char" | "printchar" | "printch" => Self::PrintChar,
            "get_char" | "getchar" | "getch" | "read_char" | "readchar" | "readch" => Self::GetChar,
            _ => Self::None
        }
    }
}