//! calc's blocks of octets, and `copy` between blocks and other structures.

use std::cell::RefCell;
use std::rc::Rc;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::number::Num;
use crate::value::Value;

/// calc's default allocation step.
pub const DEFAULT_CHUNK: usize = 256;

/// Largest block, so that a script cannot exhaust memory.
pub const MAX_BLOCK: usize = 1 << 24;

#[derive(Clone, Debug)]
struct Data {
    bytes: Vec<u8>,
    chunk: usize,
    /// Octets allocated; zero once a named block has been freed.
    alloc: usize,
}

/// A block of octets. An unnamed block is copied when assigned; a named one
/// is shared by every variable that holds it.
#[derive(Debug)]
pub struct Block {
    pub named: Option<(usize, Rc<str>)>,
    data: Rc<RefCell<Data>>,
}

impl Clone for Block {
    fn clone(&self) -> Self {
        let data = match self.named {
            Some(_) => Rc::clone(&self.data),
            None => Rc::new(RefCell::new(self.data.borrow().clone())),
        };
        Block {
            named: self.named.clone(),
            data,
        }
    }
}

impl PartialEq for Block {
    fn eq(&self, other: &Self) -> bool {
        match (&self.named, &other.named) {
            (Some(_), Some(_)) => Rc::ptr_eq(&self.data, &other.data),
            (None, None) => self.data.borrow().bytes == other.data.borrow().bytes,
            _ => false,
        }
    }
}

/// calc allocates the next whole chunk above the length.
fn allocation(len: usize, chunk: usize) -> usize {
    (len / chunk + 1) * chunk
}

impl Block {
    /// A block of `len` zero octets.
    pub fn new(len: usize, chunk: usize, named: Option<(usize, Rc<str>)>) -> Result<Self, String> {
        let block = Block {
            named,
            data: Rc::new(RefCell::new(Data {
                bytes: Vec::new(),
                chunk: DEFAULT_CHUNK,
                alloc: 0,
            })),
        };
        block.resize(len, chunk)?;
        Ok(block)
    }

    pub fn len(&self) -> usize {
        self.data.borrow().bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Octets allocated, calc's `sizeof`.
    pub fn capacity(&self) -> usize {
        self.data.borrow().alloc
    }

    pub fn chunk(&self) -> usize {
        self.data.borrow().chunk
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.data.borrow().bytes.clone()
    }

    /// Change the length and chunk size; new octets are zero.
    pub fn resize(&self, len: usize, chunk: usize) -> Result<(), String> {
        if chunk == 0 || chunk > MAX_BLOCK || len > MAX_BLOCK {
            return Err("blk: size out of range".to_string());
        }
        let mut data = self.data.borrow_mut();
        data.bytes.resize(len, 0);
        data.chunk = chunk;
        data.alloc = allocation(len, chunk);
        Ok(())
    }

    /// Release the octets, keeping the chunk size.
    pub fn free(&self) {
        let mut data = self.data.borrow_mut();
        data.bytes = Vec::new();
        data.alloc = 0;
    }

    /// The octet at `at`; zero between the length and the allocation.
    pub fn get(&self, at: usize) -> Result<u8, String> {
        let data = self.data.borrow();
        if at >= data.alloc {
            return Err("index out of bounds for block".to_string());
        }
        Ok(data.bytes.get(at).copied().unwrap_or(0))
    }

    /// Store octets from `at` on, lengthening the block to hold them.
    pub fn write(&self, at: usize, octets: &[u8]) -> Result<(), String> {
        let mut data = self.data.borrow_mut();
        let end = at.saturating_add(octets.len());
        if end > data.alloc {
            return Err("E_COPY_07".to_string());
        }
        if end > data.bytes.len() {
            data.bytes.resize(end, 0);
        }
        data.bytes[at..end].copy_from_slice(octets);
        Ok(())
    }

    /// The text up to the first zero octet, from `at`.
    pub fn text_from(&self, at: usize) -> String {
        let data = self.data.borrow();
        let rest = data.bytes.get(at..).unwrap_or_default();
        let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
        String::from_utf8_lossy(&rest[..end]).into_owned()
    }

    /// calc's printed form.
    pub fn show(&self) -> String {
        let data = self.data.borrow();
        let head = format!(
            "chunksize = {}, maxsize = {}, datalen = {}",
            data.chunk,
            data.alloc,
            data.bytes.len()
        );
        let mut hex: String = match data.alloc {
            0 => "NULL".to_string(),
            _ => data
                .bytes
                .iter()
                .take(30)
                .map(|b| format!("{b:02x}"))
                .collect(),
        };
        if data.bytes.len() > 30 {
            hex.push_str("...");
        }
        match &self.named {
            Some((id, name)) => format!("block {id}: {name}\n\t{head}\n\t{hex}"),
            None => format!("{head}\n\t{hex}"),
        }
    }
}

/// The low octet of a number, or of a string's first character: what `B[i] = x`
/// stores.
pub fn octet(value: &Value) -> Result<u8, String> {
    let low = |n: &Num| {
        let n = n.to_integer() % BigInt::from(256);
        let n = if n.is_negative() { n + 256 } else { n };
        n.to_u8().unwrap_or(0)
    };
    match value {
        Value::Number(n) => Ok(low(n)),
        Value::Complex(re, _) => Ok(low(re)),
        Value::Str(s) => Ok(s.bytes().next().unwrap_or(0)),
        _ => Err("cannot store that in a block".to_string()),
    }
}

/// The octets `src` gives to a block or a file.
pub fn octets(src: &Value, terminated: bool) -> Result<Vec<u8>, String> {
    let numerator = |v: &Value| match v {
        Value::Number(n) => octet(&Value::Number(Num::from_integer(n.numer().clone()))),
        other => octet(other),
    };
    match src {
        Value::Block(b) => Ok(b.bytes()),
        Value::Str(s) => {
            let mut out = s.clone().into_bytes();
            if terminated {
                out.push(0);
            }
            Ok(out)
        }
        Value::Matrix(m) => m.data.iter().map(numerator).collect(),
        Value::Number(n) if n.numer().is_zero() => Ok(vec![0]),
        Value::Number(n) => Ok(n.numer().magnitude().to_bytes_le()),
        _ => Err("E_COPY_12".to_string()),
    }
}

/// calc's `copy(src, dst[, ssi[, num[, dsi]]])`: `num` items of `src` from
/// `ssi` on replace those of `dst` from `dsi`. A failure names calc's error.
/// `rest` holds `ssi`, `num` and `dsi`.
pub fn copy_into(src: &Value, dst: &mut Value, rest: &[Value]) -> Result<(), String> {
    let position = |at: usize, error: &str| -> Result<Option<usize>, String> {
        match rest.get(at) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(n)) if n.is_integer() && !n.is_negative() => n
                .numer()
                .to_usize()
                .map(Some)
                .ok_or_else(|| error.to_string()),
            _ => Err(error.to_string()),
        }
    };
    let start = position(0, "E_COPY_04")?.unwrap_or(0);
    let count = position(1, "E_COPY_01")?;
    let given = position(2, "E_COPY_06")?;
    // How many items to take, out of `from`.
    let take = |from: usize| -> Result<usize, String> {
        let left = from.checked_sub(start).ok_or("E_COPY_02")?;
        let count = count.unwrap_or(left);
        match count > left {
            true => Err("E_COPY_05".to_string()),
            false => Ok(count),
        }
    };
    if let Value::Block(block) = dst {
        let mut from = octets(src, true)?;
        // calc counts a number in its 32-bit digits, and copies whole ones.
        let unit = if matches!(src, Value::Number(_)) {
            4
        } else {
            1
        };
        from.resize(from.len().next_multiple_of(unit), 0);
        let count = take(from.len() / unit)?;
        let at = given.unwrap_or(block.len());
        return block.write(at, &from[start * unit..(start + count) * unit]);
    }
    let at = given.unwrap_or(0);
    if let (Value::Str(from), Value::Str(to)) = (src, &*dst) {
        // A string keeps its length: what does not fit is dropped.
        let from: Vec<char> = from.chars().collect();
        let mut out: Vec<char> = to.chars().collect();
        let count = take(from.len())?;
        for (slot, c) in out.iter_mut().skip(at).zip(&from[start..start + count]) {
            *slot = *c;
        }
        *dst = Value::Str(out.into_iter().collect());
        return Ok(());
    }
    let numbers: Vec<Value>;
    let from: &[Value] = match (src, &*dst) {
        (Value::List(items), _) => items,
        (Value::Matrix(m), _) => &m.data,
        (Value::Block(b), Value::Matrix(_)) => {
            let number = |x: u8| Value::Number(Num::from_integer(BigInt::from(x)));
            numbers = b.bytes().into_iter().map(number).collect();
            &numbers
        }
        _ => return Err("E_COPY_12".to_string()),
    };
    let to = match dst {
        Value::List(items) => items,
        Value::Matrix(m) => &mut Rc::make_mut(m).data,
        _ => return Err("E_COPY_12".to_string()),
    };
    let count = take(from.len())?;
    if at > to.len() || count > to.len() - at {
        return Err("E_COPY_07".to_string());
    }
    to[at..at + count].clone_from_slice(&from[start..start + count]);
    Ok(())
}
