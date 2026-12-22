use std::io::{self, Write, stdin, stdout};

use vm_core::{
    error::{ResultIgnoringOk, VirtualMachineError},
    memory::Memory,
    types::Printable,
    value::Value,
};

use crate::registry::{FunctionTable, register};

fn print(memory: &mut Memory) -> ResultIgnoringOk {
    let val = memory.pop()?;
    val.print(memory);
    flush_stdio()?;
    Ok(())
}

fn print_char(memory: &mut Memory) -> ResultIgnoringOk {
    let val = memory.pop()?;
    match val {
        Value::Integer(i) => print!("{}", char::from_u32(i as u32).unwrap_or('\0')),
        _ => val.print(memory),
    }
    flush_stdio()?;
    Ok(())
}

fn read_char(memory: &mut Memory) -> ResultIgnoringOk {
    let stdin = stdin();
    let mut buffer = String::new();
    match stdin.read_line(&mut buffer) {
        Ok(_) => {}
        Err(e) => {
            return Err(VirtualMachineError::Io(io::Error::other(format!(
                "Error to read chars: {e}"
            ))));
        }
    };
    memory
        .stack
        .push(Value::Character(buffer.chars().next().unwrap() as u8));
    flush_stdio()?;
    Ok(())
}

fn print_number(memory: &mut Memory) -> ResultIgnoringOk {
    let val = memory.pop()?;
    match val {
        Value::Character(ch) => print!("{}", ch),
        _ => val.print(memory),
    };
    flush_stdio()?;
    Ok(())
}

fn read_number(memory: &mut Memory) -> ResultIgnoringOk {
    let stdin = stdin();
    let mut buffer = String::new();
    stdin.read_line(&mut buffer).unwrap();
    let number = match buffer.trim().parse::<i32>() {
        Ok(n) => n,
        Err(e) => {
            return Err(VirtualMachineError::Io(io::Error::other(format!(
                "Error to read numbers: {e}"
            ))));
        }
    };
    memory.stack.push(Value::Integer(number));
    flush_stdio()?;
    Ok(())
}

fn flush_stdio() -> ResultIgnoringOk {
    match stdout().flush() {
        Ok(_) => {}
        Err(e) => {
            return Err(VirtualMachineError::Io(io::Error::other(format!(
                "error to flush the stdio: {e}"
            ))));
        }
    };
    Ok(())
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_stdio(registry: &mut FunctionTable) {
    register(registry, "print", print);

    for alias in ["print_char", "printchar", "printch"] {
        register(registry, alias, print_char);
    }

    for alias in [
        "print_num",
        "printnum",
        "print_number",
        "printnumber",
        "printint",
        "print_int",
        "print_interger",
        "printinteger",
    ] {
        register(registry, alias, print_number);
    }

    for alias in [
        "get_char",
        "getchar",
        "getch",
        "read_char",
        "readchar",
        "readch",
    ] {
        register(registry, alias, read_char);
    }

    for alias in [
        "get_num",
        "getnum",
        "get_number",
        "getnumber",
        "read_num",
        "read_number",
        "readnum",
        "readnumber",
    ] {
        register(registry, alias, read_number);
    }
}
