//! Associations, which keep their elements in the order calc shows them, and
//! the quick hash that decides it.
//!
//! calc's order is visible: `a[[i]]`, `search` and printing all follow its hash
//! table. The table's sizes, the growth rule and the numbers each type adds to
//! a hash are calc's own (`assocfunc.c`, `quickhash.c` and `value.h`).

use crate::calc::settings::{self, Item};
use crate::number::Num;
use crate::octets;
use crate::value::{Atom, Value};
use num_bigint::{BigInt, BigUint, Sign};

/// The hash of nothing: the 32-bit FNV basis.
pub const BASIS: u32 = 0x811c_9dc5;

const LEAST_CHAINS: usize = 31;
const CHAIN_LENGTH: usize = 10;
const GROWTH: usize = 50;

fn step(h: u32, word: u32) -> u32 {
    h.wrapping_mul(0x0100_0193) ^ word
}

fn magnitude(h: u32, negative: bool, n: &BigUint) -> u32 {
    let h = step(h.wrapping_add(2), negative.into());
    match n.to_u32_digits() {
        words if words.is_empty() => step(h, 0),
        words => words.into_iter().fold(h, step),
    }
}

fn integer(h: u32, n: &BigInt) -> u32 {
    magnitude(h, n.sign() == Sign::Minus, n.magnitude())
}

/// A fraction is its denominator and then its numerator.
fn number(h: u32, n: &Num) -> u32 {
    let h = match n.is_integer() {
        true => h,
        false => integer(h, n.denom()),
    };
    integer(h, n.numer())
}

/// Feed an octet of a block or string into a hash.
pub fn hash_octet(h: u32, octet: u8) -> u32 {
    step(h.wrapping_add(16), octet.into())
}

/// Feed one value into a hash. Large values are only sampled.
pub fn hash(h: u32, v: &Value) -> u32 {
    let count = |n: usize| n as u32;
    match v.bare_ref() {
        Value::Null => h,
        Value::Number(n) => number(h, n),
        Value::Complex(re, im) => number(number(h, im), re),
        // calc's characters are signed.
        Value::Str(s) => {
            let octets = octets::bytes(s).into_iter();
            octets.fold(h, |h, b| step(h, i32::from(b as i8) as u32))
        }
        Value::Block(b) => b.bytes().into_iter().fold(h, |h, b| step(h, b.into())),
        Value::Matrix(m) => {
            let h = step(h.wrapping_add(6), count(m.dims.len()));
            let h = step(h, count(m.data.len()));
            let bounds = m.dims.iter().rev();
            let h = bounds.fold(h, |h, (low, high)| step(step(h, *low as u32), *high as u32));
            let h = m.data.iter().take(16).fold(h, hash);
            let rest = m.data.iter().skip(16);
            rest.step_by(m.data.len() / 11 + 1).fold(h, hash)
        }
        Value::List(items) => {
            let h = h.wrapping_add(7);
            match items.as_slice() {
                [] => h,
                [only] => hash(h, only),
                [first, .., last] => hash(hash(h, last), first),
            }
        }
        Value::Hash(map) => step(h.wrapping_add(8), count(map.len())),
        Value::Object(o) => {
            let h = step(h, count(o.kind.index));
            o.values.iter().rev().fold(h, hash)
        }
        Value::File(fd) => step(h.wrapping_add(10), *fd as u32),
        Value::Random(state) => {
            let (bits, buffer, residue, modulus) = state.parts();
            let h = step(h.wrapping_add(12), buffer.wrapping_add(bits));
            magnitude(magnitude(h, false, residue), false, modulus)
        }
        Value::Rand(state) => {
            let (bits, buffer, j, k, left, slots, shuffle) = state.parts();
            let h = [j as u32, k as u32, bits, left]
                .into_iter()
                .fold(h.wrapping_add(11), step);
            // calc reads as many words as it has from the buffer on, but in
            // memory two come between, of `j` and `left`: so the last two of
            // the table are left out.
            let words = [buffer, j, left.into()];
            let words = words
                .iter()
                .chain(&slots)
                .chain(&shuffle[..shuffle.len() - 2]);
            words.fold(h, |h, word| step(h, *word as u32))
        }
        Value::Settings(all) => {
            let (mixed, rest) = settings::for_hash(all);
            let h = step(h.wrapping_add(13), mixed);
            rest.iter().fold(h, |h, item| match item {
                Item::Word(word) => step(h, *word as u32),
                Item::Number(n) => number(h, n),
                Item::Text(text) => octets::bytes(text)
                    .into_iter()
                    .fold(h, |h, b| step(h, i32::from(b as i8) as u32)),
            })
        }
        Value::Sha1(state) => state
            .octets_held()
            .into_iter()
            .fold(h, |h, b| step(h, b.into())),
        // calc hashes no others; these tell the keys of associations apart.
        other => {
            let text = format!("{other:?}");
            text.bytes().fold(h, |h, b| step(h, b.into()))
        }
    }
}

#[derive(Clone, Debug)]
struct Element {
    hash: u32,
    key: Vec<Atom>,
    value: Value,
}

/// An association: chains of elements, the newest of each chain last here and
/// first in calc's order.
#[derive(Clone, Debug)]
pub struct Assoc {
    chains: Vec<Vec<Element>>,
    count: usize,
}

impl Default for Assoc {
    fn default() -> Self {
        Assoc::new()
    }
}

impl PartialEq for Assoc {
    fn eq(&self, other: &Self) -> bool {
        let same = |(key, value): (&Vec<Atom>, &Value)| other.get(key) == Some(value);
        self.count == other.count && self.iter().all(same)
    }
}

fn hash_key(key: &[Atom]) -> u32 {
    key.iter().fold(BASIS, |h, atom| match atom {
        Atom::Num(n) => number(h, n),
        other => hash(h, &other.value()),
    })
}

/// The first prime above `n`, which is small.
fn prime_after(n: usize) -> usize {
    let prime = |n: usize| {
        (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
    };
    (n + 1..).find(|&n| prime(n)).unwrap_or(n)
}

impl Assoc {
    pub fn new() -> Self {
        Assoc::with_chains(LEAST_CHAINS)
    }

    fn with_chains(chains: usize) -> Self {
        Assoc {
            chains: vec![Vec::new(); chains],
            count: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn find(&self, hash: u32, key: &[Atom]) -> Option<(usize, usize)> {
        let chain = hash as usize % self.chains.len();
        let at = self.chains[chain]
            .iter()
            .position(|e| e.hash == hash && e.key == key)?;
        Some((chain, at))
    }

    fn link(&mut self, element: Element) {
        let chain = element.hash as usize % self.chains.len();
        self.chains[chain].push(element);
        self.count += 1;
    }

    /// Every element in order, put in a table of so many chains.
    fn rebuilt(self, chains: usize) -> Assoc {
        let mut new = Assoc::with_chains(chains);
        for chain in self.chains {
            for element in chain.into_iter().rev() {
                new.link(element);
            }
        }
        new
    }

    /// What copying a variable gives: calc fills a new table from the old one,
    /// which turns its chains round.
    pub fn copied(self) -> Assoc {
        let chains = LEAST_CHAINS.max(self.count / CHAIN_LENGTH);
        self.rebuilt(chains)
    }

    pub fn get(&self, key: &[Atom]) -> Option<&Value> {
        let (chain, at) = self.find(hash_key(key), key)?;
        Some(&self.chains[chain][at].value)
    }

    pub fn get_mut(&mut self, key: &[Atom]) -> Option<&mut Value> {
        let (chain, at) = self.find(hash_key(key), key)?;
        Some(&mut self.chains[chain][at].value)
    }

    /// The element at `key`, made null if there is none.
    pub fn element(&mut self, key: Vec<Atom>) -> &mut Value {
        let hash = hash_key(&key);
        let (chain, at) = match self.find(hash, &key) {
            Some(place) => place,
            None => {
                let again = key.clone();
                self.link(Element {
                    hash,
                    key,
                    value: Value::Null,
                });
                let wanted = self.count / CHAIN_LENGTH;
                if wanted >= self.chains.len() + GROWTH {
                    let old = std::mem::take(self);
                    *self = old.rebuilt(prime_after(wanted));
                }
                // Growing moves elements, the new one included.
                self.find(hash, &again).unwrap_or_default()
            }
        };
        &mut self.chains[chain][at].value
    }

    pub fn insert(&mut self, key: Vec<Atom>, value: Value) {
        *self.element(key) = value;
    }

    pub fn remove(&mut self, key: &[Atom]) -> Option<Value> {
        let (chain, at) = self.find(hash_key(key), key)?;
        self.count -= 1;
        Some(self.chains[chain].remove(at).value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Vec<Atom>, &Value)> {
        let elements = self.chains.iter().flat_map(|chain| chain.iter().rev());
        elements.map(|e| (&e.key, &e.value))
    }

    pub fn keys(&self) -> impl Iterator<Item = &Vec<Atom>> {
        self.iter().map(|(key, _)| key)
    }

    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.iter().map(|(_, value)| value)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Value> {
        let elements = self.chains.iter_mut().flat_map(|c| c.iter_mut().rev());
        elements.map(|e| &mut e.value)
    }
}
