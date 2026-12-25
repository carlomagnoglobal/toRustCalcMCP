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
    let (over, under) = (x.numer().magnitude(), x.denom().magnitude());
    let reached = match n >= 0 {
        true => *over >= under << n,
        false => over << -n >= *under,
    };
    n - i64::from(!reached)
}

fn power_of_two(n: i64) -> Num {
    let power = BigInt::one() << n.unsigned_abs();
    if n >= 0 {
        Num::from_integer(power)
    } else {
        Num::new(BigInt::one(), power)
    }
}

/// The integer nearest to `over / under`, the even one of two; `under` is
/// positive. In whole numbers, as a `Num` would be reduced to lowest terms.
fn nearest_ratio(over: BigInt, under: &BigInt) -> BigInt {
    let (floor, rest) = over.div_mod_floor(under);
    let twice: BigInt = rest << 1;
    let up = match twice.cmp(under) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => floor.is_odd(),
        std::cmp::Ordering::Greater => true,
    };
    floor + i64::from(up)
}

/// The integer nearest to `x * 2^by`, the even one of two.
fn nearest_shifted(x: &Num, by: i64) -> BigInt {
    match by >= 0 {
        true => nearest_ratio(x.numer() << by, x.denom()),
        false => nearest_ratio(x.numer().clone(), &(x.denom() << -by)),
    }
}

/// The multiple of `epsilon` nearest to `x`, the even one of two.
pub fn to_multiple(x: &Num, epsilon: &Num) -> Num {
    let (over, under) = (x.numer() * epsilon.denom(), x.denom() * epsilon.numer());
    let nearest = match under.is_negative() {
        true => nearest_ratio(-over, &-under),
        false => nearest_ratio(over, &under),
    };
    crate::ratio::mul(&Num::from_integer(nearest), epsilon)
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
    let x = nearest_shifted(x, carried - halvings);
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

/// The sum of x + x^3/3 + x^5/5 .., or with alternating signs, for a small
/// `x` in units of 2^-m: the inverse hyperbolic tangent, or the arctangent.
fn odd_powers(x: BigInt, m: i64, alternate: bool) -> BigInt {
    let square = shrink(&x * &x, m);
    let mut sum = x.clone();
    let mut power = x;
    for n in 1u32.. {
        power = shrink(power * &square, m);
        let term = &power / (2 * n + 1);
        if term.is_zero() {
            break;
        }
        if alternate && n % 2 == 1 {
            sum -= term;
        } else {
            sum += term;
        }
    }
    sum
}

/// The same for the argument 1/n.
fn odd_powers_of_inverse(n: u32, m: i64, alternate: bool) -> BigInt {
    let mut power = (BigInt::one() << m) / n;
    let mut sum = power.clone();
    for k in 1u32.. {
        power /= n * n;
        let term = &power / (2 * k + 1);
        if term.is_zero() {
            break;
        }
        if alternate && k % 2 == 1 {
            sum -= term;
        } else {
            sum += term;
        }
    }
    sum
}

/// Bits to spare for the rounding of up to `bits` steps.
fn spare(bits: i64) -> i64 {
    2 * i64::from(bits.max(1).ilog2()) + 16
}

/// pi to `bits` bits after the point, by Machin's formula.
pub fn pi(bits: i64) -> Num {
    let m = bits.max(1) + spare(bits);
    let quarter = odd_powers_of_inverse(5, m, true) * 4 - odd_powers_of_inverse(239, m, true);
    Num::from_integer(quarter * 4) * power_of_two(-m)
}

/// The logarithm of `x` > 0 to `bits` bits after the point.
pub fn ln(x: &Num, bits: i64) -> Num {
    let size = log2_floor(x);
    let bits = bits.max(1) + i64::from(size.unsigned_abs().max(1).ilog2());
    // Square roots bring the argument closer to 1, each doubling the error.
    let roots = root(bits) / 2 + 1;
    let m = bits + roots + spare(bits);
    let one = BigInt::one() << m;
    let mut y = (x * power_of_two(m - size)).floor().to_integer();
    for _ in 0..roots {
        y = (y << m).sqrt();
    }
    let ratio = ((&y - &one) << m) / (y + one);
    let ln_y = odd_powers(ratio, m, false) << (roots + 1);
    // ln(2) = 2 atanh(1/3)
    let ln_2 = odd_powers_of_inverse(3, m, false) * 2;
    Num::from_integer(ln_y + ln_2 * size) * power_of_two(-m)
}

/// The arctangent of `x` to `bits` bits after the point.
pub fn atan(x: &Num, bits: i64) -> Num {
    let bits = bits.max(1);
    // atan(x) = 2 atan(x / (1 + sqrt(1 + x^2)))
    let halvings = root(bits) / 2 + 2;
    let m = bits + halvings + spare(bits);
    let one = BigInt::one() << m;
    let mut y = (x * power_of_two(m)).trunc().to_integer();
    for _ in 0..halvings {
        let hypotenuse = (&y * &y + (&one << m)).sqrt();
        y = (y << m) / (&one + hypotenuse);
    }
    Num::from_integer(odd_powers(y, m, true) << halvings) * power_of_two(-m)
}
