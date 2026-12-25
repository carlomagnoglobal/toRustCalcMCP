//! calc's `sha1()`: SHA-1 (FIPS 180-4) over values of any type.
//!
//! Strings and octets are hashed as bytes, so `sha1(sha1("abc"))` is the usual
//! digest. Numbers are hashed as 32-bit words, and the kinds of values are
//! told apart by changing the digest between blocks. The numbers used for that
//! (`BASE`, the marks and the type numbers) are from calc's `hash.h` and
//! `value.h`, so that the results are calc's.

use num_bigint::{BigInt, Sign};
use num_traits::Zero;

use crate::calc::settings::{self, Item};
use crate::number::Num;
use crate::value::Value;

/// `SHA1_BASE` in calc's `hash.h`, and the marks added to it.
const BASE: u32 = 0x23ca_fe00;
const NEGATIVE: u32 = BASE + 1;
const COMPLEX: u32 = BASE + 2;
const DIVISION: u32 = BASE + 4;
const ZERO: u32 = BASE + 8;
const INTEGER: u32 = BASE + 16;

/// The `V_` numbers in calc's `value.h` of the types that are marked.
mod kind {
    pub const MATRIX: u32 = 6;
    pub const LIST: u32 = 7;
    pub const ASSOCIATION: u32 = 8;
    pub const OBJECT: u32 = 9;
    pub const FILE: u32 = 10;
    pub const RAND: u32 = 11;
    pub const RANDOM: u32 = 12;
    pub const CONFIG: u32 = 13;
    pub const HASH: u32 = 14;
}

const BLOCK: usize = 64;

/// calc's `HASH state`.
#[derive(Clone, Debug)]
pub struct State {
    digest: [u32; 5],
    /// Bytes taken so far, filling included.
    count: u64,
    block: [u8; BLOCK],
    filled: usize,
    /// Whether the block holds bytes rather than words.
    bytes: bool,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        let pending = |s: &Self| s.block[..s.filled].to_vec();
        self.bytes == other.bytes
            && self.count == other.count
            && self.digest == other.digest
            && pending(self) == pending(other)
    }
}

impl Default for State {
    fn default() -> Self {
        State {
            digest: [
                0x6745_2301,
                0xefcd_ab89,
                0x98ba_dcfe,
                0x1032_5476,
                0xc3d2_e1f0,
            ],
            count: 0,
            block: [0; BLOCK],
            filled: 0,
            bytes: true,
        }
    }
}

/// The SHA-1 block function. It leaves the last 16 words of the message
/// schedule in `w`, as those are part of the state that `hash_state` hashes.
fn compress(digest: &mut [u32; 5], w: &mut [u32; 16]) {
    let [mut a, mut b, mut c, mut d, mut e] = *digest;
    for round in 0..80 {
        let at = round % 16;
        if round >= 16 {
            let mixed = w[(round + 13) % 16] ^ w[(round + 8) % 16] ^ w[(round + 2) % 16] ^ w[at];
            w[at] = mixed.rotate_left(1);
        }
        let (choice, constant) = match round {
            0..20 => ((b & c) | (!b & d), 0x5a82_7999),
            20..40 => (b ^ c ^ d, 0x6ed9_eba1),
            40..60 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
            _ => (b ^ c ^ d, 0xca62_c1d6_u32),
        };
        let next = a
            .rotate_left(5)
            .wrapping_add(choice)
            .wrapping_add(e)
            .wrapping_add(constant)
            .wrapping_add(w[at]);
        (a, b, c, d, e) = (next, a, b.rotate_left(30), c, d);
    }
    for (word, add) in digest.iter_mut().zip([a, b, c, d, e]) {
        *word = word.wrapping_add(add);
    }
}

impl State {
    /// The block as words, in the order its bytes are meant.
    fn words(&self) -> [u32; 16] {
        let mut words = [0; 16];
        for (word, four) in words.iter_mut().zip(self.block.as_chunks::<4>().0) {
            *word = match self.bytes {
                true => u32::from_be_bytes(*four),
                false => u32::from_le_bytes(*four),
            };
        }
        words
    }

    fn compress(&mut self) {
        let mut words = self.words();
        compress(&mut self.digest, &mut words);
        for (four, word) in self.block.as_chunks_mut::<4>().0.iter_mut().zip(words) {
            *four = word.to_le_bytes();
        }
        self.filled = 0;
    }

    fn update(&mut self, data: &[u8]) {
        self.count += data.len() as u64;
        for &byte in data {
            self.block[self.filled] = byte;
            self.filled += 1;
            if self.filled == BLOCK {
                self.compress();
            }
        }
    }

    /// Fill up a started block with zeros and hash it.
    fn finish_block(&mut self) {
        if self.filled > 0 {
            self.block[self.filled..].fill(0);
            self.count += (BLOCK - self.filled) as u64;
            self.compress();
        }
    }

    /// Start on data of another kind.
    fn start(&mut self, bytes: bool) {
        self.finish_block();
        self.bytes = bytes;
    }

    /// Mark a special value: each word also takes in the one before it.
    fn mark(&mut self, value: u32) {
        self.digest[0] ^= value;
        for i in 1..5 {
            let mixed = value
                .wrapping_add(self.digest[i - 1])
                .wrapping_add(i as u32);
            self.digest[i] ^= mixed;
        }
    }

    /// Mark the type of the value that follows.
    fn mark_type(&mut self, kind: u32) {
        self.finish_block();
        self.digest[0] = self.digest[0].wrapping_add(kind);
        for i in 1..5 {
            let mixed = (kind + i as u32) ^ self.digest[i - 1];
            self.digest[i] = self.digest[i].wrapping_add(mixed);
        }
    }

    fn octets(&mut self, data: &[u8]) {
        if !self.bytes {
            self.start(true);
        }
        self.update(data);
    }

    /// A machine integer, such as a count inside a state.
    fn machine(&mut self, value: u64) {
        self.start(false);
        if value == 0 {
            return self.mark(ZERO);
        }
        self.mark(BASE);
        self.update(&value.to_le_bytes());
    }

    fn integer(&mut self, value: &BigInt) {
        self.start(false);
        if value.is_zero() {
            return self.mark(ZERO);
        }
        self.mark(INTEGER);
        if value.sign() == Sign::Minus {
            self.mark(NEGATIVE);
        }
        for word in value.iter_u32_digits() {
            self.update(&word.to_le_bytes());
        }
    }

    fn number(&mut self, value: &Num) {
        self.integer(value.numer());
        if !value.is_integer() {
            self.mark(DIVISION);
            self.integer(value.denom());
        }
    }

    fn complex(&mut self, re: &Num, im: &Num) {
        self.start(false);
        if re.is_zero() && im.is_zero() {
            return self.mark(ZERO);
        }
        if !re.is_zero() {
            self.number(re);
        }
        if !im.is_zero() {
            self.mark(COMPLEX);
            self.number(im);
        }
    }

    fn each<'a>(&mut self, values: impl Iterator<Item = &'a Value>) -> Result<(), String> {
        for value in values {
            self.value(value)?;
            self.bytes = false;
        }
        Ok(())
    }

    /// Take in one value.
    pub fn value(&mut self, value: &Value) -> Result<(), String> {
        match value {
            Value::Null => self.start(true),
            Value::Number(n) => self.number(n),
            Value::Complex(re, im) => self.complex(re, im),
            Value::Str(s) => self.octets(&crate::octets::bytes(s)),
            Value::Matrix(m) => {
                self.mark_type(kind::MATRIX);
                self.bytes = true;
                self.each(m.data.iter())?;
            }
            Value::List(items) => {
                self.mark_type(kind::LIST);
                self.each(items.iter())?;
            }
            Value::Hash(entries) => {
                self.mark_type(kind::ASSOCIATION);
                self.bytes = true;
                self.each(entries.values())?;
            }
            Value::Object(object) => {
                self.mark_type(kind::OBJECT);
                self.bytes = true;
                self.octets(object.kind.name.as_bytes());
                self.finish_block();
                self.each(object.values.iter())?;
            }
            Value::Block(block) => {
                let data = block.bytes();
                if !data.is_empty() {
                    self.octets(&data);
                }
            }
            Value::Rand(state) => {
                let (bits, buffer, j, k, left, slots, shuffle) = state.parts();
                self.mark_type(kind::RAND);
                self.machine(1); // seeded
                self.machine(bits.into());
                self.update(&buffer.to_le_bytes());
                self.machine(j);
                self.machine(k);
                self.machine(left.into());
                for word in slots.iter().chain(shuffle) {
                    self.update(&word.to_le_bytes());
                }
                self.bytes = false;
            }
            Value::Random(state) => {
                let (bits, buffer, residue, modulus) = state.parts();
                self.mark_type(kind::RANDOM);
                self.machine(1); // seeded
                self.machine(bits.into());
                self.update(&buffer.to_le_bytes());
                self.integer(&residue.clone().into());
                self.integer(&modulus.clone().into());
            }
            Value::Settings(all) => {
                self.mark_type(kind::CONFIG);
                for (at, item) in settings::for_digest(all).into_iter().enumerate() {
                    match item {
                        Item::Word(word) => self.machine(word as u64),
                        Item::Number(n) => self.number(&n),
                        Item::Text(text) => {
                            self.octets(&crate::octets::bytes(&text));
                            // calc goes on from the two prompts as from words.
                            self.bytes = !settings::PROMPTS.contains(&at);
                        }
                    }
                }
            }
            Value::Sha1(other) => self.hash_state(&other.clone()),
            _ => return Err("sha1: cannot hash this type of value".to_string()),
        }
        Ok(())
    }

    /// calc takes in the address of one of its functions in place of the type
    /// number, so its result changes from run to run; this one does not.
    fn hash_state(&mut self, other: &State) {
        self.mark_type(kind::HASH);
        self.machine(2); // the number of SHA-1
        self.machine(other.bytes.into());
        self.machine(BASE.into());
        self.machine(BLOCK as u64);
        let held = other.octets_held();
        self.machine(held.len() as u64);
        self.update(&held);
        self.bytes = false;
    }

    /// The state as calc keeps it in memory: the digest, the count in two
    /// halves, the bytes filled and the block.
    pub fn octets_held(&self) -> Vec<u8> {
        let counts = [self.count as u32, (self.count >> 32) as u32];
        let filled = [self.filled as u32];
        let words = self.digest.iter().chain(&counts).chain(&filled);
        let mut held: Vec<u8> = words.flat_map(|word| word.to_le_bytes()).collect();
        held.extend(self.block);
        held
    }

    /// An open file: its size, position, device and inode.
    pub fn file(&mut self, facts: [u64; 4]) {
        self.mark_type(kind::FILE);
        for fact in facts {
            self.integer(&fact.into());
        }
    }

    /// The digest of everything taken in so far.
    pub fn finish(&self) -> Result<BigInt, String> {
        let mut last = self.clone();
        // Words that a string ended half-way: calc cannot finish these.
        if !last.bytes && last.filled % 4 != 0 {
            return Err("sha1: the last list or matrix ends in part of a word".to_string());
        }
        let bits = self.count << 3;
        last.block[last.filled..].fill(0);
        last.block[last.filled + if last.bytes { 0 } else { 3 }] = 0x80;
        let mut words = last.words();
        if last.filled >= BLOCK - 8 {
            compress(&mut last.digest, &mut words);
            words = [0; 16];
        }
        words[14] = (bits >> 32) as u32;
        words[15] = bits as u32;
        compress(&mut last.digest, &mut words);
        let bytes: Vec<u8> = last.digest.iter().flat_map(|w| w.to_be_bytes()).collect();
        Ok(BigInt::from_bytes_be(Sign::Plus, &bytes))
    }
}
