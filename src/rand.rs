//! calc's `rand()`: a subtractive 100 generator feeding a shuffle table, as
//! `help rand` and `help srand` describe it. What they leave out (how far the
//! table is filled, and what happens to the skipped values) was matched
//! against calc's output for tables given to `srand`.
//!
//! The starting tables and the two constants that scramble seeds are calc's:
//! see `calc/randtable.rs`.

use crate::calc::randtable;
use std::collections::VecDeque;

const TABLE: usize = 100;
const SHUFFLE: usize = 256;
/// Values used between skips of `SKIP`, the one that follows a skip aside.
const RUN: u32 = 100;
const SKIP: u32 = 909;

/// A generator, and calc's `RAND state`.
#[derive(Clone, Debug, PartialEq)]
pub struct Generator {
    /// The last `TABLE` values of the subtractive generator.
    recent: VecDeque<u64>,
    shuffle: Vec<u64>,
    /// Values left before the next skip.
    left: u32,
    /// Values made so far, modulo `TABLE`.
    steps: usize,
    /// Bits of the last word not yet handed out, from the top.
    word: u64,
    bits: u32,
}

impl Generator {
    /// A generator starting from 100 values. As in calc, seeding does not
    /// reset the count to the next skip: it goes on from `left`, that of the
    /// generator before.
    pub fn new(table: &[u64], left: u32) -> Result<Self, String> {
        if table.len() < TABLE {
            return Err("srand: needs at least 100 values".to_string());
        }
        let mut generator = Generator {
            recent: table[..TABLE].iter().copied().collect(),
            shuffle: Vec::with_capacity(SHUFFLE),
            left,
            steps: 0,
            word: 0,
            bits: 0,
        };
        while generator.shuffle.len() < SHUFFLE {
            if generator.skip_due() {
                for _ in 0..SKIP {
                    generator.step();
                }
            }
            let value = generator.step();
            generator.shuffle.push(value);
        }
        Ok(generator)
    }

    /// Counts one value; whether `SKIP` values are to be passed over first.
    fn skip_due(&mut self) -> bool {
        let due = self.left == 0;
        self.left = if due { RUN } else { self.left - 1 };
        due
    }

    /// The count to the next skip, which a generator seeded after this keeps.
    pub fn left(&self) -> u32 {
        self.left
    }

    /// The parts of the state in the order `sha1` takes them: bits in the
    /// buffer, the buffer, the two walking positions, the count to the next
    /// skip, and both tables.
    pub fn parts(&self) -> (u32, u64, u64, u64, u32, Vec<u64>, &[u64]) {
        let last = (TABLE - 1 + self.steps) % TABLE;
        let mut slots: Vec<u64> = self.recent.iter().copied().collect();
        slots.rotate_right((last + 1) % TABLE);
        let other = (36 + self.steps) % TABLE;
        (
            self.bits,
            self.word,
            other as u64,
            last as u64,
            self.left,
            slots,
            &self.shuffle,
        )
    }

    /// x[n] = x[n-100] - x[n-63] (mod 2^64).
    fn step(&mut self) -> u64 {
        let next = self.recent[0].wrapping_sub(self.recent[37]);
        self.recent.pop_front();
        self.recent.push_back(next);
        self.steps = (self.steps + 1) % TABLE;
        next
    }

    /// Knuth's Algorithm B: the top byte of a new value picks the slot.
    fn draw(&mut self) -> u64 {
        let value = self.step();
        std::mem::replace(&mut self.shuffle[(value >> 56) as usize], value)
    }

    fn next_word(&mut self) -> u64 {
        if self.skip_due() {
            for _ in 0..SKIP {
                self.draw();
            }
        }
        self.draw()
    }

    /// The next `count` bits, highest first.
    pub fn take(&mut self, mut count: u64, mut each: impl FnMut(u64, u32)) {
        while count > 0 {
            if self.bits == 0 {
                self.word = self.next_word();
                self.bits = 64;
            }
            let n = count.min(u64::from(self.bits)) as u32;
            let part = self.word >> (64 - n);
            self.word = self.word.checked_shl(n).unwrap_or(0);
            self.bits -= n;
            count -= u64::from(n);
            each(part, n);
        }
    }
}

/// The state that `srand(0)` gives, which is not one made from `TABLE`.
fn start() -> Generator {
    Generator {
        recent: randtable::START.iter().copied().collect(),
        shuffle: randtable::SHUFFLE.to_vec(),
        left: RUN,
        steps: 0,
        word: 0,
        bits: 0,
    }
}

/// A one-to-one scramble of a seed chunk that keeps 0 as 0.
fn scramble(chunk: u64) -> u64 {
    if chunk == 0 {
        return 0;
    }
    let out = randtable::MULTIPLIER.wrapping_mul(chunk);
    match out.wrapping_add(randtable::ADDER) {
        // The one chunk that would give 0 takes what 0 would have given.
        0 => randtable::ADDER,
        out => out,
    }
}

/// The generator for `srand(seed)`; `chunks` are the seed's 64-bit parts,
/// lowest first, and `left` is as in `Generator::new`.
pub fn seeded(chunks: &[u64], left: u32) -> Result<Generator, String> {
    use num_bigint::BigUint;
    use num_traits::{ToPrimitive, Zero};

    if chunks.iter().all(|&c| c == 0) {
        return Ok(start());
    }
    let low = scramble(chunks.first().copied().unwrap_or(0));
    let mut table: Vec<u64> = randtable::TABLE.iter().map(|v| v ^ low).collect();
    let mut rest = chunks
        .iter()
        .skip(1)
        .rev()
        .fold(BigUint::zero(), |n, &c| (n << 64u32) + scramble(c));
    for i in (1..TABLE).rev() {
        if rest.is_zero() {
            break;
        }
        let ways = BigUint::from(i + 1);
        let j = (&rest % &ways).to_usize().unwrap_or(0);
        rest /= ways;
        table.swap(i, j);
    }
    Generator::new(&table, left)
}

/// The count to the first skip of a generator that follows no other.
pub const FIRST_RUN: u32 = RUN;

#[cfg(test)]
mod tests {
    use super::*;

    fn words(generator: &mut Generator, count: usize) -> Vec<u64> {
        let mut out = Vec::new();
        for _ in 0..count {
            generator.take(64, |w, _| out.push(w));
        }
        out
    }

    #[test]
    fn matches_calc_for_a_given_table() {
        // calc: mat m[100]; m[i] = i+1; srand(m); rand() ...
        let table: Vec<u64> = (1..=100).collect();
        let mut generator = Generator::new(&table, FIRST_RUN).unwrap();
        assert_eq!(
            words(&mut generator, 6),
            [
                18446744073709551579,
                816373279,
                842004581,
                848112561,
                854220541,
                846397835
            ]
        );
    }
}
