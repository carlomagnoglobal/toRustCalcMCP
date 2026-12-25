//! Transcendental functions of complex arguments, and of real arguments whose
//! result is complex. Parts are computed to within `eps`; callers round.

use crate::number::{self, Num};
use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};

/// A complex number as (real, imaginary).
type C = (Num, Num);

fn int(n: i64) -> Num {
    Num::from_integer(BigInt::from(n))
}

fn real(n: i64) -> C {
    (int(n), Num::zero())
}

fn add(a: &C, b: &C) -> C {
    (&a.0 + &b.0, &a.1 + &b.1)
}

fn sub(a: &C, b: &C) -> C {
    (&a.0 - &b.0, &a.1 - &b.1)
}

/// The working precision, used to keep the fractions from growing.
struct Ctx {
    eps: Num,
}

/// The largest real part `exp` accepts; the result has about 1.4 times as many
/// bits before the point.
const MAX_EXPONENT: i64 = 10_000_000;

impl Ctx {
    fn round(&self, z: C) -> C {
        (
            number::round_to_epsilon(&z.0, &self.eps),
            number::round_to_epsilon(&z.1, &self.eps),
        )
    }

    fn mul(&self, a: &C, b: &C) -> C {
        self.round((&a.0 * &b.0 - &a.1 * &b.1, &a.0 * &b.1 + &a.1 * &b.0))
    }

    fn div(&self, a: &C, b: &C) -> Result<C, String> {
        let size = &b.0 * &b.0 + &b.1 * &b.1;
        if size.is_zero() {
            return Err("division by zero".to_string());
        }
        let re = (&a.0 * &b.0 + &a.1 * &b.1) / &size;
        let im = (&a.1 * &b.0 - &a.0 * &b.1) / &size;
        Ok(self.round((re, im)))
    }

    fn inv(&self, z: &C) -> Result<C, String> {
        self.div(&real(1), z)
    }

    fn exp(&self, z: &C) -> Result<C, String> {
        if z.0 > int(MAX_EXPONENT) {
            return Err("argument too large".to_string());
        }
        // e^x is below 2^bits, which magnifies the error of the other factor.
        let bits = (&z.0 * int(3) / int(2)).ceil().to_integer().to_i64();
        let bits = bits.unwrap_or(i64::MIN);
        if bits < 0
            && Num::new(
                BigInt::one(),
                BigInt::one() << (bits / 3 * 2).unsigned_abs().min(1 << 24),
            ) < self.eps
        {
            return Ok((Num::zero(), Num::zero()));
        }
        let size = number::exp(&z.0, &self.eps)?;
        let fine = &self.eps / Num::from_integer(BigInt::one() << bits.max(0));
        let (cos, sin) = (number::cos(&z.1, &fine)?, number::sin(&z.1, &fine)?);
        Ok(self.round((&size * cos, size * sin)))
    }

    fn ln(&self, z: &C) -> Result<C, String> {
        let size = &z.0 * &z.0 + &z.1 * &z.1;
        if size.is_zero() {
            return Err("ln of zero".to_string());
        }
        let re = number::ln(&size, &self.eps)? / int(2);
        let im = number::atan2(&z.1, &z.0, &self.eps)?;
        Ok(self.round((re, im)))
    }

    /// The principal square root.
    fn sqrt(&self, z: &C) -> Result<C, String> {
        if z.1.is_zero() {
            let root = number::sqrt(&z.0.abs(), &self.eps)?;
            return Ok(if z.0.is_negative() {
                (Num::zero(), root)
            } else {
                (root, Num::zero())
            });
        }
        let size = number::sqrt(&(&z.0 * &z.0 + &z.1 * &z.1), &self.eps)?;
        let re = number::sqrt(&((&size + &z.0) / int(2)), &self.eps)?;
        let im = number::sqrt(&((&size - &z.0) / int(2)), &self.eps)?;
        Ok((re, if z.1.is_negative() { -im } else { im }))
    }

    fn times_i(z: &C) -> C {
        (-&z.1, z.0.clone())
    }

    fn cosh_sinh(&self, z: &C) -> Result<(C, C), String> {
        let up = self.exp(z)?;
        let down = self.exp(&(-&z.0, -&z.1))?;
        let half = (Num::new(1.into(), 2.into()), Num::zero());
        Ok((
            self.mul(&add(&up, &down), &half),
            self.mul(&sub(&up, &down), &half),
        ))
    }

    fn cos_sin(&self, z: &C) -> Result<(C, C), String> {
        // cos z = cosh iz, and sin z = -i sinh iz.
        let (cos, sinh) = self.cosh_sinh(&Self::times_i(z))?;
        Ok((cos, (sinh.1, -sinh.0)))
    }

    // As in calc, the square root and the logarithm of these four are each
    // rounded to `eps`, so the last digits can be off by more than `eps`.
    // The forms are the ones whose results agree with calc's.
    fn asin(&self, z: &C, eps: &Num) -> Result<C, String> {
        let w = self.asinh(&Self::times_i(z), eps)?;
        Ok((w.1, -w.0))
    }

    fn acos(&self, z: &C, eps: &Num) -> Result<C, String> {
        let root = to_eps(self.sqrt(&sub(&real(1), &self.mul(z, z)))?, eps);
        let log = to_eps(self.ln(&add(z, &Self::times_i(&root)))?, eps);
        Ok((log.1, -log.0))
    }

    fn atan(&self, z: &C) -> Result<C, String> {
        let iz = Self::times_i(z);
        let diff = sub(
            &self.ln(&sub(&real(1), &iz))?,
            &self.ln(&add(&real(1), &iz))?,
        );
        let turned = Self::times_i(&diff);
        Ok((turned.0 / int(2), turned.1 / int(2)))
    }

    fn asinh(&self, z: &C, eps: &Num) -> Result<C, String> {
        let root = to_eps(self.sqrt(&add(&self.mul(z, z), &real(1)))?, eps);
        // Left of the imaginary axis it is -asinh(-z).
        if z.0.is_negative() {
            let log = to_eps(self.ln(&sub(&root, z))?, eps);
            return Ok((-log.0, -log.1));
        }
        Ok(to_eps(self.ln(&add(z, &root))?, eps))
    }

    // These two follow calc's choice of branch, one logarithm of one root
    // or quotient.
    fn acosh(&self, z: &C, eps: &Num) -> Result<C, String> {
        let root = to_eps(self.sqrt(&sub(&self.mul(z, z), &real(1)))?, eps);
        Ok(to_eps(self.ln(&add(z, &root))?, eps))
    }

    fn atanh(&self, z: &C) -> Result<C, String> {
        let ratio = self.div(&add(&real(1), z), &sub(&real(1), z))?;
        let log = self.ln(&ratio)?;
        Ok((log.0 / int(2), log.1 / int(2)))
    }
}

/// Both parts to the nearest multiple of `eps`.
fn to_eps((re, im): C, eps: &Num) -> C {
    (
        number::round_to_epsilon(&re, eps),
        number::round_to_epsilon(&im, eps),
    )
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

/// Evaluate `name` at `re + im i`, or `None` if it is not defined here.
pub fn apply(name: &str, re: &Num, im: &Num, eps: &Num) -> Option<Result<C, String>> {
    let guard = Num::from_integer(BigInt::from(10).pow(10));
    let ctx = Ctx { eps: eps / guard };
    let z = (re.clone(), im.clone());
    let z = &z;
    let one = real(1);
    let half = (Num::new(1.into(), 2.into()), Num::zero());
    Some((|| {
        let cos = || Ok::<_, String>(ctx.cos_sin(z)?.0);
        let sin = || Ok::<_, String>(ctx.cos_sin(z)?.1);
        Ok(match name {
            "exp" => ctx.exp(z)?,
            "ln" => ctx.ln(z)?,
            "sin" => sin()?,
            "cos" => cos()?,
            "tan" => ctx.div(&sin()?, &cos()?)?,
            "cot" => ctx.div(&cos()?, &sin()?)?,
            "sec" => ctx.inv(&cos()?)?,
            "csc" => ctx.inv(&sin()?)?,
            "sinh" => ctx.cosh_sinh(z)?.1,
            "cosh" => ctx.cosh_sinh(z)?.0,
            "tanh" | "coth" => {
                let (cosh, sinh) = ctx.cosh_sinh(z)?;
                match name {
                    "tanh" => ctx.div(&sinh, &cosh)?,
                    _ => ctx.div(&cosh, &sinh)?,
                }
            }
            "sech" => ctx.inv(&ctx.cosh_sinh(z)?.0)?,
            "csch" => ctx.inv(&ctx.cosh_sinh(z)?.1)?,
            "asin" => ctx.asin(z, eps)?,
            "acos" => ctx.acos(z, eps)?,
            "atan" => ctx.atan(z)?,
            "acot" => ctx.atan(&ctx.inv(z)?)?,
            "asec" => ctx.acos(&ctx.inv(z)?, eps)?,
            "acsc" => ctx.asin(&ctx.inv(z)?, eps)?,
            "asinh" => ctx.asinh(z, eps)?,
            "acosh" => ctx.acosh(z, eps)?,
            "atanh" => ctx.atanh(z)?,
            "acoth" => ctx.atanh(&ctx.inv(z)?)?,
            "asech" => ctx.acosh(&ctx.inv(z)?, eps)?,
            "acsch" => ctx.asinh(&ctx.inv(z)?, eps)?,
            "cis" => ctx.exp(&Ctx::times_i(z))?,
            "cas" => add(&cos()?, &sin()?),
            "versin" => sub(&one, &cos()?),
            "coversin" => sub(&one, &sin()?),
            "vercos" => add(&one, &cos()?),
            "covercos" => add(&one, &sin()?),
            "haversin" => ctx.mul(&sub(&one, &cos()?), &half),
            "hacoversin" => ctx.mul(&sub(&one, &sin()?), &half),
            "havercos" => ctx.mul(&add(&one, &cos()?), &half),
            "hacovercos" => ctx.mul(&add(&one, &sin()?), &half),
            "exsec" => sub(&ctx.inv(&cos()?)?, &one),
            "excsc" => sub(&ctx.inv(&sin()?)?, &one),
            "chord" | "crd" => {
                let halved = ctx.mul(z, &half);
                ctx.mul(&real(2), &ctx.cos_sin(&halved)?.1)
            }
            _ => return Err(String::new()),
        })
    })())
    .filter(|result| !matches!(result, Err(e) if e.is_empty()))
}

/// Most decimal digits carried to keep a large power accurate.
const MAX_POWER_DIGITS: f64 = 100_000.0;

/// The principal value of `x^y`, to the nearest multiple of `eps`, where
/// either may be complex.
pub fn power(x: C, y: C, eps: &Num) -> Result<C, String> {
    if x.0.is_zero() && x.1.is_zero() {
        return match y.0.is_positive() || (y.0.is_zero() && y.1.is_zero()) {
            true => Ok((Num::zero(), Num::zero())),
            false => Err("zero to a negative power".to_string()),
        };
    }
    // Digits of the result before the point, which `eps` must allow for.
    let float = |n: &Num| n.to_f64().unwrap_or(f64::MAX);
    let size = float(&x.0).hypot(float(&x.1)).ln().abs() + std::f64::consts::PI;
    let digits = (float(&y.0).hypot(float(&y.1)) * size / std::f64::consts::LN_10).ceil();
    if digits.is_nan() || digits > MAX_POWER_DIGITS {
        return Err("power: result too large".to_string());
    }
    let guard = Num::from_integer(BigInt::from(10).pow(digits as u32 + 10));
    let ctx = Ctx { eps: eps / guard };
    let log = ctx.ln(&x)?;
    let product = (&y.0 * &log.0 - &y.1 * &log.1, &y.0 * &log.1 + &y.1 * &log.0);
    let (re, im) = ctx.exp(&ctx.round(product))?;
    Ok((
        number::round_to_epsilon(&re, eps),
        number::round_to_epsilon(&im, eps),
    ))
}
