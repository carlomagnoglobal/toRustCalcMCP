//! What calc's builtins say of arguments they cannot take: the text of the
//! mistakes that stop a line, the numbered errors whose tests are not in
//! `argcheck.rs`, and which functions hand back a null or an error value.
//!
//! The texts and the order of the tests are from `builtinfunc` and the `f_`
//! functions in `func.c`, and from `qfunc.c`, `qmod.c`, `value.c` and `blkcpy.c`, of calc
//! 2.15.1.0, taken in December 2026 and changed to use this port's values.
//!
//! Copyright (C) 1999-2007,2021-2023  David I. Bell, Landon Curt Noll and Ernest Bowen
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

use crate::calc::settings;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::number::Num;
use crate::value::{Atom, Value};

/// What calc makes of a call before working anything out.
pub enum Verdict {
    /// This value, without looking further.
    Gives(Value),
    /// A mistake: the name of a numbered error, or the text that stops the line.
    Fails(String),
}

/// The builtins that take real numbers and nothing else.
const NUMERIC: &str = " atan2 base base2 btrunc cfappr cfsim factor fcnt fib \
    frem gcd gcdrem hnrmod hypot iroot ismult isprime isqrt isrel issq jacobi lcm \
    lcmfact lfactor ltol meq minv mne near nextcand nextprime perm pfact pi pix pmod \
    popcnt prevcand prevprime ptest rand randbit random randombit rcin rcmul rcout \
    rcpow rcsq seed trunc ";

fn numeric(name: &str) -> bool {
    NUMERIC.contains(&format!(" {name} "))
}

fn number(v: &Value) -> Option<&Num> {
    match v {
        Value::Number(n) => Some(n),
        _ => None,
    }
}

fn whole(v: &Value) -> bool {
    number(v).is_some_and(Num::is_integer)
}

fn void(v: &Value) -> bool {
    matches!(v, Value::Null | Value::Error(_))
}

/// Neither a number nor anything with elements that are.
fn opaque(v: &Value) -> bool {
    matches!(v, Value::Str(_) | Value::Hash(_) | Value::Block(_))
}

fn below_one(v: &Value) -> bool {
    number(v).is_some_and(|n| n.is_positive() && n < &Num::one())
}

/// What calc says before its first look at the values themselves.
pub fn first(name: &str, a: &[Value]) -> Option<Verdict> {
    let fails = |error: &str| Some(Verdict::Fails(error.to_string()));
    let is_file = |v: &Value| matches!(v, Value::File(_));
    // The port also takes lists and the like, element by element.
    let taken = |v: &Value| {
        matches!(
            v,
            Value::Number(_)
                | Value::Complex(..)
                | Value::Matrix(_)
                | Value::List(_)
                | Value::Object(_)
        )
    };
    let fits = |(at, v): (usize, &Value)| match name {
        "btrunc" | "trunc" if at == 0 => taken(v),
        _ => number(v).is_some(),
    };
    if numeric(name) && !a.iter().enumerate().all(fits) {
        return Some(Verdict::Fails(not_real(name)));
    }
    if a.iter().all(|v| number(v).is_some()) {
        if let (Some(err), "isprime" | "nextprime" | "prevprime" | "pix") = (a.get(1), name) {
            if whole(err) && !whole(&a[0]) {
                return Some(Verdict::Gives(err.clone()));
            }
        }
        if let Some(text) = numbers(name, a) {
            return Some(Verdict::Fails(text));
        }
    }
    match (name, a) {
        ("config", [Value::Str(item), value]) if settings::beyond(item.as_str(), value) => {
            settings::refused(item.as_str(), value).map(Verdict::Fails)
        }
        ("epsilon", [value]) if settings::beyond("epsilon", value) => {
            settings::refused("epsilon", value).map(Verdict::Fails)
        }
        ("power", [x, y, eps])
            if number(eps).is_some_and(|e| *e >= Num::one())
                && [x, y]
                    .iter()
                    .all(|v| matches!(v, Value::Number(_) | Value::Complex(..)))
                && (number(y).is_none() || number(x).is_none_or(Num::is_negative)) =>
        {
            Some(Verdict::Fails(
                "Invalid epsilon value for complex power".to_string(),
            ))
        }
        ("abs", [v, _])
            if !matches!(
                v,
                Value::Number(_)
                    | Value::Complex(..)
                    | Value::Object(_)
                    | Value::Error(_)
                    | Value::Null
            ) =>
        {
            fails("E_ABS_1")
        }
        ("agd", [v, eps]) => {
            if number(eps).is_none_or(Num::is_zero) {
                fails("E_AGD_1")
            } else if !matches!(v, Value::Number(_) | Value::Complex(..)) {
                fails("E_AGD_2")
            } else if number(v).is_some_and(|n| !n.is_zero())
                && !number(eps).is_some_and(|e| e.abs() < Num::from_integer(1.into()))
            {
                fails("E_AGD_3")
            } else {
                None
            }
        }
        ("append", [Value::List(_)]) | ("insert", [Value::List(_), _]) => {
            Some(Verdict::Gives(Value::Null))
        }
        ("append", [v, ..]) if !matches!(v, Value::List(_)) => fails("E_APPEND"),
        ("push", [v, _, ..]) if !matches!(v, Value::List(_)) => fails("E_PUSH"),
        ("bit", [v, at]) if whole(at) && !matches!(v, Value::Number(_) | Value::Str(_)) => {
            fails("E_BIT_1")
        }
        ("blk", _) => {
            let named = matches!(a.first(), Some(Value::Str(_) | Value::Block(_)));
            let sizes = a.iter().skip(usize::from(named)).enumerate();
            let wrong = |(at, v): (usize, &Value)| {
                let n = match v {
                    Value::Null => return None,
                    _ if !whole(v) => return Some(2 * at + 1),
                    _ => number(v)?.numer(),
                };
                (n.is_negative() || n.bits() > 31).then_some(2 * at + 2)
            };
            sizes
                .take(2)
                .find_map(wrong)
                .and_then(|n| fails(&format!("E_BLK_{n}")))
        }
        ("blkfree", [v]) => match v {
            Value::Number(n) if !n.is_integer() || n.is_negative() => fails("E_BLKFREE_2"),
            Value::Number(n) if n.numer().bits() > 31 => fails("E_BLKFREE_3"),
            Value::Block(b) if b.named.is_none() => fails("E_BLKFREE_4"),
            Value::Number(_) | Value::Str(_) | Value::Block(_) => None,
            _ => fails("E_BLKFREE_4"),
        },
        ("ceil" | "floor", [v]) if opaque(v) => fails("E_APPR_1"),
        ("dp", [_, _])
            if !a
                .iter()
                .all(|v| matches!(v, Value::Matrix(_) | Value::List(_))) =>
        {
            fails("E_DP_1")
        }
        ("errsym", [Value::Null]) => Some(Verdict::Gives(Value::Str("E_0".to_string().into()))),
        ("strerror", [Value::Null]) => {
            Some(Verdict::Gives(Value::Str("No error".to_string().into())))
        }
        ("fflush", [_, ..]) if !a.iter().all(is_file) => fails("E_FFLUSH"),
        ("rewind", [_, ..]) if !a.iter().all(is_file) => fails("E_REWIND_1"),
        ("fputc", [v, _]) if !is_file(v) => fails("E_FPUTC_1"),
        ("hash", _) if a.iter().any(|v| matches!(v, Value::Error(_))) => {
            fails("Hashing unknown value")
        }
        ("sha1", _) if a.iter().any(|v| matches!(v, Value::Error(_))) => {
            fails("hashing an unknown value")
        }
        ("indices", [Value::Matrix(m), Value::Number(at)])
            if at.is_negative() || at >= &Num::from_integer(BigInt::from(m.data.len())) =>
        {
            Some(Verdict::Gives(Value::Null))
        }
        // One value that is not a list is its own greatest, least and sum.
        ("max" | "min" | "sum" | "avg", [v])
            if !matches!(v, Value::List(_) | Value::Object(_) | Value::Str(_)) =>
        {
            Some(Verdict::Gives(v.clone()))
        }
        ("max" | "min", _) => {
            let mut given = a.iter().filter(|v| !matches!(v, Value::Null));
            // An error is taken for the value to compare with if it comes first.
            let first = given.next()?;
            let next = given.find(|v| matches!(first, Value::Error(_)) || void(v));
            match (first, next) {
                (_, Some(error @ Value::Error(_))) | (error @ Value::Error(_), None) => {
                    Some(Verdict::Gives(error.clone()))
                }
                (_, Some(_)) => fails(&format!("E_{}", name.to_uppercase())),
                _ => None,
            }
        }
        ("hmean", [_, ..]) if a.iter().all(|v| matches!(v, Value::Null)) => {
            Some(Verdict::Gives(Value::Null))
        }
        ("setbit", [Value::Str(text), at] | [Value::Str(text), at, _]) if whole(at) => {
            let octets = crate::octets::bytes(text).len();
            match number(at)?.to_integer().to_usize() {
                Some(at) if at / 8 < octets => Some(Verdict::Gives(Value::Null)),
                _ => fails("E_SETBIT_2"),
            }
        }
        ("size", [Value::Error(_)]) => Some(Verdict::Gives(Value::Number(Num::zero()))),
        ("search" | "rsearch", [v, _, rest @ ..]) => {
            // Nothing is found between two places that leave no room, whatever is searched.
            let size = match v {
                Value::Block(b) => b.len(),
                Value::Matrix(_)
                | Value::List(_)
                | Value::Hash(_)
                | Value::Str(_)
                | Value::File(_)
                | Value::Object(_) => return None,
                v => usize::from(!void(v)),
            };
            if !rest.iter().all(|v| whole(v) || matches!(v, Value::Null)) {
                return None;
            }
            let size = BigInt::from(size);
            let place = |at: usize| Some(number(rest.get(at)?)?.to_integer());
            let mut start = place(0).map(|at| match at.is_negative() {
                true => (at + &size).max(BigInt::zero()),
                false => at,
            });
            let mut end = place(1).map(|at| match at.is_positive() {
                true => at.min(size.clone()),
                false => at + &size,
            });
            if name == "rsearch" && rest.len() < 2 {
                end = start.take().map(|at| at + 1);
            }
            let empty = start.unwrap_or_default() >= end.unwrap_or(size);
            match empty {
                true => Some(Verdict::Gives(Value::Null)),
                false => fails(&format!("E_{}_1", name.to_uppercase())),
            }
        }
        _ => None,
    }
}

/// What calc says once the tests in `argcheck.rs` have passed: the functions
/// that work on any value hand back a null or an error value.
pub fn second(name: &str, a: &[Value]) -> Option<Verdict> {
    let fails = |error: &str| Some(Verdict::Fails(error.to_string()));
    let looked_at = match name {
        "abs" | "appr" | "bround" | "ceil" | "comb" | "conj" | "floor" | "frac" | "int"
        | "inverse" | "norm" | "power" | "root" | "round" | "scale" | "sgn" | "sqrt" => 1,
        "mmin" | "mod" | "quo" => 2,
        _ => 0,
    };
    // An error goes before a null.
    let given = a.iter().take(looked_at);
    let passed = given.clone().find(|v| matches!(v, Value::Error(_)));
    if let Some(v) = passed.or_else(|| given.clone().find(|v| matches!(v, Value::Null))) {
        let empty = matches!(v, Value::Null);
        // The reciprocal of what `1/0` gives is 0.
        if name == "inverse" && matches!(v, Value::Error(10001)) {
            return Some(Verdict::Gives(Value::Number(Num::zero())));
        }
        // `comb(x, 0)` is 1 and `comb(x, -1)` is 0, whatever x is.
        let settled = name == "comb" && number(&a[1]).is_some_and(|n| !n.is_positive());
        if !settled && !(empty && matches!(name, "abs" | "appr" | "frac" | "sgn")) {
            return Some(Verdict::Gives(v.clone()));
        }
    }
    let (source, target) = match (name, a) {
        ("copy", [source, target, ..]) | ("blkcpy", [target, source, ..]) => (source, target),
        ("comb", [v, k]) => {
            let k = number(k)?;
            return match v {
                _ if k.is_one() => Some(Verdict::Gives(v.clone())),
                Value::Number(_) | Value::Complex(..) | Value::Object(_) => None,
                _ if k.is_positive() => fails("E_DECV"),
                _ => Some(Verdict::Gives(Value::Number(match k.is_zero() {
                    true => Num::one(),
                    false => Num::zero(),
                }))),
            };
        }
        _ => return None,
    };
    let copies = |v: &Value| {
        !matches!(
            v,
            Value::Null | Value::Error(_) | Value::Complex(..) | Value::Hash(_) | Value::Object(_)
        )
    };
    if !copies(source) {
        fails("E_COPY_09")
    } else if !copies(target) {
        fails("E_COPY_11")
    } else {
        None
    }
}

/// The sign of what `minv(x, m)` gives, for `rest` out of |m|: whether to take
/// |m| off, by the bits of `config("mod")`.
pub fn below_zero(rest: &BigInt, modulus: &BigInt, mode: u8) -> bool {
    let other = modulus.abs() - rest;
    if mode & 16 != 0 && rest != &other {
        return rest > &other;
    }
    (mode & 4 == 0 && modulus.is_negative()) ^ (mode & 1 != 0)
}

fn not_real(name: &str) -> String {
    format!("Non-real argument for builtin function {name}")
}

/// The text calc stops with for real numbers that `name` cannot take.
fn numbers(name: &str, a: &[Value]) -> Option<String> {
    let broken = |at: usize| a.get(at).is_some_and(|v| !whole(v));
    let any = (0..a.len()).any(broken);
    let sign = |at: usize| {
        a.get(at)
            .and_then(number)
            .map_or(0, |n| match n.is_positive() {
                true => 1,
                false => -i32::from(n.is_negative()),
            })
    };
    let when = |wrong: bool, text: &str| wrong.then(|| text.to_string());
    match name {
        "btrunc" | "trunc" => when(broken(1), "Bad number of places for qtrunc"),
        "factor" => when(broken(1), "non-integral arg 2 for builtin factor")
            .or_else(|| when(broken(0), "non-integral arg 1 for builtin pfactor")),
        "fact" | "pfact" => when(any, "Non-integral factorial")
            .or_else(|| when(sign(0) < 0, "Negative argument for factorial")),
        "isqrt" => when(sign(0) < 0, "Square root of negative number for isqrt"),
        "fcnt" => when(any, "Non-integral argument for fcnt"),
        "fib" => when(any, "Non-integral Fibonacci number"),
        "frem" => when(any, "Non-integers for factor removal"),
        "gcdrem" => when(any, "Non-integers for gcdrem"),
        "isrel" => when(any, "Non-integer for isrel"),
        "jacobi" => when(any, "Non-integral arguments for jacobi"),
        "lcmfact" => when(any, "Non-integral lcmfact")
            .or_else(|| when(sign(0) <= 0, "Non-positive argument for lcmfact")),
        "lfactor" => when(any, "Non-integers for lowfactor").or_else(|| {
            let most = Num::from_integer(BigInt::from(203_280_221));
            let count = number(a.get(1)?)?;
            when(sign(1) < 0 || count > &most, "lowfactor count is too large")
        }),
        "minv" => when(any, "Non-integers for minv"),
        "pmod" => when(any, "Non-integers for pmod")
            .or_else(|| when(sign(1) < 0, "Negative power for pmod")),
        "ptest" => when(any, "Bad arguments for ptest"),
        "xor" => when(any && a.len() > 1, "Non-integers for bitwise xor"),
        "makelist" => when(any || sign(0) < 0, "Bad argument for makelist"),
        "perm" => when(broken(1), "Non-integral second arg for permutation"),
        "iroot" => {
            when(broken(1) || sign(1) <= 0, "Taking number to bad root value").or_else(|| {
                let root = number(a.get(1)?)?;
                if sign(0) < 0
                    && root.numer().is_even()
                    && root > &Num::from_integer(BigInt::from(2))
                {
                    return Some("Even root of negative number".to_string());
                }
                let square = root == &Num::from_integer(BigInt::from(2));
                when(
                    square && sign(0) < 0,
                    "Square root of negative number for isqrt",
                )
            })
        }
        "hnrmod" => when(broken(0), "1st arg of hnrmod (v) must be an integer")
            .or_else(|| {
                when(
                    broken(1) || sign(1) <= 0,
                    "2nd arg of hnrmod (h) must be an integer > 0",
                )
            })
            .or_else(|| {
                when(
                    broken(2) || sign(2) <= 0,
                    "3rd arg of hnrmod (n) must be an integer > 0",
                )
            })
            .or_else(|| {
                let r = number(a.get(3)?)?;
                when(
                    !r.is_zero() && !r.abs().is_one(),
                    "4th arg of hnrmod (r) must be -1, 0 or 1",
                )
            }),
        "isprime" => when(broken(1), "2nd isprime arg must be an integer")
            .or_else(|| when(broken(0), "non-integral arg for builtin function isprime")),
        "nextprime" | "prevprime" | "pix" => {
            when(broken(1), &format!("2nd {name} arg must be an integer")).or_else(|| {
                let text = format!("non-integral arg 1 for builtin function {name}");
                when(broken(0), &text)
            })
        }
        "nextcand" | "prevcand" => when(
            broken(0),
            &format!("{name} search arg (1st) must be an integer"),
        )
        .or_else(|| {
            let text = format!("{name} count arg (2nd) must be an integer or omitted");
            when(broken(1), &text)
        }),
        "atan2" | "hypot" if a.len() == 3 => {
            when(sign(2) == 0, &format!("Zero epsilon value for {name}"))
        }
        "pi" if a.len() == 1 => when(sign(0) == 0, "zero epsilon value for pi"),
        "power" => when(sign(0) == 0 && sign(1) < 0, "Negative power of zero"),
        "ltol" => {
            let leg = number(a.first()?)?;
            when(leg.abs() > Num::one(), "Leg too large for ltol")
        }
        "near" => when(
            a.get(2).is_some_and(|eps| !below_one(eps)),
            "Invalid value for near epsilon: must be: 0 < epsilon < 1",
        ),
        "polar" => when(
            a.get(2)
                .is_some_and(|eps| number(eps).is_some_and(|n| n >= &Num::one())),
            "Invalid epsilon value for complex polar",
        ),
        "rcin" | "rcmul" | "rcout" | "rcpow" | "rcsq" => {
            let (modulus, values) = a.split_last()?;
            let text = match name {
                "rcin" => "Non-integer for qredcin".to_string(),
                _ => format!("Non-integer argument for {name}"),
            };
            let whole_and_positive = |m: &Num| m.is_integer() && m.is_positive();
            let even = |m: &Num| m.numer().is_even();
            when(!values.iter().all(whole), &text)
                .or_else(|| {
                    let text = "Negative exponent argument for rcpow";
                    when(name == "rcpow" && sign(1) < 0, text)
                })
                .or_else(|| {
                    let text = "REDC modulus must be positive odd integer";
                    when(!number(modulus).is_some_and(whole_and_positive), text)
                })
                .or_else(|| {
                    let text = "REDC requires positive odd modulus";
                    when(number(modulus).is_some_and(even), text)
                })
        }
        _ => None,
    }
}

/// The text calc stops with, for a call that has failed. `defined` tells
/// whether there is a function of that name.
pub fn explain(name: &str, a: &[Value], defined: impl Fn(&str) -> bool) -> Option<String> {
    if let Some(Verdict::Fails(text)) = first(name, a) {
        return (!text.starts_with("E_")).then_some(text);
    }
    let v = a.first()?;
    match (name, a) {
        ("config", [Value::Str(item), rest @ ..]) => {
            return settings::refused(item.as_str(), rest.first().unwrap_or(&Value::Null));
        }
        ("config", _) => return Some("Non-string for config".to_string()),
        ("epsilon", [value]) => return settings::refused(name, value),
        _ => {}
    }
    if let Some(text) = random(name, a) {
        return Some(text.to_string());
    }
    let real = number(v).is_some();
    let list = matches!(v, Value::List(_));
    let listed = list || matches!(v, Value::Matrix(_));
    let when = |wrong: bool, text: &str| wrong.then(|| text.to_string());
    match name {
        _ if numeric(name) => when(a.iter().any(|v| number(v).is_none()), &not_real(name)),
        "den" => when(!real, "Denominator of non-number"),
        "num" => when(!real, "Numerator of non-number"),
        "re" => when(!real, "Taking real part of non-number"),
        "im" => when(!real, "Taking imaginary part of non-number"),
        "fact" => when(!real, "Non-real argument for fact()"),
        "isdefined" | "isobjtype" => when(
            !matches!(v, Value::Str(_)),
            &format!("Non-string argument for {name}"),
        ),
        "makelist" => when(!whole(v), "Bad argument for makelist"),
        "reverse" | "sort" => when(!listed, &format!("Bad argument type for {name}")),
        "strpos" => when(
            !a.iter().all(|v| matches!(v, Value::Str(_))),
            "Non-string argument for index",
        ),
        "delete" => when(
            list && a.get(1).is_some_and(whole),
            "Index out of bounds for list deletion",
        ),
        "select" if !list => Some("Non-list first argument for select".to_string()),
        "count" | "forall" | "select" => {
            let what = if name == "forall" { name } else { "select" };
            match a.get(1)? {
                Value::Str(f) if !defined(f) => Some(format!("Undefined function for {what}")),
                Value::Str(_) if name == "count" => when(!listed, "Bad argument type for count"),
                Value::Str(_) => when(!listed, "Non list or matrix first argument for forall"),
                Value::Function(..) => None,
                _ => Some(format!("Non-string second argument for {what}")),
            }
        }
        _ => None,
    }
}

/// What calc says when `errmax` is passed.
pub fn too_many_errors(code: i64) -> String {
    format!("Error {code} caused errcount to exceed errmax")
}

/// `x.name` where `x` has no elements.
pub const NO_ELEMENTS: &str = "Not initializing matrix, object or list";

/// Seeds and moduli below this are special to `srandom`.
fn limit() -> Num {
    Num::from_integer((1u64 << 32).into())
}

/// What is wrong with the modulus given to `srandom`.
fn modulus(v: &Value) -> Option<&'static str> {
    let n = number(v)?;
    let one = Num::from_integer(1.into());
    if n.is_zero() {
        Some("srandom newn == 0 reserved for future use")
    } else if n.is_negative() {
        Some("srandom newn must be [1,20] or >= 2^32")
    } else if *n < limit() {
        (*n > Num::from_integer(20.into())).then_some("srandom small newn must be [1,20]")
    } else {
        let quarter = (n - &one) / Num::from_integer(4.into());
        (!quarter.is_integer()).then_some("srandom large newn must be 1 mod 4")
    }
}

/// What the random functions say, once they have failed.
fn random(name: &str, a: &[Value]) -> Option<&'static str> {
    let broken = |at: usize| a.get(at).is_some_and(|v| !whole(v));
    let when = |wrong: bool, text| wrong.then_some(text);
    let either = |first, second| if name.ends_with('m') { second } else { first };
    match name {
        "rand" | "random" => match a.len() {
            1 if broken(0) => Some(either(
                "rand limit must be an integer",
                "random limit must be an integer",
            )),
            1 => Some(either("rand limit must > 0", "random limit must > 0")),
            _ if broken(0) || broken(1) => Some(either(
                "rand range must be integers",
                "random range must be integers",
            )),
            _ => when(
                number(&a[0]) >= number(&a[1]),
                "srand low range >= beyond range",
            ),
        },
        "randbit" => when(broken(0), "rand bit count must be an integer"),
        "randombit" => when(broken(0), "random bit count must be an integer"),
        "srand" => match a.first()? {
            Value::Number(n) if !n.is_integer() => Some("srand number seed must be an integer"),
            Value::Number(_) => Some("neg seeds for srand reserved for future use"),
            Value::Matrix(m) if m.data.len() < 100 => Some("matrix for srand has < 100 elements"),
            Value::Matrix(_) => Some("matrix for srand must contain ints"),
            _ => Some("illegal type of arg passed to srand()"),
        },
        "srandom" => {
            const PLACES: [&str; 4] = [
                "srandom seed must be an integer",
                "srandom 2nd arg must be an integer",
                "srandom 3rd arg must be an integer",
                "srandom 4th arg must be an integer",
            ];
            let small = |at: usize| number(&a[at]).is_some_and(|n| *n < limit());
            match a.len() {
                1 if number(&a[0]).is_none() => Some("illegal type of arg passed to srandom()"),
                1 if broken(0) => Some("srandom number seed must be an integer"),
                2 if broken(0) => Some(PLACES[0]),
                2 if broken(1) => Some("srandom Blum modulus must be an integer"),
                3 => Some("bad arg count to srandom()"),
                4 if (0..4).any(broken) => (0..4).find(|at| broken(*at)).map(|at| PLACES[at]),
                2 if modulus(&a[1]).is_some() => modulus(&a[1]),
                4 if !small(0) => Some("srandom trials count is excessive"),
                _ => when(
                    small(0) && number(&a[0]).is_some_and(|n| !n.is_zero()),
                    "srandom seed must be 0 or >= 2^32",
                ),
            }
        }
        _ => None,
    }
}

/// What is being indexed, as far as calc's complaint depends on it.
#[derive(Clone, Copy)]
pub enum Shape {
    /// With this many dimensions.
    Matrix(usize),
    List,
    Association,
    Object,
    Text,
    Block,
    Other,
}

impl Shape {
    pub fn of(value: &Value) -> Shape {
        match value {
            Value::Matrix(m) => Shape::Matrix(m.dims.len()),
            Value::List(_) => Shape::List,
            Value::Hash(_) => Shape::Association,
            Value::Object(_) => Shape::Object,
            Value::Str(_) => Shape::Text,
            Value::Block(_) => Shape::Block,
            _ => Shape::Other,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Shape::Matrix(_) => "matrix",
            Shape::List => "list",
            Shape::Association => "association",
            Shape::Object => "object",
            Shape::Text => "string",
            Shape::Block => "block",
            Shape::Other => "value",
        }
    }

    /// Why `x[[at]]` failed.
    pub fn no_position(self, at: i64) -> String {
        match self {
            Shape::Text | Shape::Block | Shape::Other => {
                "Bad variable type for fast indexing".to_string()
            }
            _ if at < 0 => "Index out of range for fast indexing".to_string(),
            _ => format!("Index out of bounds for {}", self.name()),
        }
    }

    /// Why `x[a, b, ..]` failed. `used` indices led from the start to here.
    pub fn no_element(self, indices: &[Atom], used: usize) -> String {
        let what = self.name();
        let left = &indices[used.min(indices.len())..];
        if left.is_empty() && matches!(self, Shape::List) {
            return "list has only one dimension".to_string();
        }
        match self {
            Shape::Object | Shape::Other if used > 0 => {
                return "Non-matrix argument for matindex".to_string();
            }
            Shape::Object | Shape::Other => return "Illegal value for indexing".to_string(),
            Shape::Matrix(dims) if left.len() < dims => {
                let given = left.len();
                return format!("Indexing a {dims}d matrix as a {given}d matrix");
            }
            _ => {}
        }
        let taken = match self {
            Shape::Matrix(dims) => dims,
            _ => 1,
        };
        for index in left.iter().take(taken) {
            match index {
                Atom::Num(n) if n.is_integer() => {}
                Atom::Num(_) => return format!("Non-integral index for {what}"),
                _ => return format!("Non-numeric index for {what}"),
            }
        }
        format!("Index out of bounds for {what}")
    }
}
