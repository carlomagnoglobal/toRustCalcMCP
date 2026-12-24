//! calc's `rand()`: a subtractive 100 generator feeding a shuffle table, as
//! `help rand` and `help srand` describe it. What they leave out (how far the
//! table is filled, and what happens to the skipped values) was matched
//! against calc's output for tables given to `srand`.
//!
//! calc's starting table comes from RAND's *A Million Random Digits*, which is
//! not part of this project. It is read from the user's own copy of the digits
//! file, named by `RCALC_RAND_DIGITS`.

use std::collections::VecDeque;

/// Names the digits file.
pub const DIGITS_VARIABLE: &str = "RCALC_RAND_DIGITS";

const TABLE: usize = 100;
const SHUFFLE: usize = 256;
/// Of every `PERIOD` values, only the first `TABLE` fill the shuffle table.
const PERIOD: usize = 1009;
/// Values used after filling before the first skip.
const FIRST_RUN: u32 = 46;
/// Then this many are used between skips of `SKIP`.
const RUN: u32 = 101;
const SKIP: u32 = 909;

/// A generator, and calc's `RAND state`.
#[derive(Clone, Debug, PartialEq)]
pub struct Generator {
    /// The last `TABLE` values of the subtractive generator.
    recent: VecDeque<u64>,
    shuffle: Vec<u64>,
    /// Values left before the next skip.
    left: u32,
    /// Bits of the last word not yet handed out, from the top.
    word: u64,
    bits: u32,
}

impl Generator {
    /// A generator starting from 100 values.
    pub fn new(table: &[u64]) -> Result<Self, String> {
        if table.len() < TABLE {
            return Err("srand: needs at least 100 values".to_string());
        }
        let mut generator = Generator {
            recent: table[..TABLE].iter().copied().collect(),
            shuffle: Vec::with_capacity(SHUFFLE),
            left: FIRST_RUN,
            word: 0,
            bits: 0,
        };
        let mut at = 0;
        while generator.shuffle.len() < SHUFFLE {
            let value = generator.step();
            if at % PERIOD < TABLE {
                generator.shuffle.push(value);
            }
            at += 1;
        }
        Ok(generator)
    }

    /// x[n] = x[n-100] - x[n-63] (mod 2^64).
    fn step(&mut self) -> u64 {
        let next = self.recent[0].wrapping_sub(self.recent[37]);
        self.recent.pop_front();
        self.recent.push_back(next);
        next
    }

    /// Knuth's Algorithm B: the top byte of a new value picks the slot.
    fn draw(&mut self) -> u64 {
        let value = self.step();
        std::mem::replace(&mut self.shuffle[(value >> 56) as usize], value)
    }

    fn next_word(&mut self) -> u64 {
        if self.left == 0 {
            for _ in 0..SKIP {
                self.draw();
            }
            self.left = RUN;
        }
        self.left -= 1;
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

/// The 20-digit groups of a digits file. Lines of RAND's file start with a
/// line number, followed by ten groups of five digits.
fn groups(text: &str) -> Vec<u128> {
    let mut digits = String::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let from = usize::from(fields.len() == 11);
        for field in &fields[from..] {
            digits.extend(field.chars().filter(char::is_ascii_digit));
        }
    }
    digits
        .as_bytes()
        .as_chunks::<20>()
        .0
        .iter()
        .filter_map(|group| std::str::from_utf8(group).ok()?.parse().ok())
        .collect()
}

fn is_prime(n: u64) -> bool {
    let times = |a: u64, b: u64| (u128::from(a) * u128::from(b) % u128::from(n)) as u64;
    if n < 41 {
        return [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37].contains(&n);
    }
    let twos = (n - 1).trailing_zeros();
    let odd = (n - 1) >> twos;
    // These bases decide every 64-bit number.
    [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37]
        .iter()
        .all(|&base| {
            let (mut x, mut power, mut e) = (1, base, odd);
            while e > 0 {
                if e & 1 == 1 {
                    x = times(x, power);
                }
                power = times(power, power);
                e >>= 1;
            }
            if x == 1 || x == n - 1 {
                return true;
            }
            (1..twos).any(|_| {
                x = times(x, x);
                x == n - 1
            })
        })
}

/// What a digits file gives: the default table, and the multiplier and adder
/// that scramble seeds.
pub struct Defaults {
    table: Vec<u64>,
    multiplier: u64,
    adder: u64,
}

impl Defaults {
    /// Read the file named by `RCALC_RAND_DIGITS`.
    pub fn load() -> Result<Self, String> {
        let path = std::env::var(DIGITS_VARIABLE)
            .map_err(|_| format!("rand: set {DIGITS_VARIABLE} to a copy of RAND's digits file"))?;
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("rand: cannot read {path}: {e}"))?;
        Self::parse(&text)
    }

    /// The first 100 groups below 2^64 are the table. Of those that follow,
    /// the first two primes that are 5 mod 8 and within 1% and 99% of 2^64
    /// are the multiplier and the adder.
    pub fn parse(text: &str) -> Result<Self, String> {
        let short = || "rand: the digits file is too short".to_string();
        let mut fitting = groups(text)
            .into_iter()
            .filter_map(|g| u64::try_from(g).ok());
        let table: Vec<u64> = fitting.by_ref().take(TABLE).collect();
        if table.len() < TABLE {
            return Err(short());
        }
        let margin = u64::MAX / 100;
        let mut chosen =
            fitting.filter(|&n| n % 8 == 5 && n > margin && n < u64::MAX - margin && is_prime(n));
        Ok(Defaults {
            table,
            multiplier: chosen.next().ok_or_else(short)?,
            adder: chosen.next().ok_or_else(short)?,
        })
    }

    /// A one-to-one scramble of a seed chunk that keeps 0 as 0.
    fn scramble(&self, chunk: u64) -> u64 {
        if chunk == 0 {
            return 0;
        }
        match self.multiplier.wrapping_mul(chunk).wrapping_add(self.adder) {
            // The one chunk that would give 0 takes what 0 would have given.
            0 => self.adder,
            out => out,
        }
    }

    /// The generator for `srand(seed)`; `chunks` are the seed's 64-bit parts,
    /// lowest first.
    pub fn seeded(&self, chunks: &[u64]) -> Result<Generator, String> {
        use num_bigint::BigUint;
        use num_traits::{ToPrimitive, Zero};

        let low = self.scramble(chunks.first().copied().unwrap_or(0));
        let mut table: Vec<u64> = self.table.iter().map(|v| v ^ low).collect();
        let mut rest = chunks
            .iter()
            .skip(1)
            .rev()
            .fold(BigUint::zero(), |n, &c| (n << 64u32) + self.scramble(c));
        for i in (1..TABLE).rev() {
            if rest.is_zero() {
                break;
            }
            let ways = BigUint::from(i + 1);
            let j = (&rest % &ways).to_usize().unwrap_or(0);
            rest /= ways;
            table.swap(i, j);
        }
        Generator::new(&table)
    }
}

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
        let mut generator = Generator::new(&table).unwrap();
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

    #[test]
    fn takes_table_and_constants_from_a_digits_file() {
        // Made-up digits: groups too large for the table are passed over.
        let mut text = String::new();
        for i in 0..100u64 {
            text += &format!("{i:020}\n99999999999999999999\n");
        }
        // 5 mod 8 and prime; the composite and the small one do not qualify.
        text += "00000000000000000013\n05000000000000000013\n";
        text += "07000000000000000013\n02000000000000000221\n";
        let defaults = Defaults::parse(&text).unwrap();
        assert_eq!(defaults.table, (0..100).collect::<Vec<_>>());
        assert_eq!(defaults.multiplier, 7000000000000000013);
        assert_eq!(defaults.adder, 2000000000000000221);
        // srand(0) uses the table as it is.
        let plain = Generator::new(&defaults.table).unwrap();
        assert_eq!(defaults.seeded(&[0]).unwrap(), plain);
        assert_ne!(defaults.seeded(&[1]).unwrap(), plain);
        assert!(Defaults::parse("123").is_err());
    }

    #[test]
    fn reads_the_digits_file_layout() {
        let line = "00007   00000 00000  00000 00042  00000 00000  00000 00043  11111 22222\n";
        assert_eq!(groups(line), [42, 43]);
    }
}
