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
            "print_num" | "printnum" | "print_number" | "printnumber" | "print" => Self::PrintNum,
            "get_num" | "getnum" | "get_number" | "getnumber" | "read_num" | "read_number" | "readnum" | "readnumber" => Self::GetNum, 
            _ => Self::None
        }
    }
}