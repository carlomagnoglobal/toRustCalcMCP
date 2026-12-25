//! Sine, cosine and exponential in fixed point: a number is an integer
//! counting units of 2^-m.
//!
//! The argument is halved until it is small, its Taylor series summed, and the
//! result doubled back. How often it is halved and how many bits are carried
//! follow calc's choice, because with so few to spare that decides the last
//! digit of some results.

use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, Zero};

use crate::number::Num;

/// The largest `n` with 2^n <= |x|; `x` is not zero.
pub fn log2_floor(x: &Num) -> i64 {
    let n = x.numer().bits() as i64 - x.denom().bits() as i64;
    // The bit counts leave it between n - 1 and n.
    if x.abs() >= power_of_two(n) {
        n
    } else {
        n - 1
    }
}

fn power_of_two(n: i64) -> Num {
    let power = BigInt::one() << n.unsigned_abs();
    if n >= 0 {
        Num::from_integer(power)
    } else {
        Num::new(BigInt::one(), power)
    }
}

/// The nearest integer, the even one of two.
fn nearest(x: &Num) -> BigInt {
    let twice = x * Num::from_integer(2.into());
    let (floor, rest) = (x.floor().to_integer(), twice.floor().to_integer());
    if rest.is_even() {
        return floor; // below a half
    }
    if twice.is_integer() && floor.is_even() {
        return floor;
    }
    floor + 1
}

/// The multiple of `epsilon` nearest to `x`, the even one of two.
pub fn to_multiple(x: &Num, epsilon: &Num) -> Num {
    Num::from_integer(nearest(&(x / epsilon))) * epsilon
}

/// Divide by 2^by, towards zero.
fn shrink(x: BigInt, by: i64) -> BigInt {
    let (sign, size) = x.into_parts();
    BigInt::from_biguint(sign, size >> by)
}

/// How the argument is prepared.
struct Plan {
    /// Halvings before the series.
    halvings: i64,
    /// Bits after the point.
    carried: i64,
    /// The halved argument.
    x: BigInt,
}

/// For a result good to `bits` bits after the point. `None` when the argument
/// is too small to matter.
fn plan(x: &Num, bits: i64) -> Option<Plan> {
    let size = log2_floor(x);
    let needed = bits + size + 1;
    if needed < 0 {
        return None;
    }
    // Balances the halvings against the terms of the series.
    let small = (root(needed) + 1).max(-size);
    let halvings = size + small;
    let carried = bits + halvings + i64::from(small.ilog2()) + 1;
    let x = nearest(&(x * power_of_two(carried - halvings)));
    (!x.is_zero()).then_some(Plan {
        halvings,
        carried,
        x,
    })
}

/// The square root of `n`, rounded down; up where `n + 1` is a square, as the
/// iteration calc uses ends there.
fn root(n: i64) -> i64 {
    let root = num_integer::Roots::sqrt(&n);
    let up = n > 0 && (root + 1) * (root + 1) == n + 1;
    root + i64::from(up)
}

/// The sine and cosine of `x`, to about `bits` bits after the point.
pub fn sin_cos(x: &Num, bits: i64) -> (Num, Num) {
    let plan = if x.is_zero() { None } else { plan(x, bits) };
    let Some(Plan {
        halvings,
        carried,
        x,
    }) = plan
    else {
        return (Num::zero(), Num::one());
    };
    // Terms x^n / n!, added to the sine and the cosine in turn.
    let mut sums = [x.clone(), BigInt::one() << carried];
    let mut term = x.clone();
    for n in 2u32.. {
        term = shrink(term * &x, carried) / n;
        if term.is_zero() {
            break;
        }
        if n % 4 < 2 {
            sums[usize::from(n % 2 == 0)] += &term;
        } else {
            sums[usize::from(n % 2 == 0)] -= &term;
        }
    }
    let [mut sin, mut cos] = sums;
    for _ in 0..halvings {
        let doubled = shrink(&cos * &cos - &sin * &sin, carried);
        sin = shrink(sin * cos, carried - 1);
        cos = doubled;
    }
    let unit = power_of_two(-carried);
    (
        Num::from_integer(sin) * &unit,
        Num::from_integer(cos) * unit,
    )
}

/// e^x for `x` >= 0, to about `bits` significant bits.
pub fn exp(x: &Num, bits: i64) -> Num {
    let plan = if x.is_zero() { None } else { plan(x, bits) };
    let Some(Plan {
        halvings,
        carried,
        x,
    }) = plan
    else {
        return Num::one();
    };
    let mut sum = BigInt::one() << carried;
    let mut term = x.clone();
    let mut n = 1u32;
    while term.sign() != Sign::NoSign {
        sum += &term;
        n += 1;
        term = ((term * &x) >> carried) / n;
    }
    // Squared back, keeping the number of bits by counting off powers of two.
    let mut scale = 0i64;
    for _ in 0..halvings {
        sum = &sum * &sum;
        scale *= 2;
        let long = sum.bits() as i64 > 2 * carried + 1;
        sum >>= carried + i64::from(long);
        scale += i64::from(long);
    }
    Num::from_integer(sum) * power_of_two(scale - carried)
}
