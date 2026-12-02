use vm_core::memory::Memory;

use crate::stdlib::{stdio, string, types};

pub type BuiltinFn = fn(&mut Memory);

fn none(_memory: &mut Memory) {}

/// Resolve a builtin name to its implementation and canonical name.
#[rustfmt::skip]
pub fn lookup(value: &str) -> Option<(BuiltinFn, &'static str)> {
    let entry: (BuiltinFn, &'static str) = match value {
        "none" | "" => (none, "none"),

        "print" => (stdio::print, "print"),
        "print_char" | "printchar" | "printch" => (stdio::print_char, "print_char"),
        "get_char" | "getchar" | "getch" | "read_char" | "readchar" | "readch" => (stdio::read_char, "read_char"),
        "print_num" | "printnum" | "print_number" | "printnumber" => (stdio::print_number, "print_number"),
        "get_num" | "getnum" | "get_number" | "getnumber" | "read_num" | "read_number" | "readnum" | "readnumber" => (stdio::read_number, "read_number"),

        "std/type/as_int" | "std/type/as_integer" | "std/type/asint" | "std/type/asinteger" => (types::as_integer, "as_integer"),
        "std/type/as_char" | "std/type/as_character" | "std/type/aschar" | "std/type/ascharacter" => (types::as_character, "as_character"),
        "std/type/as_ptr" | "std/type/as_pointer" | "std/type/asptr" | "std/type/aspointer" => (types::as_pointer, "as_pointer"),

        "string/length" | "string/len" | "std/string/length" | "std/string/len" => (string::string_length, "string/length"),
        "string/concat" | "string/add" | "std/string/concat" => (string::string_concat, "string/concat"),
        "string/pushchar" | "string/push_char" | "string/pushch" | "string/push" | "std/string/pushchar" | "std/string/push_char" | "std/string/pushch" | "std/string/push" => (string::string_push_char, "string/push_char"),

        _ => return None,
    };
    Some(entry)
}
