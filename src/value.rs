//! Values: numbers, strings, null, or functions.

use crate::config::{Config, Mode};
use crate::matrix::{self, Matrix, Object};
use crate::number::{self, Num};
use crate::parser::Expr;
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};
use std::rc::{Rc, Weak};

/// A string. Copies share it, as in calc, so that an address can tell one
/// from another with the same text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Text(Rc<String>);

impl Text {
    pub fn into_bytes(self) -> Vec<u8> {
        self.into_string().into_bytes()
    }

    /// The text by itself.
    pub fn into_string(self) -> String {
        Rc::try_unwrap(self.0).unwrap_or_else(|shared| (*shared).clone())
    }
}

impl std::ops::Deref for Text {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}

impl std::ops::DerefMut for Text {
    fn deref_mut(&mut self) -> &mut String {
        Rc::make_mut(&mut self.0)
    }
}

impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl FromIterator<char> for Text {
    fn from_iter<I: IntoIterator<Item = char>>(all: I) -> Text {
        all.into_iter().collect::<String>().into()
    }
}

/// A `Text` can be used where a file name or an argument is wanted.
impl<T: ?Sized> AsRef<T> for Text
where
    String: AsRef<T>,
{
    fn as_ref(&self) -> &T {
        (*self.0).as_ref()
    }
}

impl std::borrow::Borrow<str> for Text {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq<str> for Text {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl From<String> for Text {
    fn from(text: String) -> Text {
        Text(Rc::new(text))
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Text {
        text.to_string().into()
    }
}

impl From<std::borrow::Cow<'_, str>> for Text {
    fn from(text: std::borrow::Cow<'_, str>) -> Text {
        text.into_owned().into()
    }
}

impl From<Text> for String {
    fn from(text: Text) -> String {
        text.into_string()
    }
}

/// The address of a number or string itself. It does not keep what it points
/// at: once every holder is gone, it gives null.
#[derive(Clone, Debug)]
pub enum Itself {
    Number(Weak<num_rational::BigRational>),
    Text(Weak<String>),
}

impl Itself {
    pub fn of(value: &Value) -> Option<Itself> {
        match value {
            Value::Number(n) => Some(Itself::Number(n.downgrade())),
            Value::Str(text) => Some(Itself::Text(Rc::downgrade(&text.0))),
            _ => None,
        }
    }

    pub fn value(&self) -> Value {
        match self {
            Itself::Number(n) => Num::upgrade(n).map(Value::Number),
            Itself::Text(text) => text.upgrade().map(|text| Value::Str(Text(text))),
        }
        .unwrap_or(Value::Null)
    }
}

impl PartialEq for Itself {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Itself::Number(a), Itself::Number(b)) => Weak::ptr_eq(a, b),
            (Itself::Text(a), Itself::Text(b)) => Weak::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Value {
    /// A stored value and the status `protect()` gave it. Only variables and
    /// elements hold these; `Interp::eval` hands out the value inside.
    Guarded(Box<(Value, u16)>),
    Number(Num),
    Complex(Num, Num), // real, imaginary
    Str(Text),
    Null,
    /// calc's error value, by code.
    Error(i64),
    Function(Vec<String>, Rc<Expr>), // params, body (as Expr)
    List(Vec<Value>),                // homogeneous list
    Hash(Assoc),
    /// What `config("all")` saves.
    Settings(Assoc),
    File(i64),                     // descriptor of an open or closed file
    Sha1(Box<crate::sha1::State>), // calc's HASH state
    /// Shared until one of its holders changes it.
    Matrix(Rc<Matrix>),
    Object(Box<Object>),
    Block(Box<crate::block::Block>),
    Pointer(Box<crate::place::Place>),
    /// calc's pointer to a number or string itself, as `&*a` and `&24` give.
    Literal(Itself),
    /// A state of calc's `rand()`.
    Rand(Box<crate::rand::Generator>),
    /// A state of calc's `random()`.
    Random(Box<crate::blum::Blum>),
}

/// One index of an association element: calc allows any number of them.
#[derive(Clone, Debug)]
pub enum Atom {
    Num(Num),
    Str(String),
    /// Any other value, told apart by how it is made up.
    Other(String, Box<Value>),
}

impl Atom {
    /// What indices are told apart and ordered by.
    fn key(&self) -> (u8, Option<&Num>, &str) {
        match self {
            Atom::Num(n) => (0, Some(n), ""),
            Atom::Str(s) => (1, None, s),
            Atom::Other(text, _) => (2, None, text),
        }
    }
}

impl PartialEq for Atom {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Atom {}

impl PartialOrd for Atom {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Atom {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key().cmp(&other.key())
    }
}

impl Atom {
    pub fn from_value(value: &Value) -> Result<Atom, String> {
        match value {
            Value::Number(n) => Ok(Atom::Num(n.clone())),
            Value::Str(s) => Ok(Atom::Str(s.to_string())),
            _ => Ok(Atom::Other(format!("{value:?}"), Box::new(value.clone()))),
        }
    }

    pub fn value(&self) -> Value {
        match self {
            Atom::Num(n) => Value::Number(n.clone()),
            Atom::Str(s) => Value::Str(s.clone().into()),
            Atom::Other(_, value) => (**value).clone(),
        }
    }

    /// The position this index means in a list or matrix.
    pub fn position(&self) -> Result<i64, String> {
        match self {
            Atom::Num(n) if n.is_integer() => {
                num_traits::ToPrimitive::to_i64(n.numer()).ok_or("index out of range".to_string())
            }
            _ => Err("index must be an integer".to_string()),
        }
    }
}

pub use crate::assoc::Assoc;

/// What `protect()` can forbid; see `help protect`.
pub mod guard {
    pub const NO_ASSIGN_TO: u16 = 1;
    pub const NO_NEW_VALUE: u16 = 2;
    pub const NO_NEW_TYPE: u16 = 4;
    pub const NO_ERROR: u16 = 8;
    pub const NO_COPY_TO: u16 = 16;
    pub const NO_RELOCATE: u16 = 32;
    pub const NO_ASSIGN_FROM: u16 = 64;
    pub const NO_COPY_FROM: u16 = 128;
}

/// calc keeps a protection status with each value it stores.
impl Value {
    pub fn status(&self) -> u16 {
        match self {
            Value::Guarded(inner) => inner.1,
            _ => 0,
        }
    }

    /// The value without its own status; its elements keep theirs.
    pub fn bare(self) -> Value {
        match self {
            Value::Guarded(inner) => inner.0,
            other => other,
        }
    }

    pub fn bare_ref(&self) -> &Value {
        match self {
            Value::Guarded(inner) => &inner.0,
            other => other,
        }
    }

    pub fn bare_mut(&mut self) -> &mut Value {
        match self {
            Value::Guarded(inner) => &mut inner.0,
            other => other,
        }
    }

    pub fn guarded(self, status: u16) -> Value {
        match status {
            0 => self.bare(),
            _ => Value::Guarded(Box::new((self.bare(), status))),
        }
    }

    /// The elements of a value that has some.
    fn elements_mut(&mut self) -> Vec<&mut Value> {
        match self.bare_mut() {
            Value::List(items) => items.iter_mut().collect(),
            Value::Matrix(m) => Rc::make_mut(m).data.iter_mut().collect(),
            Value::Object(o) => o.values.iter_mut().collect(),
            Value::Hash(map) => map.values_mut().collect(),
            _ => Vec::new(),
        }
    }

    /// The value without any status, down to its last element.
    pub fn stripped(self) -> Value {
        let mut value = self.bare();
        for slot in value.elements_mut() {
            *slot = std::mem::replace(slot, Value::Null).stripped();
        }
        value
    }

    /// Change the status as `protect` does, `depth` levels down.
    pub fn protect(&mut self, change: i32, depth: usize) {
        let bits = change.unsigned_abs() as u16;
        let status = match change {
            0 => 0,
            1.. => self.status() | bits,
            _ => self.status() & !bits,
        };
        *self = std::mem::replace(self, Value::Null).guarded(status);
        if depth > 0 {
            for slot in self.elements_mut() {
                slot.protect(change, depth - 1);
            }
        }
    }

    /// What `new` becomes when stored over this value, or which protection
    /// forbids it.
    pub fn replaced_by(&self, new: Value) -> Result<Value, u16> {
        let status = self.status();
        let kind = |v: &Value| std::mem::discriminant(v.bare_ref());
        let forbids = |bit: u16| status & bit != 0;
        if forbids(guard::NO_ASSIGN_TO) {
            Err(guard::NO_ASSIGN_TO)
        } else if forbids(guard::NO_NEW_VALUE) && *self != new {
            Err(guard::NO_NEW_VALUE)
        } else if forbids(guard::NO_NEW_TYPE) && kind(self) != kind(&new) {
            Err(guard::NO_NEW_TYPE)
        } else if forbids(guard::NO_ERROR) && matches!(new.bare_ref(), Value::Error(_)) {
            Err(guard::NO_ERROR)
        } else {
            let status = status | new.status();
            Ok(new.guarded(status))
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self.bare_ref(), other.bare_ref()) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Complex(ar, ai), Value::Complex(br, bi)) => ar == br && ai == bi,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::Error(a), Value::Error(b)) => a == b,
            (Value::File(a), Value::File(b)) => a == b,
            (Value::Sha1(a), Value::Sha1(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Hash(a), Value::Hash(b)) => a == b,
            (Value::Random(a), Value::Random(b)) => a == b,
            (Value::Settings(a), Value::Settings(b)) => a == b,
            (Value::Block(a), Value::Block(b)) => a == b,
            (Value::Pointer(a), Value::Pointer(b)) => a == b,
            (Value::Literal(a), Value::Literal(b)) => a == b,
            (Value::Rand(a), Value::Rand(b)) => a == b,
            (Value::Matrix(a), Value::Matrix(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => a == b,
            // Functions are not compared for equality
            _ => false,
        }
    }
}

impl Value {
    pub fn as_number(&self) -> Result<&Num, String> {
        match self {
            Value::Number(n) => Ok(n),
            _ => Err("not a number".to_string()),
        }
    }

    /// A string.
    pub fn text(text: impl Into<Text>) -> Value {
        Value::Str(text.into())
    }

    pub fn boolean(b: bool) -> Value {
        Value::Number(if b { Num::one() } else { Num::zero() })
    }

    pub fn render(&self, cfg: &Config) -> String {
        match self {
            Value::Number(n) => part_text(n, cfg),
            Value::Complex(re, im) => complex_text(re, im, cfg),
            // As in calc, writing stops at a NUL.
            Value::Str(s) => s.split('\0').next().unwrap_or_default().to_string(),
            Value::File(fd) => format!("file({fd})"),
            Value::Sha1(_) => "sha1 hash state".to_string(),
            Value::Matrix(m) => framed(matrix::matrix_text(m, cfg), cfg),
            Value::Object(o) => matrix::object_text(o, cfg),
            Value::Guarded(inner) => inner.0.render(cfg),
            Value::Null => String::new(),
            Value::Function(_, _) => String::new(), // Functions don't render
            Value::Error(code) => crate::errors::text(*code),
            Value::List(items) if items.is_empty() => matrix::list_text(items, cfg),
            Value::List(items) => framed(matrix::list_text(items, cfg), cfg),
            Value::Hash(map) => framed(matrix::assoc_text(map, cfg), cfg),
            Value::Settings(all) => matrix::settings_text(all, cfg),
            Value::Block(b) => b.show(),
            // As in calc, whose variables have an address to show as well.
            Value::Pointer(_) => "v-ptr".to_string(),
            Value::Literal(Itself::Number(n)) => format!("n_ptr: {:p}", n.as_ptr()),
            Value::Literal(Itself::Text(text)) => format!("s_ptr: {:p}", text.as_ptr()),
            Value::Rand(_) => "RAND state".to_string(),
            Value::Random(_) => "RANDOM state".to_string(),
        }
    }
}

/// One real number in the given display mode.
fn framed(text: String, cfg: &Config) -> String {
    match cfg.framed && cfg.maxprint > 0 {
        true => format!("\n{text}\n"),
        false => text,
    }
}

/// calc's `estr`: a value as text that gives it again when evaluated.
pub fn source_text(value: &Value, cfg: &Config) -> String {
    let exact = Config {
        mode: Mode::Frac,
        mode2: None,
        complex_space: false,
        fraction_space: false,
        ..cfg.clone()
    };
    let all = |values: &[Value]| {
        let values: Vec<String> = values.iter().map(|v| source_text(v, &exact)).collect();
        values.join(",")
    };
    let filled = |head: String, values: String| match values.is_empty() {
        true => head,
        false => format!("{head}={{{values}}}"),
    };
    match value {
        Value::Null => "\"\"".to_string(),
        Value::Error(code) => format!("error({code})"),
        Value::Number(_) | Value::Complex(..) => value.render(&exact),
        Value::Str(text) => format!("\"{}\"", escaped(text)),
        Value::List(items) => format!("list({})", all(items)),
        Value::Matrix(m) if m.dims.is_empty() => filled("(mat[])".to_string(), all(&m.data)),
        Value::Matrix(m) => filled(format!("mat[{}]", matrix::ranges(m)), all(&m.data)),
        Value::Object(o) => filled(format!("obj {}", o.kind.name), all(&o.values)),
        Value::Block(b) => {
            let octets: Vec<String> = b.bytes().iter().map(u8::to_string).collect();
            let name = b.named.as_ref().map(|(_, name)| format!("\"{name}\","));
            let name = name.unwrap_or_default();
            let head = format!("blk({name}{},{})", octets.len(), b.chunk());
            filled(head, octets.join(","))
        }
        _ => "\"???\"".to_string(),
    }
}

/// A string's text with what cannot be printed written as escapes.
fn escaped(text: &str) -> String {
    let octets = crate::octets::bytes(text);
    let mut out = String::new();
    for (at, &octet) in octets.iter().enumerate() {
        match octet {
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            7 => out.push_str("\\a"),
            8 => out.push_str("\\b"),
            11 => out.push_str("\\v"),
            12 => out.push_str("\\f"),
            27 => out.push_str("\\e"),
            // Before an octal digit it takes all of its own.
            0 if matches!(octets.get(at + 1), Some(b'0'..=b'7')) => out.push_str("\\000"),
            0 => out.push_str("\\0"),
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            32..=126 => out.push(octet.into()),
            _ => out.push_str(&format!("\\x{octet:02x}")),
        }
    }
    out
}

/// A number, followed by how `config("mode2")` has it as a comment.
fn part_text(n: &Num, cfg: &Config) -> String {
    let text = number_text(n, cfg, cfg.mode);
    match cfg.mode2 {
        Some(mode) => format!("{text} /* {} */", number_text(n, cfg, mode)),
        None => text,
    }
}

/// `re+imi`, each part printed as a number of its own. In fraction mode the
/// `i` follows the numerator: `1/3+2i/3`.
fn complex_text(re: &Num, im: &Num, cfg: &Config) -> String {
    if im.is_zero() {
        return part_text(re, cfg);
    }
    let size = im.abs();
    let sign = match (im.is_negative(), re.is_zero()) {
        (true, _) => "-",
        (false, true) => "",
        (false, false) => "+",
    };
    let real = match re.is_zero() {
        true => String::new(),
        false => part_text(re, cfg),
    };
    if cfg.mode == Mode::Frac {
        let text = number_text(&size, cfg, Mode::Frac);
        let imaginary = match text.split_once('/') {
            Some((over, _)) => {
                let over = over.trim_end();
                format!("{over}i{}", &text[over.len()..])
            }
            None => format!("{text}i"),
        };
        return format!("{real}{sign}{imaginary}");
    }
    let space = if cfg.complex_space { " " } else { "" };
    format!("{real}{space}{sign}{space}{}i", part_text(&size, cfg))
}

fn number_text(n: &Num, cfg: &Config, mode: Mode) -> String {
    let decimal = |x: &Num| decimal_text(x, cfg);
    match mode {
        Mode::Real if cfg.obase != 10 => number::to_string_in_base(n, cfg.obase, cfg.display),
        Mode::Real => decimal(n),
        Mode::Frac if n.is_integer() => number::to_base(n.numer(), cfg.obase),
        Mode::Frac => format!(
            "{}{}{}",
            number::to_base(n.numer(), cfg.obase),
            if cfg.fraction_space { " / " } else { "/" },
            number::to_base(n.denom(), cfg.obase)
        ),
        Mode::Int => {
            // Rounded to even, with `~` when something was dropped.
            let whole = number::appr(n, &Num::one(), 24);
            let mark = match (cfg.tilde && !n.is_integer(), cfg.tilde_space) {
                (false, _) => "",
                (true, false) => "~",
                (true, true) => "~ ",
            };
            format!("{mark}{}", number::to_base(whole.numer(), cfg.obase))
        }
        Mode::Hex => radix_fraction(n, 16, "0x", 10),
        Mode::Oct => radix_fraction(n, 8, "0", 8),
        Mode::Bin => radix_fraction(n, 2, "0b", 2),
        Mode::Sci => scientific(n, cfg, 1),
        Mode::Eng => scientific(n, cfg, 3),
    }
}

/// calc's hexadecimal, octal and binary modes write exact fractions, with a
/// prefix on each part that needs more than one plain decimal digit.
fn radix_fraction(n: &Num, base: u32, prefix: &str, plain_below: u32) -> String {
    let part = |x: &BigInt| {
        let size = x.magnitude();
        let sign = if x.is_negative() { "-" } else { "" };
        let prefix = match *size < plain_below.into() {
            true => "",
            false => prefix,
        };
        format!("{sign}{prefix}{}", size.to_str_radix(base))
    };
    if n.is_integer() {
        part(n.numer())
    } else {
        format!("{}/{}", part(n.numer()), part(n.denom()))
    }
}

/// `x` in decimal, as the `tilde`, `leadzero`, `fullzero` and `outround`
/// settings ask.
pub fn decimal_text(x: &Num, cfg: &Config) -> String {
    let mut shown = x.clone();
    let mut inexact = false;
    if !x.is_integer() {
        let ten = BigInt::from(10);
        let step = Num::new(1.into(), ten.pow(cfg.display.min(10_000) as u32));
        shown = number::appr(x, &step, (cfg.outround % 32) as u8);
        inexact = shown != *x;
    }
    let text = number::to_decimal_string(&shown, cfg.display);
    inexact |= text.starts_with('~');
    let mut digits = text.trim_start_matches('~').to_string();
    if x.is_negative() && shown.is_zero() {
        digits.insert(0, '-');
    }
    // As in calc, the zeros at the end of a rounded number stay.
    if (cfg.fullzero || inexact) && cfg.display > 0 {
        let have = match digits.split_once('.') {
            Some((_, fraction)) => fraction.len(),
            None => {
                digits.push('.');
                0
            }
        };
        digits.push_str(&"0".repeat(cfg.display.saturating_sub(have)));
    }
    if !cfg.leadzero {
        let sign = usize::from(digits.starts_with('-'));
        if digits[sign..].starts_with("0.") {
            digits.remove(sign);
        }
    }
    let mark = match (inexact && cfg.tilde, cfg.tilde_space) {
        (false, _) => "",
        (true, false) => "~",
        (true, true) => "~ ",
    };
    format!("{mark}{digits}")
}

/// A mantissa and a power of ten that is a multiple of `step`.
pub fn scientific(n: &Num, cfg: &Config, step: i64) -> String {
    if n.is_zero() {
        return "0".to_string();
    }
    let ten = Num::from_integer(BigInt::from(10));
    let size = n.abs();
    // Estimate the exponent from the lengths, then correct it.
    let length = |x: &BigInt| x.magnitude().to_str_radix(10).len() as i64;
    let mut exponent = length(size.numer()) - length(size.denom());
    let power = |e: i64| {
        let p = Num::from_integer(BigInt::from(10).pow(e.unsigned_abs() as u32));
        match e < 0 {
            true => Num::one() / p,
            false => p,
        }
    };
    if size < power(exponent) {
        exponent -= 1;
    }
    exponent -= exponent.rem_euclid(step);
    let mut mantissa = n / power(exponent);
    let mut text = decimal_text(&mantissa, cfg);
    // Rounding may carry the mantissa up to the next power.
    let limit = ten.pow(step as i32);
    let shown = number::parse_number(text.trim_start_matches(['~', ' ', '-']));
    if shown.is_some_and(|v| v >= limit) {
        mantissa /= &limit;
        exponent += step;
        text = decimal_text(&mantissa, cfg);
    }
    match exponent {
        0 => text,
        _ => format!("{text}e{exponent}"),
    }
}
