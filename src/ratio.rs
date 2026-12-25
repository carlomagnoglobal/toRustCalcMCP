//! Arithmetic on fractions with a quick greatest common divisor.
//!
//! `num-rational` brings every result to lowest terms with a divisor found
//! bit by bit, which takes most of the time of a script that works with
//! fractions. Lehmer's method does about 30 bits of that at a time.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, Sub, SubAssign};
use std::rc::{Rc, Weak};

use num_bigint::{BigInt, BigUint, Sign};
use num_rational::BigRational;
use num_traits::{FromPrimitive, One, Signed, ToPrimitive, Zero};

/// An exact fraction. Copies share one number, as in calc, so that an address
/// can tell a number from another of the same value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Num(Rc<BigRational>);

thread_local! {
    /// The numbers 0 and 1, which calc keeps one of each.
    static ZERO: Num = Num::from(BigRational::zero());
    static ONE: Num = Num::from(BigRational::one());
}

impl Num {
    /// `over / under` in lowest terms; `under` is not zero.
    pub fn new(over: BigInt, under: BigInt) -> Num {
        let shared = gcd(&over, &under);
        let (over, under) = (part(&over, &shared), part(&under, &shared));
        match under.is_negative() {
            true => Num::new_raw(-over, -under),
            false => Num::new_raw(over, under),
        }
    }

    /// `over / under`, known to be in lowest terms with a positive `under`.
    pub fn new_raw(over: BigInt, under: BigInt) -> Num {
        BigRational::new_raw(over, under).into()
    }

    pub fn from_integer(n: BigInt) -> Num {
        BigRational::from_integer(n).into()
    }

    pub fn from_float(x: f64) -> Option<Num> {
        BigRational::from_float(x).map(Num::from)
    }

    pub fn floor(&self) -> Num {
        self.to_whole(BigRational::floor)
    }

    pub fn ceil(&self) -> Num {
        self.to_whole(BigRational::ceil)
    }

    pub fn trunc(&self) -> Num {
        self.to_whole(BigRational::trunc)
    }

    /// The nearest whole number, halves away from zero.
    pub fn round(&self) -> Num {
        self.to_whole(BigRational::round)
    }

    pub fn fract(&self) -> Num {
        self - &self.trunc()
    }

    pub fn recip(&self) -> Num {
        self.0.recip().into()
    }

    pub fn pow(&self, exponent: i32) -> Num {
        self.0.pow(exponent).into()
    }

    pub fn is_integer(&self) -> bool {
        self.0.is_integer()
    }

    fn to_whole(&self, how: fn(&BigRational) -> BigRational) -> Num {
        match self.is_integer() {
            true => self.clone(),
            false => how(&self.0).into(),
        }
    }

    /// A reference that does not keep the number.
    pub fn downgrade(&self) -> Weak<BigRational> {
        Rc::downgrade(&self.0)
    }

    /// The number of a reference, unless it is gone.
    pub fn upgrade(reference: &Weak<BigRational>) -> Option<Num> {
        reference.upgrade().map(Num)
    }
}

impl std::ops::Deref for Num {
    type Target = BigRational;
    fn deref(&self) -> &BigRational {
        &self.0
    }
}

impl From<BigRational> for Num {
    fn from(n: BigRational) -> Num {
        Num(Rc::new(n))
    }
}

impl std::fmt::Display for Num {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// `$op` of numbers and references to them, by the function `$by`.
macro_rules! operator {
    ($op:ident, $method:ident, $by:path) => {
        impl $op<&Num> for &Num {
            type Output = Num;
            fn $method(self, other: &Num) -> Num {
                $by(self, other)
            }
        }
        impl $op<Num> for &Num {
            type Output = Num;
            fn $method(self, other: Num) -> Num {
                $by(self, &other)
            }
        }
        impl $op<&Num> for Num {
            type Output = Num;
            fn $method(self, other: &Num) -> Num {
                $by(&self, other)
            }
        }
        impl $op<Num> for Num {
            type Output = Num;
            fn $method(self, other: Num) -> Num {
                $by(&self, &other)
            }
        }
        impl $op<BigInt> for Num {
            type Output = Num;
            fn $method(self, other: BigInt) -> Num {
                $by(&self, &Num::from_integer(other))
            }
        }
        impl $op<&BigInt> for &Num {
            type Output = Num;
            fn $method(self, other: &BigInt) -> Num {
                $by(self, &Num::from_integer(other.clone()))
            }
        }
    };
}
operator!(Add, add, add);
operator!(Sub, sub, sub);
operator!(Mul, mul, mul);
operator!(Div, div, div);
operator!(Rem, rem, remainder);

/// `a op= b`.
macro_rules! assigning {
    ($op:ident, $method:ident, $by:path) => {
        impl $op<&Num> for Num {
            fn $method(&mut self, other: &Num) {
                *self = $by(self, other);
            }
        }
        impl $op<Num> for Num {
            fn $method(&mut self, other: Num) {
                *self = $by(self, &other);
            }
        }
    };
}
assigning!(AddAssign, add_assign, add);
assigning!(SubAssign, sub_assign, sub);
assigning!(MulAssign, mul_assign, mul);
assigning!(DivAssign, div_assign, div);

impl Neg for &Num {
    type Output = Num;
    fn neg(self) -> Num {
        Num::new_raw(-self.numer(), self.denom().clone())
    }
}

impl Neg for Num {
    type Output = Num;
    fn neg(self) -> Num {
        -&self
    }
}

impl std::iter::Sum for Num {
    fn sum<I: Iterator<Item = Num>>(all: I) -> Num {
        all.fold(Num::zero(), |a, b| a + b)
    }
}

impl Zero for Num {
    fn zero() -> Num {
        ZERO.with(Num::clone)
    }
    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

impl One for Num {
    fn one() -> Num {
        ONE.with(Num::clone)
    }
}

impl num_traits::Num for Num {
    type FromStrRadixErr = <BigRational as num_traits::Num>::FromStrRadixErr;
    fn from_str_radix(text: &str, radix: u32) -> Result<Num, Self::FromStrRadixErr> {
        BigRational::from_str_radix(text, radix).map(Num::from)
    }
}

impl Signed for Num {
    fn abs(&self) -> Num {
        match self.is_negative() {
            true => -self,
            false => self.clone(),
        }
    }
    fn abs_sub(&self, other: &Num) -> Num {
        match self > other {
            true => self - other,
            false => Num::zero(),
        }
    }
    fn signum(&self) -> Num {
        self.0.signum().into()
    }
    fn is_positive(&self) -> bool {
        self.0.is_positive()
    }
    fn is_negative(&self) -> bool {
        self.0.is_negative()
    }
}

impl FromPrimitive for Num {
    fn from_i64(n: i64) -> Option<Num> {
        BigRational::from_i64(n).map(Num::from)
    }
    fn from_u64(n: u64) -> Option<Num> {
        BigRational::from_u64(n).map(Num::from)
    }
    fn from_f64(n: f64) -> Option<Num> {
        Num::from_float(n)
    }
}

/// The greatest common divisor of two natural numbers.
fn gcd_natural(a: &BigUint, b: &BigUint) -> BigUint {
    let (mut a, mut b) = if a >= b {
        (a.clone(), b.clone())
    } else {
        (b.clone(), a.clone())
    };
    while b.bits() > 64 {
        // Euclid's steps on the leading bits, as far as they are sure to be
        // those of the whole numbers: then a = p a + q b and b = r a + s b.
        let shift = a.bits().saturating_sub(62);
        let lead = |n: &BigUint| (n >> shift).to_i64().unwrap_or(0);
        let (mut x, mut y) = (i128::from(lead(&a)), i128::from(lead(&b)));
        let (mut p, mut q, mut r, mut s) = (1i128, 0i128, 0i128, 1i128);
        while y + r != 0 && y + s != 0 {
            let quotient = (x + p) / (y + r);
            if quotient != (x + q) / (y + s) {
                break;
            }
            (p, r) = (r, p - quotient * r);
            (q, s) = (s, q - quotient * s);
            (x, y) = (y, x - quotient * y);
        }
        if q == 0 {
            let rest = &a % &b;
            a = std::mem::replace(&mut b, rest);
        } else {
            // One factor is positive and the other negative or zero.
            let mix = |p: i128, q: i128| match p > 0 {
                true => &a * p.unsigned_abs() - &b * q.unsigned_abs(),
                false => &b * q.unsigned_abs() - &a * p.unsigned_abs(),
            };
            (a, b) = (mix(p, q), mix(r, s));
        }
    }
    let Some(mut small) = b.to_u64().filter(|&b| b != 0) else {
        return a;
    };
    let mut rest = (a % small).to_u64().unwrap_or(0);
    while rest != 0 {
        (small, rest) = (rest, small % rest);
    }
    BigUint::from(small)
}

fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    if a.is_one() || b.is_one() {
        return BigInt::one();
    }
    BigInt::from_biguint(Sign::Plus, gcd_natural(a.magnitude(), b.magnitude()))
}

/// `a / b` where `b` is known to divide `a`.
fn part(a: &BigInt, b: &BigInt) -> BigInt {
    if b.is_one() {
        a.clone()
    } else {
        a / b
    }
}

pub fn add(a: &Num, b: &Num) -> Num {
    // As in calc, what changes nothing gives the same number.
    if a.is_zero() || b.is_zero() {
        return if b.is_zero() { a.clone() } else { b.clone() };
    }
    let ((n, d), (m, e)) = ((a.numer(), a.denom()), (b.numer(), b.denom()));
    if d.is_one() && e.is_one() {
        let sum = n + m;
        return if sum.is_zero() {
            Num::zero()
        } else {
            Num::from_integer(sum)
        };
    }
    // Only a factor common to the denominators can be common to the result.
    let common = if d == e { d.clone() } else { gcd(d, e) };
    let (d_rest, e_rest) = (part(d, &common), part(e, &common));
    let sum = n * &e_rest + m * &d_rest;
    if sum.is_zero() {
        return Num::zero();
    }
    let shared = gcd(&sum, &common);
    Num::new_raw(part(&sum, &shared), d_rest * part(e, &shared))
}

pub fn sub(a: &Num, b: &Num) -> Num {
    match b.is_zero() {
        true => a.clone(),
        false => add(a, &-b),
    }
}

pub fn mul(a: &Num, b: &Num) -> Num {
    let ((n, d), (m, e)) = ((a.numer(), a.denom()), (b.numer(), b.denom()));
    if n.is_zero() || m.is_zero() {
        return Num::zero();
    }
    if a.is_one() || b.is_one() {
        return if b.is_one() { a.clone() } else { b.clone() };
    }
    if d.is_one() && e.is_one() {
        return Num::from_integer(n * m);
    }
    let (first, second) = (gcd(n, e), gcd(m, d));
    Num::new_raw(
        part(n, &first) * part(m, &second),
        part(d, &second) * part(e, &first),
    )
}

/// `a / b`; `b` is not zero.
pub fn div(a: &Num, b: &Num) -> Num {
    if a == b {
        return Num::one();
    }
    let (n, d) = (b.numer(), b.denom());
    let inverse = match n.is_negative() {
        true => Num::new_raw(-d, -n),
        false => Num::new_raw(d.clone(), n.clone()),
    };
    mul(a, &inverse)
}

/// What is left of `a` after taking away `b` as often as it fits, with the sign
/// of `a`.
fn remainder(a: &Num, b: &Num) -> Num {
    a - &(&div(a, b).trunc() * b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrees_with_num_rational() {
        // A simple generator of numbers of all sizes, some with common factors.
        let mut seed = 1u64;
        let mut next = |bits: u64| {
            let mut n = BigInt::one();
            while n.bits() < bits {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                n = (n << 32) + (seed >> 32);
            }
            n
        };
        for round in 0..2000u64 {
            let common = next(round % 90);
            let mut fraction = || {
                let sign = if round % 3 == 0 { -1 } else { 1 };
                let over = next(round % 300) * &common * sign;
                BigRational::new(over, next((round * 7) % 400) * &common)
            };
            let (a, b) = (fraction(), fraction());
            let (x, y) = (Num::from(a.clone()), Num::from(b.clone()));
            for (ours, theirs) in [
                (add(&x, &y), &a + &b),
                (sub(&x, &y), &a - &b),
                (mul(&x, &y), &a * &b),
                (div(&x, &y), &a / &b),
            ] {
                assert_eq!(ours.numer(), theirs.numer());
                assert_eq!(ours.denom(), theirs.denom());
            }
        }
        assert_eq!(add(&-next_half(), &next_half()), Num::zero());
    }

    fn next_half() -> Num {
        Num::new(1.into(), 2.into())
    }
}
