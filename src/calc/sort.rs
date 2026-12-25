//! calc's order of values, and its sort, which asks about pairs in a fixed
//! order: that decides the result when a script's own `precedes` is no order.
//!
//! Translated from `matsort` in `matfunc.c` and `precvalue` in `value.c` of calc 2.15.1.0 in December
//! 2026 and changed to use this port's values.
//!
//! Copyright (C) 1999-2007,2021-2023  David I. Bell and Ernest Bowen
//!
//! Calc is open software; you can redistribute it and/or modify it under
//! the terms of the version 2.1 of the GNU Lesser General Public License
//! as published by the Free Software Foundation.
//!
//! Calc is distributed in the hope that it will be useful, but WITHOUT
//! ANY WARRANTY; without even the implied warranty of MERCHANTABILITY
//! or FITNESS FOR A PARTICULAR PURPOSE. See the GNU Lesser General
//! Public License for more details.
//!
//! A copy of version 2.1 of the GNU Lesser General Public License is in the
//! file `COPYING-LGPL` beside this one.

use crate::value::Value;

/// The number calc gives a type of value: values of different types, which
/// have no order of their own, are sorted by it.
pub fn kind(value: &Value) -> i64 {
    match value {
        Value::Error(code) => -code,
        Value::Null => 0,
        Value::Number(_) => 2,
        Value::Complex(..) => 3,
        Value::Str(_) => 5,
        Value::Matrix(_) => 6,
        Value::List(_) => 7,
        Value::Hash(_) => 8,
        Value::Object(_) => 9,
        Value::File(_) => 10,
        Value::Rand(_) => 11,
        Value::Random(_) => 12,
        Value::Settings(_) => 13,
        Value::Sha1(_) => 14,
        Value::Block(b) if b.named.is_none() => 15,
        Value::Block(_) => 17,
        Value::Pointer(_) => 18,
        Value::Literal(_) => 20,
        // Not values in calc.
        Value::Function(..) | Value::Guarded(_) => 22,
    }
}

/// Merge runs of equal length, the later values first only where `precedes`
/// says so.
pub fn sort(
    values: Vec<Value>,
    mut precedes: impl FnMut(&Value, &Value) -> Result<bool, String>,
) -> Result<Vec<Value>, String> {
    let mut runs: Vec<Vec<Value>> = Vec::new();
    let mut rest = values.into_iter().peekable();
    while let Some(value) = rest.next() {
        runs.push(vec![value]);
        loop {
            let ready = match runs.as_slice() {
                [.., a, b] => rest.peek().is_none() || b.len() >= a.len(),
                _ => false,
            };
            if !ready {
                break;
            }
            let (Some(b), Some(a)) = (runs.pop(), runs.pop()) else {
                break;
            };
            runs.push(merge(a, b, &mut precedes)?);
        }
    }
    Ok(runs.pop().unwrap_or_default())
}

fn merge(
    a: Vec<Value>,
    b: Vec<Value>,
    precedes: &mut impl FnMut(&Value, &Value) -> Result<bool, String>,
) -> Result<Vec<Value>, String> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
    while let (Some(x), Some(y)) = (a.peek(), b.peek()) {
        let next = if precedes(y, x)? { b.next() } else { a.next() };
        out.extend(next);
    }
    out.extend(a);
    out.extend(b);
    Ok(out)
}
