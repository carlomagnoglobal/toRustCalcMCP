//! Strings as calc has them: sequences of octets, with operators over them.
//!
//! A `String` holds them one character per octet while every character is below
//! 256, so results such as `~"abc"` fit; other text counts as its UTF-8 bytes.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::number::Num;
use crate::parser::BinOp;
use crate::value::Value;

/// Longest string an operator will build.
const MAX: usize = 1 << 24;

/// The octets of a string.
pub fn bytes(s: &str) -> Vec<u8> {
    let narrow: Option<Vec<u8>> = s.chars().map(|c| u8::try_from(c).ok()).collect();
    narrow.unwrap_or_else(|| s.as_bytes().to_vec())
}

/// The string holding these octets.
pub fn string(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// Code as calc reads it, one character for each octet of its UTF-8.
pub fn source(text: &str) -> String {
    string(text.as_bytes())
}

/// Text to show: octets that are UTF-8 as the characters they stand for.
pub fn display(text: &str) -> String {
    String::from_utf8(bytes(text)).unwrap_or_else(|_| text.to_string())
}

/// The text up to the first NUL.
pub fn text(bytes: &[u8]) -> String {
    string(bytes.split(|&b| b == 0).next().unwrap_or_default())
}

/// `s` repeated to `|by|` times its length, reversed first when `by < 0`.
fn repeat(s: &str, by: &Num) -> Result<Value, String> {
    let mut octets = bytes(s);
    if by.is_negative() {
        octets.reverse();
    }
    let length = (by.abs() * Num::from_integer(BigInt::from(octets.len()))).to_integer();
    let length = length
        .to_usize()
        .filter(|&n| n <= MAX)
        .ok_or("string too long")?;
    let out: Vec<u8> = octets.iter().copied().cycle().take(length).collect();
    Ok(Value::Str(string(&out).into()))
}

/// Shift the bits of a string, whose first octet holds the lowest, keeping its
/// length.
fn shift(s: &str, by: i64) -> Value {
    let octets = bytes(s);
    let bits = octets.len() as i64 * 8;
    let out: Vec<u8> = (0..octets.len() as i64)
        .map(|i| {
            (0..8).fold(0u8, |byte, bit| {
                let from = (i * 8 + bit).saturating_sub(by);
                let set =
                    (0..bits).contains(&from) && octets[(from / 8) as usize] >> (from % 8) & 1 == 1;
                byte | (u8::from(set) << bit)
            })
        })
        .collect();
    Value::Str(string(&out).into())
}

/// Combine two strings octet by octet over `length` octets, short ones being
/// padded with zeros.
fn each(a: &str, b: &str, length: usize, f: impl Fn(u8, u8) -> u8) -> Value {
    let (a, b) = (bytes(a), bytes(b));
    let at = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(0);
    let out: Vec<u8> = (0..length).map(|i| f(at(&a, i), at(&b, i))).collect();
    Value::Str(string(&out).into())
}

/// An operator with a string on either side, if strings take it.
pub fn binary(op: BinOp, lv: &Value, rv: &Value) -> Option<Result<Value, String>> {
    let real = |v: &Value| match v {
        Value::Number(n) => Some(n.clone()),
        _ => None,
    };
    Some(match (op, lv, rv) {
        (BinOp::Add, Value::Str(a), Value::Str(b)) => {
            Ok(Value::Str(string(&[bytes(a), bytes(b)].concat()).into()))
        }
        (BinOp::Sub, Value::Str(a), Value::Str(b)) => {
            let mut out = bytes(a);
            out.extend(bytes(b).into_iter().rev());
            Ok(Value::Str(string(&out).into()))
        }
        (BinOp::Mul, Value::Str(s), n) | (BinOp::Mul, n, Value::Str(s)) => repeat(s, &real(n)?),
        (BinOp::Div, Value::Str(s), n) => {
            let n = real(n)?;
            if n.is_zero() {
                Err("division by zero".to_string())
            } else {
                repeat(s, &n.recip())
            }
        }
        (BinOp::BitOr, Value::Str(a), Value::Str(b)) => {
            Ok(each(a, b, bytes(a).len().max(bytes(b).len()), |x, y| x | y))
        }
        (BinOp::BitAnd, Value::Str(a), Value::Str(b)) => {
            Ok(each(a, b, bytes(a).len().min(bytes(b).len()), |x, y| x & y))
        }
        (BinOp::BitXor, Value::Str(a), Value::Str(b)) => {
            Ok(each(a, b, bytes(a).len().max(bytes(b).len()), |x, y| x ^ y))
        }
        (BinOp::AndNot, Value::Str(a), Value::Str(b)) => {
            Ok(each(a, b, bytes(a).len(), |x, y| x & !y))
        }
        (BinOp::Shl | BinOp::Shr, Value::Str(s), n) => {
            let n = real(n).filter(Num::is_integer)?;
            let by = n.to_integer().to_i64().unwrap_or(i64::MAX / 2);
            let by = by.clamp(-(MAX as i64) * 8, MAX as i64 * 8);
            Ok(shift(s, if op == BinOp::Shl { by } else { -by }))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_octet() {
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(bytes(&string(&all)), all);
        assert_eq!(shift("ab", 8), Value::text("\0a"));
    }
}
