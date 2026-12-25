//! The error, gamma, zeta and Bessel functions, which are this port's own
//! additions to calc.
//!
//! Each works in fixed point with enough spare bits for its error to stay well
//! inside `epsilon`, and rounds once at the end. The formulas are the usual
//! ones: Taylor series, and Stirling and Euler-Maclaurin expansions with
//! Bernoulli numbers.

use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::fixed::log2_floor;
use crate::number::{self, Num};

fn whole(n: i64) -> Num {
    Num::from_integer(BigInt::from(n))
}

/// Numbers counted in units of 2^-bits.
struct Fixed {
    bits: i64,
}

impl Fixed {
    fn of(&self, x: &Num) -> BigInt {
        (x.numer() << self.bits) / x.denom()
    }

    fn times(&self, a: &BigInt, b: &BigInt) -> BigInt {
        // Towards zero, so that the terms of a series do get there.
        let (sign, size) = (a * b).into_parts();
        BigInt::from_biguint(sign, size >> self.bits)
    }

    fn number(&self, x: BigInt) -> Num {
        Num::new(x, BigInt::one() << self.bits)
    }

    /// The error to allow in what a function of `number` gives.
    fn error(&self) -> Num {
        self.number(BigInt::one())
    }
}

/// Bits after the point that make an error well below `epsilon`.
fn bits_for(epsilon: &Num) -> i64 {
    (-log2_floor(epsilon)).max(0) + 12
}

/// `x` as a machine number when its size is at most `limit`.
fn moderate(name: &str, x: &Num, limit: i64) -> Result<i64, String> {
    let size = x.abs().ceil().to_integer().to_i64();
    size.filter(|&size| size <= limit)
        .ok_or_else(|| format!("{name}: argument too large"))
}

/// B(2k) / (2k)! for k = 1 .. count, from the tangent numbers. Unlike B(2k)
/// these shrink, so they do not magnify the error of what they multiply.
fn bernoulli_even(fixed: &Fixed, count: usize) -> Vec<BigInt> {
    let mut tangent = vec![BigInt::one(); count + 1];
    for k in 2..=count {
        tangent[k] = &tangent[k - 1] * (k - 1);
    }
    for k in 2..=count {
        for j in k..=count {
            tangent[j] = &tangent[j - 1] * (j - k) + &tangent[j] * (j - k + 2);
        }
    }
    let mut factorial = BigInt::one();
    let number = |(k, t): (usize, BigInt)| {
        factorial *= (2 * k - 1) * (2 * k);
        let power = (BigInt::one() << (2 * k)) - 1;
        // The other 2^(2k) of the divisor is taken off the shift.
        let shift = fixed.bits - 2 * k as i64;
        let t = t * (2 * k);
        let t = if shift >= 0 { t << shift } else { t >> -shift };
        let size = t / (power * &factorial);
        if k % 2 == 1 {
            size
        } else {
            -size
        }
    };
    tangent
        .into_iter()
        .enumerate()
        .skip(1)
        .map(number)
        .collect()
}

/// How far the expansions with Bernoulli numbers must start from zero for
/// `bits` bits, and how many terms they may need.
fn expansion(bits: i64) -> (i64, usize) {
    (bits / 2 + 5, (bits / 9 + 10) as usize)
}

/// The error function.
pub fn erf(x: &Num, epsilon: &Num) -> Result<Num, String> {
    Ok(number::round_to_epsilon(
        &erf_unrounded(x, epsilon)?,
        epsilon,
    ))
}

/// 1 - erf(x).
pub fn erfc(x: &Num, epsilon: &Num) -> Result<Num, String> {
    let rest = Num::one() - erf_unrounded(x, epsilon)?;
    Ok(number::round_to_epsilon(&rest, epsilon))
}

fn erf_unrounded(x: &Num, epsilon: &Num) -> Result<Num, String> {
    let bits = bits_for(epsilon);
    let square = x * x;
    // Further out the distance from 1, below e^(-x^2), does not show.
    if square > whole(bits) {
        return Ok(x.signum());
    }
    let size = square.ceil().to_integer().to_i64().unwrap_or(bits);
    let fixed = Fixed {
        bits: bits + 2 * size + 20,
    };
    // e^(-x^2) times the sum of 2^n x^(2n+1) / (1 * 3 * .. (2n+1)).
    let step = fixed.of(&(&square * whole(2)));
    let mut term = fixed.of(x);
    let mut sum = term.clone();
    let mut odd = 1i64;
    while !term.is_zero() {
        odd += 2;
        term = fixed.times(&term, &step) / odd;
        sum += &term;
    }
    let error = fixed.error();
    let scale = number::exp(&-square, &error)?;
    let root = number::sqrt(&number::pi_to(&error), &error)?;
    Ok(fixed.number(sum) * scale * whole(2) / root)
}

/// ln(gamma(x)) for x > 0, to `bits` bits after the point.
fn ln_gamma(x: &Num, bits: i64) -> Result<Num, String> {
    let bits = bits + 8;
    let (start, terms) = expansion(bits);
    // Move up to where Stirling's expansion is good enough, keeping only the
    // leading bits of the product of what is passed.
    let digits = Fixed {
        bits: bits + 64 + (-log2_floor(x)).max(0),
    };
    let one = BigInt::one() << digits.bits;
    let passes = (whole(start) - x).ceil().to_integer().to_i64();
    let passes = passes.unwrap_or(0).max(0);
    let mut factor = digits.of(x);
    let mut product = one.clone();
    let mut dropped = 0i64;
    for _ in 0..passes {
        product = digits.times(&product, &factor);
        let extra = product.bits() as i64 - 2 * digits.bits;
        if extra > 0 {
            product >>= extra;
            dropped += extra;
        }
        factor += &one;
    }
    let passed = digits.number(product << dropped);
    let y = x + whole(passes);
    let fixed = Fixed {
        bits: bits + log2_floor(&y).max(0) + 8,
    };
    let error = fixed.error();
    let half = Num::new(BigInt::one(), BigInt::from(2));
    let two_pi = number::pi_to(&error) * whole(2);
    let mut sum = (&y - &half) * number::ln(&y, &error)? - &y + number::ln(&two_pi, &error)? * half;
    let inverse = y.recip();
    let square = fixed.of(&(&inverse * &inverse));
    // (2k - 2)! / y^(2k - 1)
    let mut power = fixed.of(&inverse);
    let mut series = BigInt::zero();
    for (k, b) in (1i64..).zip(bernoulli_even(&fixed, terms)) {
        let term = fixed.times(&power, &b);
        if term.is_zero() {
            break;
        }
        series += term;
        power = fixed.times(&(power * (2 * k * (2 * k - 1))), &square);
    }
    sum += fixed.number(series);
    Ok(sum - number::ln(&passed, &error)?)
}

/// sin(pi * x) for an `x` that is not whole, to `bits` significant bits.
fn sin_pi(x: &Num, bits: i64) -> Result<Num, String> {
    let near = x.round();
    let rest = x - &near;
    let error = Fixed {
        bits: bits - log2_floor(&rest) + 8,
    }
    .error();
    let sine = number::sin(&(number::pi_to(&error) * rest), &error)?;
    let odd = !(near / whole(2)).is_integer();
    Ok(if odd { -sine } else { sine })
}

fn no_pole(name: &str, x: &Num) -> Result<(), String> {
    match x.is_integer() && !x.is_positive() {
        true => Err(format!("{name}: not defined at 0, -1, -2, ..")),
        false => Ok(()),
    }
}

/// The gamma function.
pub fn gamma(x: &Num, epsilon: &Num) -> Result<Num, String> {
    no_pole("gamma", x)?;
    let size = moderate("gamma", x, 100_000)?;
    if x.is_integer() {
        let product = (1..size).fold(BigInt::one(), |product, k| product * k);
        return Ok(Num::from_integer(product));
    }
    // The digits before the point take their time to work out.
    moderate("gamma", x, 2000)?;
    // Bits before the point: gamma(x) is below x^x, and about 1/x near 0.
    let before = size * i64::from(size.max(2).ilog2() + 1);
    let bits = bits_for(epsilon) + before + 2 * (-log2_floor(&(x - x.round()))).max(0);
    let error = Fixed { bits }.error();
    let value = if x.is_negative() {
        let other = number::exp(&ln_gamma(&(Num::one() - x), bits)?, &error)?;
        number::pi_to(&error) / (sin_pi(x, bits)? * other)
    } else {
        number::exp(&ln_gamma(x, bits)?, &error)?
    };
    Ok(number::round_to_epsilon(&value, epsilon))
}

/// The logarithm of the size of gamma(x).
pub fn lgamma(x: &Num, epsilon: &Num) -> Result<Num, String> {
    no_pole("lgamma", x)?;
    let bits = bits_for(epsilon);
    let value = if x.is_negative() {
        let error = Fixed { bits }.error();
        let ratio = number::pi_to(&error) / sin_pi(x, bits)?.abs();
        number::ln(&ratio, &error)? - ln_gamma(&(Num::one() - x), bits)?
    } else {
        ln_gamma(x, bits)?
    };
    Ok(number::round_to_epsilon(&value, epsilon))
}

/// The derivative of order `n` + 1 of ln(gamma(x)); for 0, the digamma
/// function.
pub fn polygamma(n: i64, x: &Num, epsilon: &Num) -> Result<Num, String> {
    if n < 0 {
        return Err("polygamma: order must be non-negative".to_string());
    }
    if n > 1000 {
        return Err("polygamma: order too large".to_string());
    }
    no_pole("polygamma", x)?;
    if x.is_negative() {
        moderate("polygamma", x, 100_000)?;
    }
    Ok(number::round_to_epsilon(
        &polygamma_bits(n, x, bits_for(epsilon))?,
        epsilon,
    ))
}

fn polygamma_bits(n: i64, x: &Num, bits: i64) -> Result<Num, String> {
    // (n - 1)! for n >= 1, and n!.
    let below = (1..n).fold(BigInt::one(), |product, k| product * k);
    let factorial = &below * n.max(1);
    let fixed = Fixed {
        bits: bits + factorial.bits() as i64 + 16,
    };
    let (start, terms) = expansion(fixed.bits);
    let start = whole(start + n);
    let power = |y: &Num, k: i64| y.pow(-(k as i32));
    let mut y = x.clone();
    // The sum of 1 / (x + k)^(n + 1) for the steps up to where the expansion
    // is good enough.
    let mut steps = BigInt::zero();
    while y < start {
        steps += fixed.of(&power(&y, n + 1));
        y += Num::one();
    }
    let half = Num::new(BigInt::one(), BigInt::from(2));
    let mut sum = fixed.of(&(power(&y, n + 1) * &half)) + steps;
    sum *= &factorial;
    if n > 0 {
        sum += fixed.of(&power(&y, n)) * &below;
    }
    // (2k + n - 1)! / y^(2k + n)
    let square = fixed.of(&power(&y, 2));
    let mut scale = fixed.of(&power(&y, n)) * &below;
    for (k, b) in (1i64..).zip(bernoulli_even(&fixed, terms)) {
        let last = 2 * k + n - 1;
        scale = fixed.times(&(scale * (last * (last - 1).max(1))), &square);
        let term = fixed.times(&scale, &b);
        if term.is_zero() {
            break;
        }
        sum += term;
    }
    let sum = fixed.number(sum);
    Ok(match n {
        0 => number::ln(&y, &fixed.error())? - sum,
        _ if n % 2 == 1 => sum,
        _ => -sum,
    })
}

/// The Riemann zeta function of a real number.
pub fn zeta(s: &Num, epsilon: &Num) -> Result<Num, String> {
    if s.is_one() {
        return Err("zeta: not defined at 1".to_string());
    }
    if s.is_zero() {
        return Ok(Num::new(BigInt::from(-1), BigInt::from(2)));
    }
    let bits = bits_for(epsilon);
    // Beyond this the terms after the first do not show.
    if s > &whole(bits) {
        return Ok(Num::one());
    }
    let size = moderate("zeta", s, bits.max(1000))?;
    if s.is_negative() && s.is_integer() {
        let exact = number::bernoulli(size + 1)? / whole(-size - 1);
        return Ok(number::round_to_epsilon(&exact, epsilon));
    }
    let value = if s.is_negative() {
        moderate("zeta", s, 150)?;
        // From zeta(1 - s): 2 (2 pi)^(s - 1) sin(pi s / 2) gamma(1 - s).
        let other = Num::one() - s;
        let bits = bits + size * i64::from(size.ilog2() + 1) + 2 * (-log2_floor(s)).max(0) + 8;
        let error = Fixed { bits }.error();
        let two_pi = number::pi_to(&(&error / whole(size + 1))) * whole(2);
        let logarithm =
            ln_gamma(&other, bits)? - number::ln(&two_pi, &(&error / whole(size + 1)))? * &other;
        let half = s / whole(2);
        if half.is_integer() {
            return Ok(Num::zero());
        }
        number::exp(&logarithm, &error)?
            * sin_pi(&half, bits)?
            * zeta_right(&other, bits)?
            * whole(2)
    } else {
        zeta_right(s, bits)?
    };
    Ok(number::round_to_epsilon(&value, epsilon))
}

/// zeta(s) for s > 0, to `bits` bits after the point, by Euler-Maclaurin
/// summation from `start` on.
fn zeta_right(s: &Num, bits: i64) -> Result<Num, String> {
    if s > &whole(bits) {
        return Ok(Num::one());
    }
    let size = moderate("zeta", s, i64::MAX)?;
    let near_one = (-log2_floor(&(s - Num::one()))).max(0);
    let (start, terms) = expansion(bits + 32);

    let fixed = Fixed {
        bits: bits + near_one + 32,
    };
    let error = fixed.error();
    let power = |k: i64| -> Result<Num, String> {
        if let Some(s) = s.is_integer().then(|| s.to_integer().to_i32()).flatten() {
            return Ok(whole(k).pow(-s));
        }
        number::exp(
            &-(s * number::ln(&whole(k), &(&error / whole(size + 1)))?),
            &error,
        )
    };
    let mut sum = BigInt::one() << fixed.bits;
    for k in 2..start {
        let term = fixed.of(&power(k)?);
        if term.is_zero() {
            break;
        }
        sum += term;
    }
    let last = power(start)?;
    let mut sum = fixed.number(sum) + &last * whole(start) / (s - Num::one()) + &last / whole(2);
    // s (s + 1) .. (s + 2j - 2) / start^(s + 2j - 1)
    let mut scale = fixed.of(&(last * s / whole(start)));
    let mut series = BigInt::zero();
    for (j, b) in (1i64..).zip(bernoulli_even(&fixed, terms)) {
        let term = fixed.times(&scale, &b);
        if term.is_zero() {
            break;
        }
        series += term;
        let grown = (s + whole(2 * j - 1)) * (s + whole(2 * j));
        scale = fixed.times(&scale, &fixed.of(&(grown / whole(start * start))));
    }
    sum += fixed.number(series);
    Ok(sum)
}

/// The Bessel function of the first kind and order 0 or 1.
pub fn bessel_j(order: i64, x: &Num, epsilon: &Num) -> Result<Num, String> {
    let size = moderate("bessel", x, 10_000)?;
    let fixed = Fixed {
        bits: bits_for(epsilon) + 2 * size + 20,
    };
    let sum = bessel_sum(&fixed, order, x, |_| Num::one());
    Ok(number::round_to_epsilon(&sum, epsilon))
}

/// The sum of (-1)^k weight(k) (x/2)^(2k + order) / (k! (k + order)!).
fn bessel_sum(fixed: &Fixed, order: i64, x: &Num, mut weight: impl FnMut(i64) -> Num) -> Num {
    let half = x / whole(2);
    let square = fixed.of(&(&half * &half));
    let mut term = match order {
        0 => BigInt::one() << fixed.bits,
        _ => fixed.of(&half),
    };
    let mut sum = BigInt::zero();
    for k in 0.. {
        let weight = weight(k);
        sum += &term * weight.numer() / weight.denom();
        term = -fixed.times(&term, &square) / ((k + 1) * (k + 1 + order));
        if term.is_zero() {
            break;
        }
    }
    fixed.number(sum)
}

/// The Bessel function of the second kind and order 0 or 1.
pub fn bessel_y(order: i64, x: &Num, epsilon: &Num) -> Result<Num, String> {
    if !x.is_positive() {
        return Err(format!("y{order}: argument must be positive"));
    }
    let size = moderate("bessel", x, 10_000)?;
    let near_zero = (-log2_floor(x)).max(0);
    let fixed = Fixed {
        bits: bits_for(epsilon) + 2 * size + near_zero + 24,
    };
    let error = fixed.error();
    let euler = -polygamma_bits(0, &Num::one(), fixed.bits)?;
    let pi = number::pi_to(&error);
    let logarithm = (number::ln(&(x / whole(2)), &error)? + euler) * whole(2);
    // Harmonic numbers: H(k), or H(k) + H(k + 1) for order 1.
    let cut = |h: &Num| fixed.number(fixed.of(h));
    let mut harmonic = Num::zero();
    let series = bessel_sum(&fixed, order, x, |k| {
        if k > 0 {
            harmonic = cut(&(&harmonic + whole(k).recip()));
        }
        match order {
            0 => &harmonic * whole(2),
            _ => &harmonic * whole(2) + whole(k + 1).recip(),
        }
    });
    let mut sum = bessel_sum(&fixed, order, x, |_| Num::one()) * logarithm - series;
    if order == 1 {
        sum -= whole(2) / x;
    }
    Ok(number::round_to_epsilon(&(sum / pi), epsilon))
}
