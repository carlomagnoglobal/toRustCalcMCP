//! Arithmetic on fractions with a quick greatest common divisor.
//!
//! `num-rational` brings every result to lowest terms with a divisor found
//! bit by bit, which takes most of the time of a script that works with
//! fractions. Lehmer's method does about 30 bits of that at a time.

use num_bigint::{BigInt, BigUint, Sign};
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::number::Num;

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
    let ((n, d), (m, e)) = ((a.numer(), a.denom()), (b.numer(), b.denom()));
    if d.is_one() && e.is_one() {
        return Num::from_integer(n + m);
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
    add(a, &-b)
}

pub fn mul(a: &Num, b: &Num) -> Num {
    let ((n, d), (m, e)) = ((a.numer(), a.denom()), (b.numer(), b.denom()));
    if d.is_one() && e.is_one() {
        return Num::from_integer(n * m);
    }
    if n.is_zero() || m.is_zero() {
        return Num::zero();
    }
    let (first, second) = (gcd(n, e), gcd(m, d));
    Num::new_raw(
        part(n, &first) * part(m, &second),
        part(d, &second) * part(e, &first),
    )
}

/// `a / b`; `b` is not zero.
pub fn div(a: &Num, b: &Num) -> Num {
    let (n, d) = (b.numer(), b.denom());
    let inverse = match n.is_negative() {
        true => Num::new_raw(-d, -n),
        false => Num::new_raw(d.clone(), n.clone()),
    };
    mul(a, &inverse)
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
                Num::new(over, next((round * 7) % 400) * &common)
            };
            let (a, b) = (fraction(), fraction());
            for (ours, theirs) in [
                (add(&a, &b), &a + &b),
                (sub(&a, &b), &a - &b),
                (mul(&a, &b), &a * &b),
                (div(&a, &b), &a / &b),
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
