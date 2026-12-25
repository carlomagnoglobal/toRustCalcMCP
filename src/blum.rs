//! calc's `random()`: the Blum-Blum-Shub generator that `help random` and
//! `help srandom` describe. Each step squares the residue modulo a product of
//! two primes and gives its lowest bits.
//!
//! The moduli in `blum.txt` are calc's own, so that the numbers are too.

use num_bigint::{BigInt, BigUint};
use num_traits::{Num, One, Zero};

/// How many moduli `srandom(seed, k)` can name.
pub const PREDEFINED: usize = 20;

/// A generator, and calc's `RANDOM state`.
#[derive(Clone, Debug)]
pub struct Blum {
    modulus: BigUint,
    residue: BigUint,
    /// Bits of the last step not yet handed out, and how many they are.
    buffer: u32,
    left: u32,
}

impl PartialEq for Blum {
    /// calc takes two states as equal when only one of residue and modulus is.
    fn eq(&self, other: &Self) -> bool {
        self.width() == other.width()
            && (self.left, self.unread()) == (other.left, other.unread())
            && (self.residue == other.residue || self.modulus == other.modulus)
    }
}

/// The modulus and starting residue on one line of `blum.txt`; 0 is the
/// default generator.
fn predefined(at: usize) -> (BigUint, BigUint) {
    let mut lines = include_str!("blum.txt")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let mut numbers = lines
        .nth(at)
        .unwrap_or_default()
        .split(' ')
        .map(|hex| BigUint::from_str_radix(hex, 16).unwrap_or_else(|_| BigUint::one()));
    let mut next = || numbers.next().unwrap_or_else(BigUint::one);
    (next(), next())
}

impl Default for Blum {
    fn default() -> Self {
        Blum::numbered(0)
    }
}

impl Blum {
    /// One of the predefined generators; 0 is the one calc starts with.
    pub fn numbered(at: usize) -> Self {
        let (modulus, residue) = predefined(at);
        Blum {
            modulus,
            residue,
            buffer: 0,
            left: 0,
        }
    }

    /// A generator with this modulus, starting from the default residue.
    pub fn with_modulus(modulus: BigUint) -> Self {
        let seed = predefined(0).1;
        let mut generator = Blum {
            modulus,
            residue: BigUint::zero(),
            buffer: 0,
            left: 0,
        };
        generator.reseed(&seed);
        generator
    }

    /// Square the seed until it wraps around the modulus, and start there.
    pub fn reseed(&mut self, seed: &BigUint) {
        let mut last = seed.clone();
        loop {
            let next = &last * &last % &self.modulus;
            let wrapped = next <= last;
            last = next;
            if wrapped {
                break;
            }
        }
        self.residue = last;
        self.buffer = 0;
        self.left = 0;
    }

    /// Bits per step: the base-2 logarithm of the modulus's own logarithm.
    fn width(&self) -> u32 {
        let log = self.modulus.bits().saturating_sub(1).max(2);
        log.ilog2().min(31)
    }

    /// The bits of the buffer still to be handed out.
    fn unread(&self) -> u32 {
        self.buffer & ((1 << self.left) - 1)
    }

    /// The parts of the state in the order `sha1` takes them: bits in the
    /// buffer, the buffer, the residue and the modulus.
    pub fn parts(&self) -> (u32, u32, &BigUint, &BigUint) {
        (self.left, self.unread(), &self.residue, &self.modulus)
    }

    fn step(&mut self) {
        self.residue = &self.residue * &self.residue % &self.modulus;
        self.left = self.width();
        let low = self.residue.iter_u32_digits().next().unwrap_or(0);
        self.buffer = low & ((1 << self.left) - 1);
    }

    /// The next `count` bits as a number, the first being the highest.
    pub fn bits(&mut self, mut count: u64) -> BigInt {
        // Collected as binary digits: shifting a long number is slow.
        let mut digits = Vec::with_capacity(count as usize);
        while count > 0 {
            if self.left == 0 {
                self.step();
            }
            self.left -= 1;
            digits.push((self.buffer >> self.left & 1) as u8);
            count -= 1;
        }
        BigInt::from_radix_be(num_bigint::Sign::Plus, &digits, 2).unwrap_or_default()
    }

    /// Pass over `count` bits.
    pub fn skip(&mut self, mut count: u64) {
        while count > 0 {
            if self.left == 0 {
                self.step();
            }
            let n = count.min(u64::from(self.left));
            self.left -= n as u32;
            count -= n;
        }
    }

    /// A number from 0 up to but not including `span`, which is positive.
    pub fn below(&mut self, span: &BigInt) -> BigInt {
        let width = (span - 1u32).bits();
        loop {
            let value = self.bits(width);
            if &value < span {
                return value;
            }
        }
    }
}
