use std::f64;

use vm_core::{
    FALSE, TRUE,
    error::{ResultIgnoringOk, VirtualMachineError},
    memory::Memory,
    value::Value,
};

use crate::registry::{BuiltinFunction, FunctionTable, register};

fn to_f64(value: Value) -> f64 {
    match value {
        Value::Character(ch) => ch as f64,
        Value::Integer(i) => i as f64,
        Value::Pointer(ptr) => ptr as f64,
        Value::Float(f) => f,
    }
}

fn to_i64(value: Value) -> i64 {
    match value {
        Value::Character(ch) => ch as i64,
        Value::Integer(i) => i as i64,
        Value::Pointer(ptr) => ptr as i64,
        Value::Float(f) => f as i64,
    }
}

fn push_bool(memory: &mut Memory, value: bool) -> ResultIgnoringOk {
    memory.push(Value::Integer(if value { TRUE } else { FALSE }))
}

fn unary(memory: &mut Memory, func: fn(f64) -> f64) -> ResultIgnoringOk {
    let value = memory.pop()?;
    memory.push(Value::Float(func(to_f64(value))))
}

fn binary(memory: &mut Memory, func: fn(f64, f64) -> f64) -> ResultIgnoringOk {
    let rhs = memory.pop()?;
    let lhs = memory.pop()?;
    memory.push(Value::Float(func(to_f64(lhs), to_f64(rhs))))
}

fn pi(memory: &mut Memory) -> ResultIgnoringOk {
    memory.push(Value::Float(f64::consts::PI))
}

fn e(memory: &mut Memory) -> ResultIgnoringOk {
    memory.push(Value::Float(f64::consts::E))
}

fn is_positive(memory: &mut Memory) -> ResultIgnoringOk {
    let value = to_f64(memory.pop()?);
    push_bool(memory, value > 0.0)
}

fn is_negative(memory: &mut Memory) -> ResultIgnoringOk {
    let value = to_f64(memory.pop()?);
    push_bool(memory, value < 0.0)
}

fn is_even(memory: &mut Memory) -> ResultIgnoringOk {
    let value = memory.pop()?;
    push_bool(memory, (value % Value::Integer(2)).is_zero())
}

fn is_odd(memory: &mut Memory) -> ResultIgnoringOk {
    let value = memory.pop()?;
    push_bool(memory, !(value % Value::Integer(2)).is_zero())
}

fn is_nan(memory: &mut Memory) -> ResultIgnoringOk {
    let value = memory.pop()?;
    push_bool(memory, matches!(value, Value::Float(f) if f.is_nan()))
}

fn abs(memory: &mut Memory) -> ResultIgnoringOk {
    let value = memory.pop()?;
    memory.push(match value {
        Value::Character(ch) => Value::Character(ch),
        Value::Integer(i) => Value::Integer(i.wrapping_abs()),
        Value::Pointer(ptr) => Value::Pointer(ptr),
        Value::Float(f) => Value::Float(f.abs()),
    })
}

fn sign(memory: &mut Memory) -> ResultIgnoringOk {
    let value = to_f64(memory.pop()?);
    memory.push(Value::Integer(if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }))
}

fn max(memory: &mut Memory) -> ResultIgnoringOk {
    let a = memory.pop()?;
    let b = memory.pop()?;
    memory.push(if to_f64(a) >= to_f64(b) { a } else { b })
}

fn min(memory: &mut Memory) -> ResultIgnoringOk {
    let a = memory.pop()?;
    let b = memory.pop()?;
    memory.push(if to_f64(a) <= to_f64(b) { a } else { b })
}

fn clamp(memory: &mut Memory) -> ResultIgnoringOk {
    let upper = memory.pop()?;
    let lower = memory.pop()?;
    let value = memory.pop()?;

    let upper_num = to_f64(upper);
    let lower_num = to_f64(lower);
    let value_num = to_f64(value);

    if upper_num < lower_num {
        return Err(VirtualMachineError::RuntimeError(
            "Upper bound should be greater than lower bound".to_string(),
        ));
    }

    memory.push(if value_num < lower_num {
        lower
    } else if value_num > upper_num {
        upper
    } else {
        value
    })
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn gcd(memory: &mut Memory) -> ResultIgnoringOk {
    let b = to_i64(memory.pop()?);
    let a = to_i64(memory.pop()?);
    memory.push(Value::Integer(gcd_i64(a, b) as i32))
}

fn lcm(memory: &mut Memory) -> ResultIgnoringOk {
    let b = to_i64(memory.pop()?);
    let a = to_i64(memory.pop()?);
    if a == 0 || b == 0 {
        return memory.push(Value::Integer(0));
    }
    let result = (a / gcd_i64(a, b) * b).abs();
    memory.push(Value::Integer(result as i32))
}

fn pow(memory: &mut Memory) -> ResultIgnoringOk {
    binary(memory, |base, exponent| base.powf(exponent))
}

fn sqrt(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::sqrt)
}

fn cbrt(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::cbrt)
}

fn ln(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::ln)
}

fn log(memory: &mut Memory) -> ResultIgnoringOk {
    let base = to_f64(memory.pop()?);
    let value = to_f64(memory.pop()?);
    memory.push(Value::Float(value.log(base)))
}

fn log2(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::log2)
}

fn log10(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::log10)
}

fn exp(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::exp)
}

fn exp2(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::exp2)
}

fn sin(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::sin)
}

fn cos(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::cos)
}

fn tan(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::tan)
}

fn sec(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| 1.0 / x.cos())
}

fn csc(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| 1.0 / x.sin())
}

fn cot(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| 1.0 / x.tan())
}

fn arcsin(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::asin)
}

fn arccos(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::acos)
}

fn arctan(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::atan)
}

fn arcsec(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| (1.0 / x).acos())
}

fn arccsc(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| (1.0 / x).asin())
}

fn arccot(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, |x| 1.0f64.atan2(x))
}

fn arctan2(memory: &mut Memory) -> ResultIgnoringOk {
    let x = to_f64(memory.pop()?);
    let y = to_f64(memory.pop()?);
    memory.push(Value::Float(y.atan2(x)))
}

fn sinh(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::sinh)
}

fn cosh(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::cosh)
}

fn tanh(memory: &mut Memory) -> ResultIgnoringOk {
    unary(memory, f64::tanh)
}

fn register_alias(registry: &mut FunctionTable, func: BuiltinFunction, aliases: &[&str]) {
    for alias in aliases {
        register(registry, format!("std/math/{alias}"), func);
        register(registry, *alias, func);
    }
}
use crate::registry::STDLIB_REGISTRY;
#[linkme::distributed_slice(STDLIB_REGISTRY)]
fn register_math(registry: &mut FunctionTable) {
    register_alias(registry, pi, &["pi"]);
    register_alias(registry, e, &["e"]);
    register_alias(registry, is_positive, &["is_positive", "ispositive"]);
    register_alias(registry, is_negative, &["is_negative", "isnegative"]);
    register_alias(registry, is_even, &["is_even", "iseven"]);
    register_alias(registry, is_odd, &["is_odd", "isodd"]);
    register_alias(registry, is_nan, &["is_nan", "isnan"]);

    register_alias(registry, abs, &["abs"]);
    register_alias(registry, sign, &["sign", "sig"]);
    register_alias(registry, min, &["min"]);
    register_alias(registry, max, &["max"]);
    register_alias(registry, clamp, &["clamp"]);
    register_alias(registry, gcd, &["gcd"]);
    register_alias(registry, lcm, &["lcm"]);
    register_alias(registry, pow, &["pow"]);

    register_alias(registry, sqrt, &["sqrt"]);
    register_alias(registry, cbrt, &["cbrt"]);
    register_alias(registry, ln, &["ln"]);
    register_alias(registry, log, &["log"]);
    register_alias(registry, log2, &["log2"]);
    register_alias(registry, log10, &["log10"]);
    register_alias(registry, exp, &["exp"]);
    register_alias(registry, exp2, &["exp2"]);

    register_alias(registry, sin, &["sin"]);
    register_alias(registry, cos, &["cos"]);
    register_alias(registry, tan, &["tan"]);
    register_alias(registry, sec, &["sec"]);
    register_alias(registry, csc, &["csc"]);
    register_alias(registry, cot, &["cot"]);

    register_alias(registry, arcsin, &["arcsin", "asin"]);
    register_alias(registry, arccos, &["arccos", "acos"]);
    register_alias(registry, arctan, &["arctan", "atan"]);
    register_alias(registry, arcsec, &["arcsec", "asec"]);
    register_alias(registry, arccsc, &["arccsc", "acsc"]);
    register_alias(registry, arccot, &["arccot", "acot"]);
    register_alias(registry, arctan2, &["arctan2", "atan2"]);

    register_alias(registry, sinh, &["sinh"]);
    register_alias(registry, cosh, &["cosh"]);
    register_alias(registry, tanh, &["tanh"]);
}
