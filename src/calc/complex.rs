//! Functions of complex numbers, step by step as calc works them out, so that
//! every digit is calc's.
//!
//! Translated from `comfunc.c` of calc 2.15.1.0 in December 2026 and changed to
//! use this port's numbers.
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
use num_traits::{One, Signed, Zero};

use super::trans::{self, bits_of_exp};
use crate::fixed::log2_floor;
use crate::number::{self, Num};

/// A complex number as (real, imaginary).
pub type C = (Num, Num);

type Answer = Result<C, String>;

/// Where a function has no value.
const UNDEFINED: &str = "division by zero";

fn int(n: i64) -> Num {
    Num::from_integer(BigInt::from(n))
}

fn zero() -> C {
    (Num::zero(), Num::zero())
}

fn one() -> C {
    (Num::one(), Num::zero())
}

fn i() -> C {
    (Num::zero(), Num::one())
}

fn is_zero(z: &C) -> bool {
    z.0.is_zero() && z.1.is_zero()
}

/// 2^n.
fn bit_value(n: i64) -> Num {
    let power = BigInt::one() << n.unsigned_abs();
    match n < 0 {
        true => Num::new_raw(BigInt::one(), power),
        false => Num::from_integer(power),
    }
}

/// `x` times 2^n.
fn scaled(x: &Num, n: i64) -> Num {
    x * bit_value(n)
}

fn scale(z: &C, n: i64) -> C {
    (scaled(&z.0, n), scaled(&z.1, n))
}

fn neg(z: &C) -> C {
    (-&z.0, -&z.1)
}

fn add(a: &C, b: &C) -> C {
    (&a.0 + &b.0, &a.1 + &b.1)
}

fn sub(a: &C, b: &C) -> C {
    (&a.0 - &b.0, &a.1 - &b.1)
}

fn mul(a: &C, b: &C) -> C {
    (&a.0 * &b.0 - &a.1 * &b.1, &a.0 * &b.1 + &a.1 * &b.0)
}

fn div(a: &C, b: &C) -> Answer {
    if is_zero(b) {
        return Err(UNDEFINED.to_string());
    }
    let size = &b.0 * &b.0 + &b.1 * &b.1;
    let (re, im) = mul(a, &(b.0.clone(), -&b.1));
    Ok((re / &size, im / &size))
}

fn times_i(z: &C) -> C {
    (-&z.1, z.0.clone())
}

fn over_i(z: &C) -> C {
    (z.1.clone(), -&z.0)
}

/// The precision asked for, and `config("triground")`.
struct Goal<'a> {
    eps: &'a Num,
    mode: u8,
}

impl Goal<'_> {
    fn with<'b>(&self, eps: &'b Num) -> Goal<'b> {
        let mode = self.mode;
        Goal { eps, mode }
    }

    fn round(&self, x: &Num) -> Num {
        number::appr(x, self.eps, self.mode)
    }

    /// Sine and cosine to `bits` bits after the point, not rounded further.
    fn sin_cos(&self, x: &Num, bits: i64) -> (Num, Num) {
        crate::fixed::sin_cos(x, bits)
    }

    fn exp(&self, z: &C) -> Answer {
        if z.1.is_zero() {
            return Ok((number::exp(&z.0, self.eps)?, Num::zero()));
        }
        let n = log2_floor(self.eps);
        let size = number::exp(&z.0, &bit_value(n - 2))?;
        if size.is_zero() {
            return Ok(zero());
        }
        let k = log2_floor(&size) + 1;
        if k < n {
            return Ok(zero());
        }
        let (sin, cos) = self.sin_cos(&z.1, k - n + 2);
        Ok((self.round(&(&size * cos)), self.round(&(&size * sin))))
    }

    fn ln(&self, z: &C) -> Answer {
        if is_zero(z) {
            return Err("ln of zero".to_string());
        }
        if z.1.is_zero() && !z.0.is_negative() {
            return Ok((number::ln(&z.0, self.eps)?, Num::zero()));
        }
        let size = &z.0 * &z.0 + &z.1 * &z.1;
        let log = number::ln(&size, &scaled(self.eps, 1))?;
        Ok((scaled(&log, -1), number::atan2(&z.1, &z.0, self.eps)?))
    }

    /// The principal root, its parts rounded once: worked out with bits to
    /// spare, unless they end sooner.
    fn sqrt(&self, z: &C) -> Answer {
        let fine = self.eps * bit_value(-64);
        let root = |x: &Num, eps: &Num| number::sqrt(x, eps);
        if z.1.is_zero() {
            let part = self.round(&root(&z.0.abs(), &fine)?);
            return Ok(match z.0.is_negative() {
                true => (Num::zero(), part),
                false => (part, Num::zero()),
            });
        }
        // The difference below loses the digits both terms share.
        let finer = &fine * &fine * z.1.abs().min(Num::one());
        let size = root(&(&z.0 * &z.0 + &z.1 * &z.1), &finer)?;
        let re = root(&scaled(&(&size + &z.0), -1), &fine)?;
        let im = root(&scaled(&(&size - &z.0), -1), &fine)?;
        let im = if z.1.is_negative() { -im } else { im };
        Ok((self.round(&re), self.round(&im)))
    }

    /// e^(-iz), or e^(iz) below the real axis, and its inverse; whether it is
    /// below. `None` if it is zero.
    fn turned(&self, z: &C) -> Result<(Option<(C, C)>, bool), String> {
        let below = z.1.is_negative();
        let w = match below {
            true => (-&z.1, z.0.clone()),
            false => (z.1.clone(), -&z.0),
        };
        let eps = bit_value(log2_floor(self.eps) - 2);
        let up = self.with(&eps).exp(&w)?;
        if is_zero(&up) {
            return Ok((None, below));
        }
        let down = div(&one(), &up)?;
        Ok((Some((up, down)), below))
    }

    fn cos(&self, z: &C) -> Answer {
        let (Some((up, down)), _) = self.turned(z)? else {
            return Ok(zero());
        };
        let (re, im) = scale(&add(&up, &down), -1);
        Ok((self.round(&re), self.round(&im)))
    }

    fn sin(&self, z: &C) -> Answer {
        if is_zero(z) {
            return Ok(zero());
        }
        let (Some((up, down)), below) = self.turned(z)? else {
            return Ok(zero());
        };
        let (re, im) = scale(&sub(&up, &down), -1);
        let (re, im) = if below { (im, -re) } else { (-im, re) };
        Ok((self.round(&re), self.round(&im)))
    }

    fn cosh(&self, z: &C) -> Answer {
        Ok(scale(&add(&self.exp(z)?, &self.exp(&neg(z))?), -1))
    }

    fn sinh(&self, z: &C) -> Answer {
        Ok(scale(&sub(&self.exp(z)?, &self.exp(&neg(z))?), -1))
    }

    fn asin(&self, z: &C) -> Answer {
        Ok(over_i(&self.asinh(&times_i(z))?))
    }

    fn acos(&self, z: &C) -> Answer {
        let root = self.sqrt(&sub(&one(), &mul(z, z)))?;
        Ok(over_i(&self.ln(&add(z, &times_i(&root)))?))
    }

    fn asinh(&self, z: &C) -> Answer {
        let negative = z.0.is_negative();
        let z = if negative { neg(z) } else { z.clone() };
        let root = self.sqrt(&add(&one(), &mul(&z, &z)))?;
        let log = self.ln(&add(&root, &z))?;
        Ok(if negative { neg(&log) } else { log })
    }

    fn acosh(&self, z: &C) -> Answer {
        let root = self.sqrt(&sub(&mul(z, z), &one()))?;
        self.ln(&add(z, &root))
    }

    /// Half the logarithm of a quotient.
    fn half_ln(&self, over: &C, under: &C) -> Answer {
        if is_zero(over) {
            return Err(UNDEFINED.to_string());
        }
        Ok(scale(&self.ln(&div(over, under)?)?, -1))
    }

    fn gd(&self, z: &C) -> Answer {
        if z.1.is_zero() {
            return Ok((number::gd(&z.0, self.eps)?, Num::zero()));
        }
        if z.0.is_zero() {
            return self.gd_imaginary(&z.1);
        }
        let negative = z.0.is_negative();
        let z = if negative { neg(z) } else { z.clone() };
        let up = self.exp(&z)?;
        let over = add(&times_i(&up), &one());
        let under = add(&i(), &up);
        if is_zero(&over) || is_zero(&under) {
            return Err(UNDEFINED.to_string());
        }
        let out = over_i(&self.ln(&div(&over, &under)?)?);
        Ok(if negative { neg(&out) } else { out })
    }

    /// `gd` on the imaginary axis.
    fn gd_imaginary(&self, y: &Num) -> Answer {
        let n = -log2_floor(self.eps);
        let (mut sin, mut cos) = self.sin_cos(y, n + 8);
        let lost = match cos.is_zero() {
            true => i64::MAX,
            false => -log2_floor(&cos),
        };
        if lost > n {
            return Err(UNDEFINED.to_string());
        }
        let negative = sin.is_negative();
        if lost > 8 {
            (sin, cos) = self.sin_cos(y, n + lost);
        }
        let over = Num::one() + if negative { -&sin } else { sin.clone() };
        let log = number::ln(&(over / &cos).abs(), self.eps)?;
        let im = if negative { -log } else { log };
        let re = match cos.is_negative() {
            true => {
                let pi = number::acos(&int(-1), self.eps)?;
                if y.is_negative() {
                    -pi
                } else {
                    pi
                }
            }
            false => Num::zero(),
        };
        Ok((re, im))
    }
}

/// Whether `name` of the real number `x` has a complex result.
pub fn leaves_reals(name: &str, x: &Num) -> bool {
    let one = Num::one();
    match name {
        "asin" | "acos" | "atanh" => x.abs() > one,
        "ln" => x.is_negative(),
        "acosh" => x < &one,
        "acoth" | "asec" | "acsc" => x.abs() < one && !x.is_zero(),
        "asech" => x.is_negative() || x > &one,
        _ => false,
    }
}

/// Evaluate `name` at `z`, or `None` if it is not defined here.
pub fn apply(name: &str, z: &C, eps: &Num, mode: u8) -> Option<Answer> {
    let goal = Goal { eps, mode };
    let inverse = || div(&one(), z);
    let halved = |z: C| scale(&z, -1);
    let doubled = |z: &C| scale(z, 1);
    let cos = || goal.cos(z);
    let sin = || goal.sin(z);
    let work = || {
        Ok(match name {
            "exp" => goal.exp(z)?,
            "ln" => goal.ln(z)?,
            "sin" => sin()?,
            "cos" => cos()?,
            "tan" => div(&sin()?, &cos()?)?,
            "cot" => div(&cos()?, &sin()?)?,
            "sec" => div(&one(), &cos()?)?,
            "csc" => div(&one(), &sin()?)?,
            "sinh" => goal.sinh(z)?,
            "cosh" => goal.cosh(z)?,
            "tanh" => div(&goal.sinh(z)?, &goal.cosh(z)?)?,
            "coth" => div(&goal.cosh(z)?, &goal.sinh(z)?)?,
            "sech" => div(&one(), &goal.cosh(z)?)?,
            "csch" => div(&one(), &goal.sinh(z)?)?,
            "asin" => goal.asin(z)?,
            "acos" => goal.acos(z)?,
            "atan" => over_i(&goal.half_ln(&sub(&i(), z), &add(&i(), z))?),
            "acot" => over_i(&goal.half_ln(&add(z, &i()), &sub(z, &i()))?),
            "asec" => goal.acos(&inverse()?)?,
            "acsc" => goal.asin(&inverse()?)?,
            "asinh" => goal.asinh(z)?,
            "acosh" => goal.acosh(z)?,
            "atanh" => goal.half_ln(&add(&one(), z), &sub(&one(), z))?,
            "acoth" => goal.half_ln(&add(z, &one()), &sub(z, &one()))?,
            "asech" => goal.acosh(&inverse()?)?,
            "acsch" => goal.asinh(&inverse()?)?,
            "gd" => goal.gd(z)?,
            "agd" => over_i(&goal.gd(&times_i(z))?),
            "cis" => goal.exp(&times_i(z))?,
            "cas" => add(&sin()?, &cos()?),
            "versin" => sub(&one(), &cos()?),
            "coversin" => sub(&one(), &sin()?),
            "vercos" => add(&one(), &cos()?),
            "covercos" => add(&one(), &sin()?),
            "haversin" => halved(sub(&one(), &cos()?)),
            "hacoversin" => halved(sub(&one(), &sin()?)),
            "havercos" => halved(add(&one(), &cos()?)),
            "hacovercos" => halved(add(&one(), &sin()?)),
            "exsec" => sub(&div(&one(), &cos()?)?, &one()),
            "excsc" => sub(&div(&one(), &sin()?)?, &one()),
            "crd" | "chord" => doubled(&goal.sin(&halved(z.clone()))?),
            _ => return Err(String::new()),
        })
    };
    Some(work()).filter(|result| !matches!(result, Err(e) if e.is_empty()))
}

/// The number at distance `r` from 0 in the direction `angle`.
pub fn polar(r: &Num, angle: &Num, eps: &Num, mode: u8) -> Answer {
    let goal = Goal { eps, mode };
    if r.is_zero() {
        return Ok(zero());
    }
    let (m, n) = (log2_floor(r) + 1, log2_floor(eps));
    if m < n {
        return Ok(zero());
    }
    if angle.is_zero() {
        return Ok((r.clone(), Num::zero()));
    }
    let (sin, cos) = goal.sin_cos(angle, m - n + 2);
    Ok((goal.round(&(r * cos)), goal.round(&(r * sin))))
}

/// The principal value of `x^y`.
pub fn power(x: &C, y: &C, eps: &Num, mode: u8) -> Answer {
    let goal = Goal { eps, mode };
    if x.1.is_zero() && y.1.is_zero() && !x.0.is_negative() {
        return Ok((goal.round(&trans::power(&x.0, &y.0, eps)?), Num::zero()));
    }
    if is_zero(x) {
        return match y.1.is_zero() && y.0.is_negative() {
            true => Err("zero to a negative power".to_string()),
            false => Ok(zero()),
        };
    }
    // Bits for the logarithm, so that the power is right to `eps`.
    let n = log2_floor(eps);
    let (mut m1, mut m2) = (-1_000_000, -1_000_000);
    let (mut k1, mut k2) = (0, 0);
    if !y.0.is_zero() {
        let size = &x.0 * &x.0 + &x.1 * &x.1;
        m1 = log2_floor(&y.0);
        let log = number::ln(&size, &bit_value(-m1 - 1))?;
        k1 = bits_of_exp(&(log * &y.0))?;
    }
    if !y.1.is_zero() {
        m2 = log2_floor(&y.1);
        let angle = number::atan2(&x.1, &x.0, &bit_value(-m2 - 1))?;
        k2 = bits_of_exp(&scaled(&(angle * &y.1), -1))?;
    }
    let k = k1.saturating_sub(k2).saturating_add(1);
    if k < n {
        return Ok(zero());
    }
    // Past this the result would have millions of digits.
    if k > trans::MAX_BITS {
        return Err("power: result too large".to_string());
    }
    let log = goal.with(&bit_value(n - k - m1.max(m2) - 2)).ln(x)?;
    goal.exp(&mul(&log, y))
}

/// The principal root of `z` of the given degree, which is positive.
pub fn root(z: &C, degree: &BigInt, eps: &Num, mode: u8) -> Answer {
    let goal = Goal { eps, mode };
    if *z == one() || degree.is_one() {
        return Ok(z.clone());
    }
    if *degree == BigInt::from(2) {
        return goal.sqrt(z);
    }
    if z.1.is_zero() && !z.0.is_negative() {
        return Ok((trans::root(&z.0, degree, eps)?, Num::zero()));
    }
    let n = log2_floor(eps);
    let size = &z.0 * &z.0 + &z.1 * &z.1;
    let size = trans::root(&size, &(degree * 2), &bit_value(n - 4))?;
    if size.is_zero() || log2_floor(&size) < n {
        return Ok(zero());
    }
    let angle = number::atan2(&z.1, &z.0, &bit_value(n - log2_floor(&size) - 4))?;
    let angle = angle / Num::from_integer(degree.clone());
    polar(&size, &angle, eps, mode)
}
