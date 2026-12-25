//! The natural logarithm, the arctangent and powers, with as few bits to spare as calc
//! carries, as that decides the last digit of some results.
//!
//! Translated from `qln`, `qatan`, `qatan2`, `qpower` and `qroot` in `qtrans.c` of calc 2.15.1.0 in December 2026 and
//! changed to use this port's numbers.
//!
//! Copyright (C) 1999-2007,2021-2023  David I. Bell, Landon Curt Noll and Ernest Bowen
//!
//! Calc is open software; you can redistribute it and/or modify it under
//! the terms of the version 2.1 of the GNU Lesser General Public License
//! as published by the Free Software Foundation.
//!
//! Calc is distributed in the hope that it will be useful, but WITHOUT
//! ANY WARRANTY; without even the implied warranty of MERCHANTABILITY
//! or FITNESS FOR A PARTICULAR PURPOSE. See the GNU Lesser General
//! Public License for more details.
//!
//! A copy of version 2.1 of the GNU Lesser General Public License is in the
//! file `COPYING-LGPL` beside this one.

use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::fixed::{log2_floor, nearest_ratio, nearest_shifted, power_of_two, shrink, to_multiple};
use crate::number::{self, Num};

/// The integer nearest to the square root of `x`.
fn nearest_root(x: &BigInt) -> BigInt {
    let root = x.sqrt();
    // (r + 1/2)^2 = r^2 + r + 1/4
    let up = x - &root * &root > root;
    root + i64::from(up)
}

/// The logarithm of |x|, which is not 0, close enough to round to `eps`.
pub fn ln(x: &Num, eps: &Num) -> Num {
    let x = x.abs();
    if x.is_one() {
        return Num::zero();
    }
    let below = x < Num::one();
    let x = if below { x.recip() } else { x };
    let mut k = log2_floor(&x);
    // The bits worked with: one more for each root until X < 2, then 8 more
    // roots, 8 for rounding and 2 for a quarter of `eps`.
    let mut m = (-log2_floor(eps)).max(0) + 18;
    let mut h = k;
    while h > 0 {
        h /= 2;
        m += 1;
    }
    let mut y = nearest_shifted(&x, m - k);
    let one = BigInt::one() << m;
    let bound = &one + (BigInt::one() << (m - 8));
    let mut doublings = 1;
    while k > 0 || y > bound {
        doublings += 1;
        y = nearest_root(&(y << (m + (k & 1))));
        k /= 2;
    }
    let mut power = nearest_ratio((&y - &one) << m, &(y + one));
    let mut sum = power.clone();
    let square = shrink(&power * &power, m);
    for d in (3u32..).step_by(2) {
        power = shrink(power * &square, m);
        let term = &power / d;
        if term.is_zero() {
            break;
        }
        sum += term;
    }
    let sum = Num::from_integer(if below { -sum } else { sum });
    sum * power_of_two(doublings - m)
}

/// The arctangent of `x`, close enough to round to `eps`.
pub fn atan(x: &Num, eps: &Num) -> Num {
    // 4 bits for as many doublings and 8 for rounding.
    let m = (12 - log2_floor(eps)).max(8);
    let mut y = nearest_shifted(x, m);
    let one = BigInt::one() << m;
    // atan(x) = 2 atan(x / (1 + sqrt(1 + x^2)))
    for _ in 0..4 {
        let hypotenuse = nearest_root(&(&y * &y + (&one << m)));
        y = nearest_ratio(y << m, &(&one + hypotenuse));
    }
    let square = shrink(&y * &y, m);
    let mut sum = y.clone();
    let mut power = y;
    for d in (3u32..).step_by(2) {
        power = shrink(power * &square, m);
        let term = &power / d;
        if term.is_zero() {
            break;
        }
        if d % 4 == 3 {
            sum -= term;
        } else {
            sum += term;
        }
    }
    Num::from_integer(sum) * power_of_two(4 - m)
}

/// The angle of the point (`x`, `y`), a multiple of `eps`; `y` is not 0.
pub fn left_angle(y: &Num, x: &Num, eps: &Num) -> Result<Num, String> {
    // atan2(y, x) = 2 atan(sgn(y) sqrt((x/y)^2 + 1) - x/y)
    let ratio = x / y;
    let root = number::sqrt(&(&ratio * &ratio + Num::one()), &(eps * power_of_two(-4)))?;
    let root = if y.is_negative() { -root } else { root };
    let half = eps * power_of_two(-1);
    Ok(to_multiple(&atan(&(root - ratio), &half), &half) * power_of_two(1))
}

/// 36744/25469, calc's value of log2(e).
fn log2_e() -> Num {
    Num::new(36744.into(), 25469.into())
}

/// `x` as an integer, rounded down.
pub(super) fn whole(x: &Num) -> Result<i64, String> {
    let floor = x.floor().to_integer();
    floor.to_i64().ok_or("power: result too large".to_string())
}

/// `x` log2(e), rounded down.
pub(super) fn bits_of_exp(x: &Num) -> Result<i64, String> {
    whole(&(x * log2_e()))
}

/// Results with more bits than this before the point are refused.
pub(super) const MAX_BITS: i64 = 1 << 24;

/// `x^y` for `x` >= 0, close enough to round to `eps`, or exactly.
pub fn power(x: &Num, y: &Num, eps: &Num) -> Result<Num, String> {
    if y.is_zero() || x.is_one() {
        return Ok(Num::one());
    }
    if x.is_zero() {
        return match y.is_negative() {
            true => Err("zero to a negative power".to_string()),
            false => Ok(Num::zero()),
        };
    }
    let (x, y) = match *x < Num::one() {
        true => (x.recip(), -y),
        false => (x.clone(), y.clone()),
    };
    if y.is_one() {
        return Ok(x);
    }
    // At least the bits before the point.
    let size = log2_floor(&x);
    let m = if size > 0 {
        let size = size + i64::from(!y.is_negative());
        whole(&(Num::from_integer(size.into()) * &y))?
    } else if y.is_negative() {
        bits_of_exp(&((&x - Num::one()) / &x * &y))?
    } else {
        bits_of_exp(&((&x - Num::one()) * &y))?
    };
    if m > MAX_BITS {
        return Err("power: result too large".to_string());
    }
    let (m, n) = (m + 1, log2_floor(eps));
    if m < n {
        return Ok(Num::zero());
    }
    let fine = (eps / &y * power_of_two(-m - 4)).abs();
    let log = to_multiple(&ln(&x, &fine), &fine) * y;
    let size = crate::fixed::exp(&log.abs(), m - n + 3);
    Ok(if log.is_negative() {
        size.recip()
    } else {
        size
    })
}

/// The root of `x` >= 0 of the given degree, a multiple of `eps`.
pub fn root(x: &Num, degree: &BigInt, eps: &Num) -> Result<Num, String> {
    if x.is_zero() || x.is_one() || degree.is_one() {
        return Ok(x.clone());
    }
    if *degree == BigInt::from(2) {
        return number::sqrt(x, eps);
    }
    let y = Num::new(BigInt::one(), degree.clone());
    Ok(to_multiple(&power(x, &y, eps)?, eps))
}
