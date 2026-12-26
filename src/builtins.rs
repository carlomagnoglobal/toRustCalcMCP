//! Builtin functions (~40 of them).

use crate::block::{self, copy_into, Block};
use crate::blum::{self, Blum};
use crate::calc::arguments::{self, Verdict};
use crate::clock;
use crate::config::Mode;
use crate::errors;
use crate::eval::Interp;
use crate::eval::{BuiltinFn, FileMode};
use crate::input::Octet;
use crate::number::{self, Num};
use crate::parser::BinOp;
use crate::rand;
use crate::special;
use crate::value::Value;
use crate::value::{Assoc, Atom, Itself};
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::rc::Rc;

fn argc(name: &str, args: &[Value], expected: usize) -> Result<(), String> {
    if args.len() != expected {
        return Err(format!(
            "{}() expects {} argument{}, got {}",
            name,
            expected,
            if expected == 1 { "" } else { "s" },
            args.len()
        ));
    }
    Ok(())
}

fn argc_range(name: &str, args: &[Value], lo: usize, hi: usize) -> Result<(), String> {
    if args.len() < lo || args.len() > hi {
        return Err(format!(
            "{}() expects {}-{} arguments, got {}",
            name,
            lo,
            hi,
            args.len()
        ));
    }
    Ok(())
}

fn n(args: &[Value], i: usize) -> Result<&Num, String> {
    args[i].as_number()
}

fn int(args: &[Value], i: usize) -> Result<BigInt, String> {
    let rat = n(args, i)?;
    if !rat.is_integer() {
        return Err("not an integer".to_string());
    }
    Ok(rat.numer().clone())
}

fn real_part(v: &Value) -> Result<Num, String> {
    match v {
        Value::Number(r) => Ok(r.clone()),
        Value::Complex(r, _) => Ok(r.clone()),
        _ => Err("not a number".to_string()),
    }
}

fn imag_part(v: &Value) -> Result<Num, String> {
    match v {
        Value::Number(_) => Ok(Num::zero()),
        Value::Complex(_, i) => Ok(i.clone()),
        _ => Err("not a number".to_string()),
    }
}

// Absolute value
fn f_abs(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("abs", a, 1, 2)?;
    if a[0] == Value::Null {
        return Ok(Value::Null);
    }
    if let Value::Complex(re, im) = &a[0] {
        let eps = match a.get(1) {
            Some(_) => n(a, 1)?.abs(),
            None => _it.epsilon(),
        };
        if eps.is_zero() {
            return Err("abs: epsilon must not be zero".to_string());
        }
        return Ok(Value::Number(number::sqrt(&(re * re + im * im), &eps)?));
    }
    Ok(Value::Number(n(a, 0)?.abs()))
}

// Sign: -1, 0, or 1
fn f_sgn(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sgn", a, 1)?;
    if a[0] == Value::Null {
        return Ok(Value::Null);
    }
    if let Value::Complex(re, im) = &a[0] {
        return Ok(complex_or_real(re.signum(), im.signum()));
    }
    let x = n(a, 0)?;
    let r = if x.is_positive() {
        Num::from_integer(BigInt::from(1))
    } else if x.is_negative() {
        Num::from_integer(BigInt::from(-1))
    } else {
        Num::from_integer(BigInt::from(0))
    };
    Ok(Value::Number(r))
}

// Integer part (truncate toward zero)
fn f_int(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("int", a, 1)?;
    if a[0] == Value::Null {
        return Ok(Value::Null);
    }
    Ok(match &a[0] {
        Value::Complex(re, im) => {
            let (re, im) = (number::trunc(re), number::trunc(im));
            match im.is_zero() {
                true => Value::Number(re),
                false => Value::Complex(re, im),
            }
        }
        _ => Value::Number(number::trunc(n(a, 0)?)),
    })
}

// Fractional part
fn f_frac(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("frac", a, 1)?;
    Ok(match &a[0] {
        Value::Complex(re, im) => {
            let (re, im) = (number::frac(re), number::frac(im));
            match im.is_zero() {
                true => Value::Number(re),
                false => Value::Complex(re, im),
            }
        }
        _ => Value::Number(number::frac(n(a, 0)?)),
    })
}

// Floor
fn f_floor(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("floor", a, 1)?;
    if a[0] == Value::Null {
        return Ok(Value::Null);
    }
    if let Value::Complex(..) = &a[0] {
        return appr_value(&a[0], &Num::one(), 0);
    }
    Ok(Value::Number(number::floor(n(a, 0)?)))
}

// Ceiling
fn f_ceil(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ceil", a, 1)?;
    if a[0] == Value::Null {
        return Ok(Value::Null);
    }
    if let Value::Complex(..) = &a[0] {
        return appr_value(&a[0], &Num::one(), 1);
    }
    Ok(Value::Number(number::ceil(n(a, 0)?)))
}

// Round to nearest integer
fn f_round(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("round", a, 1, 3)?;
    round_places(it, "round", a, 10)
}

/// `round` and `bround`: to a number of places in `base`, or with 32 in the
/// rounding mode to a number of significant figures.
fn round_places(it: &Interp, name: &str, a: &[Value], base: u32) -> Result<Value, String> {
    let places = match a.get(1) {
        None | Some(Value::Null) => 0,
        Some(_) => int(a, 1)?
            .to_i32()
            .filter(|places| places.abs() <= 1 << 24)
            .ok_or_else(|| format!("{name}: places out of range"))?,
    };
    let mode = match a.get(2) {
        None | Some(Value::Null) => config_mode(it, "round"),
        Some(_) => u8::try_from(int(a, 2)?.mod_floor(&BigInt::from(64)))
            .map_err(|_| format!("{name}: bad mode"))?,
    };
    let round = |x: &Num| -> Result<Num, String> {
        let mut places = places;
        if mode & 32 != 0 {
            if x.is_zero() {
                return Ok(Num::zero());
            }
            let before_point = number::ilog_int(x, &BigInt::from(base))? + Num::one();
            places -= before_point.to_i32().unwrap_or(0);
        }
        let unit = Num::from_integer(BigInt::from(base)).pow(-places);
        Ok(number::appr(x, &unit, mode & 31))
    };
    fn each(x: &Value, round: &dyn Fn(&Num) -> Result<Num, String>) -> Result<Value, String> {
        Ok(match x {
            Value::Number(x) => Value::Number(round(x)?),
            Value::Complex(re, im) => complex_or_real(round(re)?, round(im)?),
            Value::List(items) => Value::List(
                items
                    .iter()
                    .map(|v| each(v, round))
                    .collect::<Result<_, _>>()?,
            ),
            Value::Null => Value::Null,
            _ => return Err("not a number".to_string()),
        })
    }
    each(&a[0], &round)
}

fn complex_or_real(re: Num, im: Num) -> Value {
    match im.is_zero() {
        true => Value::Number(re),
        false => Value::Complex(re, im),
    }
}

// Minimum

// Maximum

// Average
fn f_avg(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.is_empty() {
        return Ok(Value::Null);
    }
    argc_range("avg", a, 1, 1024)?;
    // Lists count element by element; a matrix is one value.
    fn gather<'a>(a: &'a [Value], out: &mut Vec<&'a Value>) {
        for v in a {
            match v {
                Value::List(items) => gather(items, out),
                v => out.push(v),
            }
        }
    }
    let mut all = Vec::new();
    gather(a, &mut all);
    let count = Value::Number(Num::from_integer(BigInt::from(all.len())));
    let all = all.into_iter();
    // calc counts null values, but does not add them.
    let mut all = all.filter(|v| !matches!(v, Value::Null));
    let Some(first) = all.next() else {
        return Ok(Value::Null);
    };
    let mut sum = first.clone();
    for v in all {
        sum = it.binary_values(BinOp::Add, sum, v.clone())?;
    }
    it.binary_values(BinOp::Div, sum, count)
}

// GCD
/// gcd of rationals is gcd of numerators over lcm of denominators, and lcm
/// the other way round.
/// gcd of rationals is gcd of numerators over lcm of denominators. lcm is the
/// other way round, and follows calc: later arguments carry their sign, and
/// beside 1 or -1 the result is the size of the other value.
fn gcd_lcm(name: &str, a: &[Value], lcm: bool) -> Result<Value, String> {
    if a.is_empty() {
        return Err(format!("{name}: expects at least 1 argument"));
    }
    let mut result = n(a, 0)?.abs();
    for i in 1..a.len() {
        let x = n(a, i)?;
        result = if !lcm {
            Num::new(result.numer().gcd(x.numer()), result.denom().lcm(x.denom()))
        } else if result.is_zero() || x.is_zero() {
            Num::zero()
        } else if x.abs().is_one() {
            result.abs()
        } else if result.abs().is_one() {
            x.abs()
        } else {
            let gcd = Num::new(result.numer().gcd(x.numer()), result.denom().lcm(x.denom()));
            result * x / gcd
        };
    }
    Ok(Value::Number(result))
}

fn f_gcd(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    gcd_lcm("gcd", a, false)
}

// LCM
fn f_lcm(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    gcd_lcm("lcm", a, true)
}

// Modulo
/// A function of real numbers on both parts of a complex one.
fn each_part(
    it: &mut Interp,
    f: BuiltinFn,
    re: &Num,
    im: &Num,
    rest: &[Value],
) -> Result<Value, String> {
    let mut parts = [re.clone(), im.clone()];
    for part in &mut parts {
        let mut args = vec![Value::Number(part.clone())];
        args.extend_from_slice(rest);
        *part = f(it, &args)?.as_number()?.clone();
    }
    let [re, im] = parts;
    Ok(complex_or_real(re, im))
}

fn f_mod(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("mod", a, 2, 3)?;
    if let Value::Complex(re, im) = &a[0] {
        return each_part(it, f_mod, re, im, &a[1..]);
    }
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    // calc: x - appr(x, y, rnd), so by default the result has the sign of y.
    let mode = mode_arg("mod", a, 2, config_mode(it, "mod"))?;
    Ok(Value::Number(if y.is_zero() {
        x.clone()
    } else {
        x - number::appr(x, y, mode)
    }))
}

// Square root
// sqrt(x [, eps [, z]]), as `help sqrt` describes it.
fn f_sqrt(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("sqrt", a, 1, 3)?;
    let (x, y) = match &a[0] {
        Value::Complex(re, im) => (re.clone(), im.clone()),
        _ => (n(a, 0)?.clone(), Num::zero()),
    };
    let eps = match a.get(1) {
        Some(Value::Null) | None => it.epsilon(),
        Some(_) => n(a, 1)?.clone(),
    };
    if eps.is_zero() {
        return Err("sqrt: eps must not be zero".to_string());
    }
    let z = match a.get(2) {
        Some(_) => int(a, 2)?,
        None => BigInt::from(config_number(it, "sqrt")),
    };
    let z = z.mod_floor(&BigInt::from(128)).to_u8().unwrap_or(0);
    let small = eps.abs().min(Num::one());
    let fine = &small * &small / Num::from_integer(BigInt::from(10).pow(10));
    let (mut re, mut im, exact) = square_root(&x, &y, &fine)?;
    if z & 64 != 0 {
        (re, im) = (-re, -im);
    }
    if !(exact && z & 32 != 0) {
        re = number::appr(&re, &eps, z & 31);
        im = number::appr(&im, &eps, z & 31);
    }
    Ok(match im.is_zero() {
        true => Value::Number(re),
        false => Value::Complex(re, im),
    })
}

/// The square root of a rational, if it is one.
fn exact_sqrt(x: &Num) -> Option<Num> {
    if x.is_negative() {
        return None;
    }
    let root = Num::new(x.numer().sqrt(), x.denom().sqrt());
    (&root * &root == *x).then_some(root)
}

/// The principal square root of `x + yi`, and whether it is exact.
fn square_root(x: &Num, y: &Num, fine: &Num) -> Result<(Num, Num, bool), String> {
    let part = |v: &Num| match exact_sqrt(v) {
        Some(root) => Ok((root, true)),
        None => number::sqrt(v, fine).map(|root| (root, false)),
    };
    if y.is_zero() {
        let (root, exact) = part(&x.abs())?;
        return Ok(match x.is_negative() {
            true => (Num::zero(), root, exact),
            false => (root, Num::zero(), exact),
        });
    }
    let (size, first) = part(&(x * x + y * y))?;
    let two = Num::from_integer(BigInt::from(2));
    // The larger part by a root, and from it the other, as a difference of
    // near equals would lose its digits.
    let (large, second) = part(&((&size + x.abs()) / &two))?;
    let other = y.abs() / (&large * &two);
    let (re, im) = match x.is_negative() {
        true => (other, large),
        false => (large, other),
    };
    let im = if y.is_negative() { -im } else { im };
    Ok((re, im, first && second))
}

// Nth root
fn f_root(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("root", a, 2, 3)?;
    let z = parts("root", &a[0])?;
    let degree = int(a, 1)?;
    if !degree.is_positive() {
        return Err("root: n must be positive".to_string());
    }
    let eps = match a.len() {
        3 => n(a, 2)?.abs(),
        _ => it.epsilon(),
    };
    if eps.is_zero() {
        return Err("root: eps must not be zero".to_string());
    }
    let mode = config_mode(it, "triground");
    crate::calc::complex::root(&z, &degree, &eps, mode).map(from_parts)
}

/// A number as its real and imaginary parts.
fn parts(name: &str, v: &Value) -> Result<(Num, Num), String> {
    match v {
        Value::Number(n) => Ok((n.clone(), Num::zero())),
        Value::Complex(re, im) => Ok((re.clone(), im.clone())),
        _ => Err(format!("{name}: not a number")),
    }
}

fn from_parts((re, im): (Num, Num)) -> Value {
    match im.is_zero() {
        true => Value::Number(re),
        false => Value::Complex(re, im),
    }
}

// Cube root
fn f_cbrt(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cbrt", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::cbrt(n(a, 0)?, &eps)?))
}

// Integer square root
fn f_isqrt(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isqrt", a, 1)?;
    Ok(Value::Number(number::isqrt(n(a, 0)?)?))
}

// Integer nth root
fn f_iroot(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("iroot", a, 2)?;
    let x = n(a, 0)?;
    let n_val = int(a, 1)?;
    let n_i64 = n_val.to_i64().ok_or("iroot: n out of range")?;
    Ok(Value::Number(number::iroot(x, n_i64)?))
}

// Real part of a complex number
fn f_re(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("re", a, 1)?;
    Ok(Value::Number(real_part(&a[0])?))
}

// Imaginary part of a complex number
fn f_im(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("im", a, 1)?;
    Ok(Value::Number(imag_part(&a[0])?))
}

// Argument (phase angle) of a complex number
fn f_arg(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("arg", a, 1, 2)?;
    let eps = match a.len() {
        2 => n(a, 1)?.abs(),
        _ => it.epsilon(),
    };
    if eps.is_zero() {
        return Err("arg: eps must not be zero".to_string());
    }
    let r = real_part(&a[0])?;
    let i = imag_part(&a[0])?;
    if i.is_zero() {
        return Ok(Value::Number(match r.is_negative() {
            true => number::round_to_epsilon(&number::pi_to(&eps), &eps),
            false => Num::zero(),
        }));
    }
    Ok(Value::Number(number::atan2(&i, &r, &eps)?))
}

// Factorial
fn f_fact(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fact", a, 1)?;
    let n_val = int(a, 0)?;
    if n_val.is_negative() {
        return Err("factorial of negative number".to_string());
    }
    let n_u32 = n_val.to_u32().ok_or("factorial argument too large")?;
    let mut result = BigInt::from(1);
    for i in 2..=n_u32 {
        result *= i;
    }
    Ok(Value::Number(Num::from_integer(result)))
}

// Combinations: C(n, k) = n! / (k! * (n-k)!)
/// The number of factors in `comb` and `perm`, bounded to keep it quick.
fn factor_count(name: &str, k: &BigInt) -> Result<u32, String> {
    k.magnitude()
        .to_u32()
        .filter(|&k| k <= 100_000)
        .ok_or_else(|| format!("{name}: argument too large"))
}

/// x (x-1) (x-2) ... with `count` factors.
fn falling(x: &Num, count: u32) -> Num {
    (0..count).fold(Num::one(), |product, i| {
        product * (x - Num::from_integer(BigInt::from(i)))
    })
}

fn f_comb(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("comb", a, 2)?;
    if let Value::Complex(..) = &a[0] {
        let count = factor_count("comb", &int(a, 1)?)?;
        let mut product = integer(BigInt::from(1));
        for i in 0..count {
            let less = it.binary_values(BinOp::Sub, a[0].clone(), integer(BigInt::from(i)))?;
            product = it.binary_values(BinOp::Mul, product, less)?;
            product = it.binary_values(BinOp::Div, product, integer(BigInt::from(i + 1)))?;
        }
        return Ok(product);
    }
    let x = n(a, 0)?;
    let k = int(a, 1)?;
    // Zero for negative k, and for k beyond a non-negative integer x.
    if k.is_negative() || (x.is_integer() && !x.is_negative() && *x.numer() < k) {
        return Ok(integer(BigInt::from(0)));
    }
    // For whole x the shorter of two equal products serves; and for negative
    // ones comb(-x, k) is comb(x + k - 1, k) with the sign of (-1)^k.
    let (top, count, negate) = match (x.is_integer(), x.is_negative()) {
        (false, _) => (x.clone(), k.clone(), false),
        (true, false) => (x.clone(), (x.numer() - &k).min(k.clone()), false),
        (true, true) => {
            let top: BigInt = -x.numer() - 1 + &k;
            let count = (&top - &k).min(k.clone());
            (Num::from_integer(top), count, (&k % 2u32).is_one())
        }
    };
    let count = factor_count("comb", &count)?;
    let factorial = (1..=count).fold(BigInt::from(1), |product, i| product * i);
    let result = falling(&top, count) / Num::from_integer(factorial);
    Ok(Value::Number(if negate { -result } else { result }))
}

// Permutations: P(n, k) = n! / (n-k)!
fn f_perm(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("perm", a, 2)?;
    let x = n(a, 0)?;
    let k = int(a, 1)?;
    let count = factor_count("perm", &k)?;
    if !k.is_negative() {
        return Ok(Value::Number(falling(x, count)));
    }
    // perm(x, -k) = 1 / ((x+1) (x+2) ... (x+k))
    let top = x + Num::from_integer(BigInt::from(count));
    let product = falling(&top, count);
    if product.is_zero() {
        return Err("perm: division by zero".to_string());
    }
    Ok(Value::Number(Num::one() / product))
}

// Fibonacci
fn f_fib(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fib", a, 1)?;
    let n = int(a, 0)?;
    let index = n
        .magnitude()
        .to_u32()
        .filter(|&i| i <= 1_000_000)
        .ok_or("fib argument too large")?;
    let (mut a, mut b) = (BigInt::from(0), BigInt::from(1));
    for _ in 0..index {
        let tmp = a.clone() + &b;
        a = b;
        b = tmp;
    }
    // fib(-n) = (-1)^(n+1) fib(n)
    Ok(integer(if n.is_negative() && index % 2 == 0 {
        -a
    } else {
        a
    }))
}

// Is prime
/// calc's optional `err` argument: returned when the number is outside what
/// its prime functions handle, which is 32 bits.
fn prime_err(name: &str, a: &[Value]) -> Result<Option<Value>, String> {
    let [value, err] = a else {
        return Ok(None);
    };
    let x = value.as_number()?;
    let big = x.numer().magnitude() >= &(1u64 << 32).into();
    let outside = match name {
        "isprime" => big && x.numer().is_odd(),
        "nextprime" => !x.is_integer() || big,
        _ => !x.is_integer() || big || x.numer().magnitude() <= &2u32.into(),
    };
    // Below 2 there is no previous prime, and calc answers 0.
    if name == "prevprime" && x.is_integer() && !big && outside {
        return Ok(Some(Value::Number(Num::zero())));
    }
    Ok(outside.then(|| err.clone()))
}

fn f_isprime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("isprime", a, 1, 2)?;
    if let Some(err) = prime_err("isprime", a)? {
        return Ok(err);
    }
    let n = int(a, 0)?;
    // As in calc, the sign is ignored.
    if n.is_even() {
        return Ok(Value::boolean(n.magnitude() == &2u32.into()));
    }
    if let Some(n_u64) = n.magnitude().to_u64() {
        let is_p = is_prime(n_u64);
        Ok(Value::Number(Num::from_integer(BigInt::from(if is_p {
            1
        } else {
            0
        }))))
    } else {
        Err("number too large for primality test".to_string())
    }
}

// Next prime
fn f_nextprime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("nextprime", a, 1, 2)?;
    if let Some(err) = prime_err("nextprime", a)? {
        return Ok(err);
    }
    // As in calc, the sign is ignored.
    let n = int(a, 0)?.abs();
    if let Some(mut n_u64) = n.to_u64() {
        n_u64 += 1;
        while !is_prime(n_u64) {
            n_u64 += 1;
            if n_u64 > 1_000_000_000_000 {
                return Err("search limit exceeded".to_string());
            }
        }
        Ok(Value::Number(Num::from_integer(BigInt::from(n_u64))))
    } else {
        Err("number too large".to_string())
    }
}

// Previous prime
fn f_prevprime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("prevprime", a, 1, 2)?;
    if let Some(err) = prime_err("prevprime", a)? {
        return Ok(err);
    }
    let n = int(a, 0)?
        .abs()
        .to_i64()
        .ok_or("prevprime: number too large")?;
    // There is no prime below 2, which calc reports as 0.
    Ok(integer(if n <= 2 {
        BigInt::from(0)
    } else {
        number::prevprime(n)?
    }))
}

/// The arguments of `nextcand` and `prevcand`:
/// `(n [, count [, skip [, residue [, modulus]]]])`.
fn candidate_args(
    name: &str,
    a: &[Value],
) -> Result<(BigInt, i64, BigInt, BigInt, BigInt), String> {
    argc_range(name, a, 1, 5)?;
    let or = |i: usize, default: i64| match a.get(i) {
        Some(_) => int(a, i),
        None => Ok(BigInt::from(default)),
    };
    let count = prime_count(name, &or(1, 1)?)?;
    Ok((int(a, 0)?, count, or(2, 1)?, or(3, 0)?, or(4, 1)?))
}

fn prime_count(name: &str, count: &BigInt) -> Result<i64, String> {
    count
        .to_i64()
        .filter(|c| c.unsigned_abs() < 1 << 24)
        .ok_or_else(|| format!("{name}: count too large"))
}

// nextcand(n [, count [, skip [, residue [, modulus]]]])
fn f_nextcand(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let (n, count, skip, residue, modulus) = candidate_args("nextcand", a)?;
    let generator = calc_rand(it)?;
    let random = &mut |span: &BigInt| random_below(generator, span);
    let found = number::nextcand(&n, count, &skip, &residue, &modulus, random)?;
    Ok(integer(found))
}

// prevcand(n [, count [, skip [, residue [, modulus]]]])
fn f_prevcand(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let (n, count, skip, residue, modulus) = candidate_args("prevcand", a)?;
    let generator = calc_rand(it)?;
    let random = &mut |span: &BigInt| random_below(generator, span);
    let found = number::prevcand(&n, count, &skip, &residue, &modulus, random)?;
    Ok(integer(found))
}

// gcdrem(x, y): remove factors common with y from x
fn f_gcdrem(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("gcdrem", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;
    if y.is_zero() {
        return Ok(integer(BigInt::one()));
    }
    Ok(Value::Number(Num::from_integer(number::gcdrem(&x, &y))))
}

// bround(x, places): round to binary places
fn f_bround(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("bround", a, 1, 3)?;
    round_places(it, "bround", a, 2)
}

// btrunc(x, places): truncate to binary places
fn f_btrunc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("btrunc", a, 1, 2)?;
    let x = n(a, 0)?;
    let places = if a.len() == 2 {
        int(a, 1)?.to_i64().ok_or("btrunc: places out of range")?
    } else {
        0
    };
    Ok(Value::Number(number::btrunc(x, places)))
}

// Every prime factor with multiplicity (an extension; see `factor`)
fn f_factors(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("factors", a, 1)?;
    let n = int(a, 0)?.to_i64().ok_or("factors: number too large")?;
    let factors = number::factor(n)?;
    let result_list: Vec<Value> = factors
        .iter()
        .map(|f| Value::Number(Num::from_integer(f.clone())))
        .collect();
    Ok(Value::List(result_list))
}

// calc's factor(n[, limit[, err]]): the smallest prime factor of |n| that is
// below |n| and not above |limit|, else 1.
fn f_factor(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("factor", a, 1, 3)?;
    let x = int(a, 0)?.abs();
    let limit = match a.len() {
        1 => BigInt::from(u32::MAX),
        _ => int(a, 1)?.abs(),
    };
    let Some(limit) = limit.to_u64().filter(|&l| l <= u64::from(u32::MAX)) else {
        return a
            .get(2)
            .cloned()
            .ok_or("factor: limit must be below 2^32".to_string());
    };
    smallest_factor(&x, limit).map(|f| integer(f.into()))
}

/// Miller-Rabin with the first twenty primes as bases, exact below 2^64.
/// For odd `x > 71`.
fn probably_prime(x: &BigInt) -> bool {
    let one = BigInt::one();
    let less = x - &one;
    let twos = less.trailing_zeros().unwrap_or(0);
    let odd = &less >> twos;
    [
        2u32, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71,
    ]
    .iter()
    .all(|&base| {
        let mut y = BigInt::from(base).modpow(&odd, x);
        if y == one || y == less {
            return true;
        }
        (1..twos).any(|_| {
            y = &y * &y % x;
            y == less
        })
    })
}

/// Trial divisors tried one by one before other methods.
const TRIAL_LIMIT: u64 = 1 << 24;

fn smallest_factor(x: &BigInt, limit: u64) -> Result<u64, String> {
    if x.is_zero() {
        // Zero is divisible by everything.
        return Ok(if limit < 2 { 1 } else { 2 });
    }
    // Machine words where possible: most numbers fit, and it is far quicker.
    let word = x.to_u64();
    let divides = |d: u64| match word {
        Some(x) => x % d == 0,
        None => (x % d).is_zero(),
    };
    // Whether `d` may be a proper factor and is still wanted.
    let fits = |d: u64| d <= limit && word.is_none_or(|x| d < x);
    let past_root = |d: u64| word.is_some_and(|x| d.saturating_mul(d) > x);
    if fits(2) && divides(2) {
        return Ok(2);
    }
    let mut d = 3u64;
    while d <= TRIAL_LIMIT && fits(d) && !past_root(d) {
        if divides(d) {
            return Ok(d);
        }
        d += 2;
    }
    // No factor is left below the square root, or all of those allowed are
    // ruled out, or the rest is prime.
    if !fits(d) || past_root(d) || probably_prime(x) {
        return Ok(1);
    }
    // Past here the factor is large. A composite this small then has exactly
    // two prime factors, so finding either one gives the smaller.
    let small = x.to_u64().ok_or("factor: search limit too large")?;
    let one = pollard_rho(small);
    let least = one.min(small / one);
    Ok(if least <= limit { least } else { 1 })
}

/// A proper factor of an odd composite `n`.
fn pollard_rho(n: u64) -> u64 {
    let step =
        |x: u64, c: u64| ((u128::from(x) * u128::from(x) + u128::from(c)) % u128::from(n)) as u64;
    for c in 1.. {
        let (mut slow, mut fast, mut divisor) = (2u64, 2u64, 1u64);
        while divisor == 1 {
            slow = step(slow, c);
            fast = step(step(fast, c), c);
            let (mut a, mut b) = (slow.abs_diff(fast), n);
            while a != 0 {
                (a, b) = (b % a, a);
            }
            divisor = b;
        }
        if divisor != n {
            return divisor;
        }
    }
    unreachable!("some constant splits a composite")
}

// Largest prime factor
fn f_lfactor(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("lfactor", a, 1, 2)?;
    // With one argument, an extension: the largest prime factor.
    if a.len() == 1 {
        let n = int(a, 0)?.to_i64().ok_or("lfactor: number too large")?;
        return Ok(Value::Number(Num::from_integer(number::lfactor(n)?)));
    }
    // calc's lfactor(x, count): the smallest prime factor below |x| among the
    // first count primes, or 1.
    let x = int(a, 0)?.abs();
    let count = int(a, 1)?
        .to_u64()
        .filter(|&c| c <= 1_000_000)
        .ok_or("lfactor: count out of range")?;
    let mut prime = 2u64;
    let mut seen = 0;
    while seen < count && BigInt::from(prime) < x {
        if is_prime(prime) {
            if (&x % prime).is_zero() {
                return Ok(integer(BigInt::from(prime)));
            }
            seen += 1;
        }
        prime += 1;
    }
    Ok(integer(BigInt::from(1)))
}

// Probabilistic primality test
fn f_ptest(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("ptest", a, 1, 3)?;
    let or_one = |i: usize| match a.get(i) {
        Some(_) => int(a, i),
        None => Ok(BigInt::from(1)),
    };
    let count = prime_count("ptest", &or_one(1)?)?;
    let (n, skip) = (int(a, 0)?, or_one(2)?);
    let generator = calc_rand(it)?;
    let random = &mut |span: &BigInt| random_below(generator, span);
    Ok(Value::boolean(number::ptest(&n, count, &skip, random)))
}

// Euler numbers
fn f_euler(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("euler", a, 1)?;
    let n = int(a, 0)?.to_i64().ok_or("euler: index too large")?;
    Ok(Value::Number(Num::from_integer(number::euler(n)?)))
}

// Bernoulli numbers
fn f_bernoulli(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("bernoulli", a, 1)?;
    let n = match &a[0] {
        Value::Number(n) if n.is_integer() => n.to_integer(),
        _ => return Err("E_BERN".to_string()),
    };
    // As in calc, those of negative index are 0.
    if n.is_negative() {
        return Ok(Value::Number(Num::zero()));
    }
    let n = n.to_i64().ok_or("bernoulli: index too large")?;
    Ok(Value::Number(number::bernoulli(n)?))
}

fn f_jacobi(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("jacobi", a, 2)?;
    let y = int(a, 1)?;
    // calc gives 0 for an even or non-positive lower argument.
    if !y.is_positive() || (&y % 2u32).is_zero() {
        return Ok(integer(BigInt::from(0)));
    }
    Ok(Value::Number(number::jacobi(&int(a, 0)?, &y)?))
}

// Numerator
fn f_num(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("num", a, 1)?;
    Ok(Value::Number(Num::from_integer(n(a, 0)?.numer().clone())))
}

// Denominator
fn f_den(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("den", a, 1)?;
    Ok(Value::Number(Num::from_integer(n(a, 0)?.denom().clone())))
}

// π constant
fn f_pi(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("pi", a, 0)?;
    let eps = it.epsilon();
    let value = number::pi_to(&(&eps / Num::from_integer(BigInt::from(1000))));
    Ok(Value::Number(number::round_to_epsilon(&value, &eps)))
}

// e constant
fn f_e(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("e", a, 0)?;
    Ok(Value::Number(number::e()))
}

// Get or set input/output base
/// The number `base()` uses for a mode.
fn mode_number(mode: Mode) -> Num {
    let whole = |n: i64| Num::from_integer(BigInt::from(n));
    match mode {
        Mode::Real => whole(10),
        Mode::Int => whole(-10),
        Mode::Hex => whole(16),
        Mode::Oct => whole(8),
        Mode::Bin => whole(2),
        Mode::Eng => whole(1000),
        Mode::Frac => Num::new(1.into(), 3.into()),
        Mode::Sci => Num::from_integer(BigInt::from(10).pow(20)),
    }
}

/// The mode calc's `base()` selects with `x`.
fn number_mode(name: &str, x: &Num) -> Result<Mode, String> {
    if !x.is_integer() {
        return Ok(Mode::Frac);
    }
    if x.numer() >= &(BigInt::from(1) << 64) || *x == mode_number(Mode::Sci) {
        return Ok(Mode::Sci);
    }
    [
        Mode::Real,
        Mode::Int,
        Mode::Hex,
        Mode::Oct,
        Mode::Bin,
        Mode::Eng,
    ]
    .into_iter()
    .find(|&mode| mode_number(mode) == *x)
    .ok_or_else(|| format!("{name}: unsupported base"))
}

fn f_base(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("base", a, 0, 1)?;
    let old = mode_number(it.cfg.mode);
    if !a.is_empty() {
        it.cfg.mode = number_mode("base", n(a, 0)?)?;
        it.cfg.obase = 10;
    }
    Ok(Value::Number(old))
}

// Exponential
fn f_exp(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("exp", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::exp(n(a, 0)?, &eps)?))
}

// Natural logarithm
fn f_ln(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ln", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::ln(n(a, 0)?, &eps)?))
}

// Log base 10
fn f_log(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("log", a, 1)?;
    if let Value::Number(x) = &a[0] {
        // Powers of ten are exact.
        if x.is_integer() && x >= &Num::one() {
            let digits = x.numer().to_string();
            if digits.trim_end_matches('0') == "1" {
                return Ok(integer(BigInt::from(digits.len() - 1)));
            }
        }
    }
    log_ratio(it, "log", &a[0], &integer(BigInt::from(10)))
}

/// ln(x) / ln(base), complex when either logarithm is. As in calc, both are
/// rounded to eps and the quotient is not.
fn log_ratio(it: &mut Interp, name: &str, x: &Value, base: &Value) -> Result<Value, String> {
    let eps = it.epsilon();
    if let (Some(x), Some(base)) = (power_of_two(x), power_of_two(base)) {
        if base != 0 {
            return Ok(Value::Number(Num::new(x.into(), base.into())));
        }
    }
    let ln = |value: &Value| -> Result<(Num, Num), String> {
        let (re, im) = match value {
            Value::Number(x) => (x.clone(), Num::zero()),
            Value::Complex(re, im) => (re.clone(), im.clone()),
            _ => return Err(format!("{name}: expects a number")),
        };
        if re.is_zero() && im.is_zero() {
            return Err(format!("{name}: logarithm of zero"));
        }
        if im.is_zero() && re.is_positive() {
            return Ok((number::ln(&re, &eps)?, im));
        }
        let two = Num::from_integer(2.into());
        let size = number::ln(&(&re * &re + &im * &im), &(&eps * &two))? / two;
        Ok((size, number::atan2(&im, &re, &eps)?))
    };
    let (a, b) = ln(x)?;
    let (c, d) = ln(base)?;
    let size = &c * &c + &d * &d;
    if size.is_zero() {
        return Err(format!("{name}: base must not be 1"));
    }
    let re = (&a * &c + &b * &d) / &size;
    let im = (&b * &c - &a * &d) / &size;
    Ok(if im.is_zero() {
        Value::Number(re)
    } else {
        Value::Complex(re, im)
    })
}

/// The `n` for which a number is 2^n.
fn power_of_two(value: &Value) -> Option<i64> {
    let Value::Number(x) = value else { return None };
    let bits = |n: &BigInt| {
        let size = n.bits() as i64 - 1;
        (n.is_positive() && n.trailing_zeros() == Some(size as u64)).then_some(size)
    };
    Some(bits(x.numer())? - bits(x.denom())?)
}

// Log base 2
fn f_log2(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("log2", a, 1)?;
    let two = integer(BigInt::from(2));
    log_ratio(it, "log2", &a[0], &two)
}

// Log base n
fn f_logn(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("logn", a, 2)?;
    log_ratio(it, "logn", &a[0], &a[1])
}

// Integer log base 10
fn f_ilog10(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ilog10", a, 1)?;
    if let Value::Complex(re, im) = &a[0] {
        return ilog_complex(re, im, &BigInt::from(10));
    }
    Ok(Value::Number(number::ilog_int(
        n(a, 0)?,
        &BigInt::from(10),
    )?))
}

/// calc takes the larger logarithm of the two parts.
fn ilog_complex(re: &Num, im: &Num, base: &BigInt) -> Result<Value, String> {
    let parts = [re, im].into_iter().filter(|part| !part.is_zero());
    let logs = parts.map(|part| number::ilog_int(part, base));
    let logs = logs.collect::<Result<Vec<Num>, String>>()?;
    let largest = logs.into_iter().max().ok_or("ilog: logarithm of zero")?;
    Ok(Value::Number(largest))
}

// Integer log base 2
fn f_ilog2(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ilog2", a, 1)?;
    if let Value::Complex(re, im) = &a[0] {
        return ilog_complex(re, im, &BigInt::from(2));
    }
    Ok(Value::Number(number::ilog_int(n(a, 0)?, &BigInt::from(2))?))
}

// Integer log base e
fn f_ilog(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("ilog", a, 1, 2)?;
    // One argument, an extension to calc, means base e.
    if a.len() == 1 {
        let eps = it.epsilon();
        return Ok(Value::Number(number::ilog(n(a, 0)?, &eps)?));
    }
    f_ilogn(it, a)
}

// Integer log base n
fn f_ilogn(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ilog", a, 2)?;
    // Only the size of the base counts.
    let base = int(a, 1)?.abs();
    if let Value::Complex(re, im) = &a[0] {
        return ilog_complex(re, im, &base);
    }
    Ok(Value::Number(number::ilog_int(n(a, 0)?, &base)?))
}

// Sine
fn f_sin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sin", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::sin(n(a, 0)?, &eps)?))
}

// Cosine
fn f_cos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cos", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::cos(n(a, 0)?, &eps)?))
}

// Tangent
fn f_tan(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tan", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::tan(n(a, 0)?, &eps)?))
}

// Cotangent
fn f_cot(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cot", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::cot(n(a, 0)?, &eps)?))
}

// Secant
fn f_sec(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sec", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::sec(n(a, 0)?, &eps)?))
}

// Cosecant
fn f_csc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("csc", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::csc(n(a, 0)?, &eps)?))
}

// Inverse sine
fn f_asin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("asin", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::asin(n(a, 0)?, &eps)?))
}

// Inverse cosine
fn f_acos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acos", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acos(n(a, 0)?, &eps)?))
}

// Inverse tangent
fn f_atan(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("atan", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::atan(n(a, 0)?, &eps)?))
}

// Two-argument arctangent
fn f_atan2(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("atan2", a, 2)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::atan2(n(a, 0)?, n(a, 1)?, &eps)?))
}

// Inverse cotangent
fn f_acot(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acot", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acot(n(a, 0)?, &eps)?))
}

// Inverse secant
fn f_asec(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("asec", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::asec(n(a, 0)?, &eps)?))
}

// Inverse cosecant
fn f_acsc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acsc", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acsc(n(a, 0)?, &eps)?))
}

// Hyperbolic sine
fn f_sinh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sinh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::sinh(n(a, 0)?, &eps)?))
}

// Hyperbolic cosine
fn f_cosh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cosh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::cosh(n(a, 0)?, &eps)?))
}

// Hyperbolic tangent
fn f_tanh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tanh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::tanh(n(a, 0)?, &eps)?))
}

// Hyperbolic cotangent
fn f_coth(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("coth", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::coth(n(a, 0)?, &eps)?))
}

// Hyperbolic secant
fn f_sech(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sech", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::sech(n(a, 0)?, &eps)?))
}

// Hyperbolic cosecant
fn f_csch(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("csch", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::csch(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic sine
fn f_asinh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("asinh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::asinh(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic cosine
fn f_acosh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acosh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acosh(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic tangent
fn f_atanh(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("atanh", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::atanh(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic cotangent
fn f_acoth(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acoth", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acoth(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic secant
fn f_asech(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("asech", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::asech(n(a, 0)?, &eps)?))
}

// Inverse hyperbolic cosecant
fn f_acsch(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acsch", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::acsch(n(a, 0)?, &eps)?))
}

// Cosine + sine
fn f_cas(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("cas", a, 1, 2)?;
    let cos = through_eps(it, "cos", a[0].clone(), a.get(1))?;
    let sin = through_eps(it, "sin", a[0].clone(), a.get(1))?;
    it.binary_values(BinOp::Add, cos, sin)
}

// Euler's formula: cis(x) = cos(x) + i*sin(x)
fn f_cis(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cis", a, 1)?;
    let eps = it.epsilon();
    let (real, imag) = number::cis(n(a, 0)?, &eps)?;
    Ok(match imag.is_zero() {
        true => Value::Number(real),
        false => Value::Complex(real, imag),
    })
}

// Complex conjugate
fn f_conj(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("conj", a, 1)?;
    match &a[0] {
        Value::Number(n) => Ok(Value::Number(n.clone())),
        Value::Complex(r, i) => {
            let (real, imag) = number::conj_complex(r, i);
            Ok(Value::Complex(real, imag))
        }
        _ => Err("conj: argument must be a number".to_string()),
    }
}

// Hypot: sqrt(x^2 + y^2)
fn f_hypot(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hypot", a, 2)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::hypot(n(a, 0)?, n(a, 1)?, &eps)?))
}

// Error function
fn f_erf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("erf", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::erf(n(a, 0)?, &eps)?))
}

// Complementary error function
fn f_erfc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("erfc", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::erfc(n(a, 0)?, &eps)?))
}

// Gudermannian function
fn f_gd(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("gd", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(number::gd(n(a, 0)?, &eps)?))
}

// Inverse Gudermannian function
fn f_agd(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("agd", a, 1)?;
    let eps = it.epsilon();
    let (re, im) = number::agd(n(a, 0)?, &eps)?;
    Ok(match im.is_zero() {
        true => Value::Number(re),
        false => Value::Complex(re, im),
    })
}

// Bessel J0
fn f_j0(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("j0", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::bessel_j(0, n(a, 0)?, &eps)?))
}

// Bessel J1
fn f_j1(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("j1", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::bessel_j(1, n(a, 0)?, &eps)?))
}

// Bessel function Y0
fn f_y0(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("y0", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::bessel_y(0, n(a, 0)?, &eps)?))
}

// Bessel function Y1
fn f_y1(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("y1", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::bessel_y(1, n(a, 0)?, &eps)?))
}

// Gamma function
fn f_gamma(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("gamma", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::gamma(n(a, 0)?, &eps)?))
}

// Log-gamma function
fn f_lgamma(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("lgamma", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::lgamma(n(a, 0)?, &eps)?))
}

// Polygamma function
fn f_polygamma(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("polygamma", a, 2)?;
    let order = int(a, 0)?.to_i64().ok_or("polygamma: order out of range")?;
    let eps = it.epsilon();
    Ok(Value::Number(special::polygamma(order, n(a, 1)?, &eps)?))
}

// Riemann zeta function
fn f_zeta(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("zeta", a, 1)?;
    let eps = it.epsilon();
    Ok(Value::Number(special::zeta(n(a, 0)?, &eps)?))
}

/// The generator in use, starting it as `srand(0)` would.
fn calc_rand(it: &mut Interp) -> Result<&mut rand::Generator, String> {
    if it.calc_rand.is_none() {
        it.calc_rand = Some(rand::seeded(&[0], rand::FIRST_RUN)?);
    }
    it.calc_rand
        .as_mut()
        .ok_or_else(|| "rand: no generator".to_string())
}

/// `count` random bits as a number, highest first.
fn random_bits(generator: &mut rand::Generator, count: u64) -> BigInt {
    let mut bits = BigInt::from(0);
    generator.take(count, |part, n| {
        bits = (std::mem::take(&mut bits) << n) | BigInt::from(part)
    });
    bits
}

/// calc's `rand([[min, ] beyond])`.
fn f_rand(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("rand", a, 0, 2)?;
    let (low, beyond) = match a.len() {
        0 => (BigInt::from(0), BigInt::from(1) << 64u32),
        1 => (BigInt::from(0), int(a, 0)?),
        _ => (int(a, 0)?, int(a, 1)?),
    };
    let span = beyond - &low;
    if !span.is_positive() || span.bits() > 1_000_000 {
        return Err("rand: range out of bounds".to_string());
    }
    Ok(integer(low + random_below(calc_rand(it)?, &span)))
}

/// A random number from 0 up to but not including `span`: as many bits as the
/// largest has, until one is in range.
fn random_below(generator: &mut rand::Generator, span: &BigInt) -> BigInt {
    let width = (span - 1u32).bits();
    loop {
        let drawn = random_bits(generator, width);
        if drawn < *span {
            return drawn;
        }
    }
}

/// calc's `random([[min,] beyond])`, from its Blum-Blum-Shub generator.
fn f_random(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("random", a, 0, 2)?;
    let (low, beyond) = match a.len() {
        0 => return Ok(integer(it.blum.bits(64))),
        1 => (BigInt::from(0), int(a, 0)?),
        _ => (int(a, 0)?, int(a, 1)?),
    };
    let span = beyond - &low;
    if !span.is_positive() || span.bits() > MAX_RANDOM_BITS {
        return Err("random: range out of bounds".to_string());
    }
    Ok(integer(low + it.blum.below(&span)))
}

/// More random bits than this at once are refused.
const MAX_RANDOM_BITS: u64 = 1_000_000;

// Random bit
fn f_randbit(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("randbit", a, 0, 1)?;
    // randbit(n) gives n random bits; n <= 0 skips that many and returns -n.
    let count = match a.len() {
        0 => 1,
        _ => int(a, 0)?.to_i64().ok_or("randbit: count too large")?,
    };
    if count.unsigned_abs() > 1_000_000 {
        return Err("randbit: count too large".to_string());
    }
    let size = count.unsigned_abs();
    let bits = random_bits(calc_rand(it)?, size);
    Ok(integer(if count > 0 { bits } else { BigInt::from(size) }))
}
// Set random seed
fn f_seed(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("seed", a, 0, 1)?;
    // Without one, as calc: a value from the clock and the process.
    if a.is_empty() {
        use std::hash::{BuildHasher, Hasher};
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u32(std::process::id());
        return Ok(integer(BigInt::from(hasher.finish())));
    }
    // Any integer seeds it: the low 64 bits are taken.
    let low = int(a, 0)?.magnitude().iter_u64_digits().next().unwrap_or(0);
    it.rng_seed = low;
    // Unlike `srand`, this always gives the same numbers for a seed.
    it.calc_rand = Some(rand::seeded(&[low], rand::FIRST_RUN)?);
    Ok(Value::Number(Num::from_integer(BigInt::from(low as i64))))
}

/// calc's `srand([seed, table or state])`, returning the state before.
fn f_srand(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("srand", a, 0, 1)?;
    let table = |items: &[Value]| {
        let low = |v: &Value| match v {
            Value::Number(n) if n.is_integer() => {
                let modulus = BigInt::from(1) << 64u32;
                let low = ((n.numer() % &modulus) + &modulus) % &modulus;
                low.to_u64().ok_or("srand: value out of range")
            }
            _ => Err("srand: the table holds integers"),
        };
        items.iter().map(low).collect::<Result<Vec<_>, _>>()
    };
    let old = calc_rand(it)?.clone();
    let left = old.left();
    let next = match a.first() {
        None => return Ok(Value::Rand(Box::new(old))),
        Some(Value::Rand(state)) => (**state).clone(),
        Some(Value::List(items)) => rand::Generator::new(&table(items)?, left)?,
        Some(Value::Matrix(m)) => rand::Generator::new(&table(&m.data)?, left)?,
        Some(_) => {
            let seed = int(a, 0)?;
            if seed.is_negative() {
                return Err("srand: negative seeds are reserved".to_string());
            }
            let chunks = seed.magnitude().to_u64_digits();
            // `randint` and `randperm` follow the seed too.
            it.rng_seed = chunks.first().copied().unwrap_or(0);
            rand::seeded(&chunks, left)?
        }
    };
    it.calc_rand = Some(next);
    Ok(Value::Rand(Box::new(old)))
}
/// calc's `srandom([seed or state])`, `srandom(seed, modulus or 1 to 20)` and
/// `srandom(seed, p, q, trials)`, returning the state before.
fn f_srandom(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("srandom", a, 0, 4)?;
    if a.len() == 3 {
        return Err("srandom: takes 0, 1, 2 or 4 arguments".to_string());
    }
    let before = Value::Random(Box::new(it.blum.clone()));
    if let [Value::Random(state)] = a {
        it.blum = (**state).clone();
        return Ok(before);
    }
    if a.is_empty() {
        return Ok(before);
    }
    let limit = BigInt::from(1u64 << 32);
    let seed = int(a, 0)?;
    if !seed.is_zero() && seed < limit {
        return Err("srandom: the seed must be 0 or at least 2^32".to_string());
    }
    let mut next = match a.len() {
        1 if seed.is_zero() => Blum::default(),
        1 => it.blum.clone(),
        2 => {
            let modulus = int(a, 1)?;
            if modulus < limit {
                let at = modulus
                    .to_usize()
                    .filter(|k| (1..=blum::PREDEFINED).contains(k));
                Blum::numbered(at.ok_or("srandom: a small modulus must be from 1 to 20")?)
            } else if &modulus % 4u32 != BigInt::from(1) {
                return Err("srandom: the modulus must be 1 mod 4".to_string());
            } else {
                Blum::with_modulus(modulus.magnitude().clone())
            }
        }
        _ => {
            let trials = int(a, 3)?.to_i64().filter(|t| t.abs() < 1 << 24);
            let trials = trials.ok_or("srandom: too many trials")?;
            // Both primes are 3 mod 4.
            let generator = calc_rand(it)?;
            let mut prime = |from: BigInt| {
                let (skip, three, four) = (BigInt::from(0), BigInt::from(3), BigInt::from(4));
                let random = &mut |span: &BigInt| random_below(generator, span);
                number::nextcand(&from, trials, &skip, &three, &four, random)
            };
            let modulus = prime(int(a, 1)?)? * prime(int(a, 2)?)?;
            Blum::with_modulus(modulus.magnitude().clone())
        }
    };
    if !seed.is_zero() {
        next.reseed(seed.magnitude());
    }
    it.blum = next;
    Ok(before)
}

// Random integer in range
fn f_randint(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("randint", a, 2)?;
    let a_val = int(a, 0)?.to_i64().ok_or("randint: a out of range")?;
    let b_val = int(a, 1)?.to_i64().ok_or("randint: b out of range")?;
    let r = number::randint(a_val, b_val, &mut it.rng_seed)?;
    Ok(Value::Number(Num::from_integer(BigInt::from(r))))
}

// Random permutation
fn f_randperm(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("randperm", a, 1)?;
    let n = int(a, 0)?.to_i64().ok_or("randperm: n out of range")?;
    let perm = number::randperm(n, &mut it.rng_seed)?;
    let result_list: Vec<Value> = perm
        .iter()
        .map(|x| Value::Number(Num::from_integer(x.clone())))
        .collect();
    Ok(Value::List(result_list))
}

// Phase 4.6: Environment & System Functions

fn f_time(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("time", a, 0)?;
    let timestamp = number::time()?;
    Ok(Value::Number(Num::from_integer(BigInt::from(timestamp))))
}

fn f_systime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("systime", a, 0)?;
    Ok(Value::Number(clock::used().1))
}

fn f_ctime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // calc's form, for the time now, ends in a new line.
    if a.is_empty() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        return Ok(Value::Str((clock::date(now)? + "\n").into()));
    }
    argc("ctime", a, 1)?;
    let timestamp = int(a, 0)?.to_i64().ok_or("ctime: timestamp out of range")?;
    let result = clock::date(timestamp)?;
    Ok(Value::Str(result.into()))
}

/// `sleep([seconds])`, returning null as calc.
fn f_sleep(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("sleep", a, 0, 1)?;
    let seconds = match a.len() {
        0 => 1.0,
        _ => n(a, 0)?
            .to_f64()
            .filter(|s| *s <= 1e9)
            .ok_or("sleep: seconds out of range")?,
    };
    number::sleep_fn(seconds)?;
    Ok(Value::Null)
}

fn f_getenv(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("getenv", a, 1)?;
    let name = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("getenv: argument must be a string".to_string()),
    };
    // An unset variable gives null.
    Ok(number::getenv(&name).map_or(Value::Null, Value::text))
}

/// `putenv("name=value")` or `putenv(name, value)`; 0 on success.
fn f_putenv(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("putenv", a, 1, 2)?;
    let (name, value) = match a {
        [_] => str_arg("putenv", a, 0)?
            .split_once('=')
            .ok_or("putenv: expected name=value")?,
        _ => (str_arg("putenv", a, 0)?, str_arg("putenv", a, 1)?),
    };
    if name.is_empty() || name.contains(['=', '\0']) || value.contains('\0') {
        return Ok(integer(BigInt::from(1)));
    }
    number::putenv(name, value)?;
    Ok(integer(BigInt::from(0)))
}

fn f_system(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("system", a, 1)?;
    if !it.allowed.execute {
        return Err("system: not allowed by -m".to_string());
    }
    let cmd = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("system: argument must be a string".to_string()),
    };
    let exit_code = number::system(&cmd)?;
    Ok(Value::Number(Num::from_integer(BigInt::from(exit_code))))
}

fn f_usertime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("usertime", a, 0)?;
    Ok(Value::Number(clock::used().0))
}

// ---- Config/session, REDC & misc (upstream-parity batch B8) ----

// config(name [, value]): read or set a named config item; returns the old value
/// The settings `config("all")` saves and restores.
pub const CONFIG_ITEMS: [&str; 53] = [
    "mode",
    "mode2",
    "display",
    "epsilon",
    "ibase",
    "obase",
    "trace",
    "maxprint",
    "mul2",
    "sq2",
    "pow2",
    "redc2",
    "tilde",
    "tilde_space",
    "fraction_space",
    "complex_space",
    "tab",
    "quomod",
    "quo",
    "mod",
    "sqrt",
    "appr",
    "cfappr",
    "cfsim",
    "outround",
    "round",
    "triground",
    "leadzero",
    "fullzero",
    "maxscan",
    "prompt",
    "more",
    "blkmaxprint",
    "blkverbose",
    "blkbase",
    "blkfmt",
    "resource_debug",
    "lib_debug",
    "calc_debug",
    "user_debug",
    "verbose_quit",
    "ctrl_d",
    "program",
    "basename",
    "windows",
    "cygwin",
    "compile_custom",
    "allow_custom",
    "version",
    "baseb",
    "redecl_warn",
    "dupvar_warn",
    "hz",
];

/// calc's settings kept as plain numbers, with their defaults. `mod`, `quo`,
/// `quomod`, `round`, `appr` and `cfsim` choose how those operations round;
/// the rest are remembered for scripts and otherwise ignored.
const CONFIG_NUMBERS: [(&str, i64); 32] = [
    ("mod", 0),
    ("quo", 2),
    ("quomod", 0),
    ("round", 24),
    ("appr", 24),
    ("cfappr", 0),
    ("cfsim", 8),
    ("sqrt", 24),
    ("triground", 24),
    ("maxprint", 16),
    ("maxscan", 20),
    ("mul2", 28),
    ("sq2", 28),
    ("pow2", 20),
    ("redc2", 25),
    ("tab", 0),
    ("trace", 0),
    ("baseb", 32),
    ("blkmaxprint", 256),
    ("blkverbose", 0),
    ("allow_custom", 0),
    ("compile_custom", 1),
    ("hz", 0),
    ("windows", 0),
    ("cygwin", 0),
    ("verbose_quit", 0),
    ("redecl_warn", 1),
    ("dupvar_warn", 1),
    ("resource_debug", 3),
    ("lib_debug", 3),
    ("calc_debug", 0),
    ("user_debug", 0),
];
const CONFIG_STRINGS: [(&str, &str); 8] = [
    ("basename", "calc"),
    ("blkbase", "hexadecimal"),
    ("blkfmt", "hd_style"),
    ("ctrl_d", "virgin_eof"),
    ("more", ";; "),
    ("prompt", "; "),
    ("program", "calc"),
    ("version", "2.15.1.0"),
];

/// The settings that are on or off.
const CONFIG_FLAGS: [&str; 5] = [
    "tab",
    "blkverbose",
    "verbose_quit",
    "redecl_warn",
    "dupvar_warn",
];

/// Those a program can only read.
const CONFIG_FIXED: [&str; 9] = [
    "program",
    "basename",
    "windows",
    "cygwin",
    "compile_custom",
    "allow_custom",
    "version",
    "baseb",
    "hz",
];

/// calc's names for the values of the settings that take one of a few words;
/// the first of each row is the one it reports.
const CONFIG_WORDS: [(&str, &[&str]); 12] = [
    ("blkbase", &["hexadecimal", "hex", "default"]),
    ("blkbase", &["octal", "oct"]),
    ("blkbase", &["character", "char"]),
    ("blkbase", &["binary", "bin"]),
    ("blkbase", &["raw", "none"]),
    ("blkfmt", &["lines", "line"]),
    ("blkfmt", &["strings", "string", "str"]),
    ("blkfmt", &["od_style", "odstyle", "od"]),
    ("blkfmt", &["hd_style", "hdstyle", "hd", "default"]),
    ("ctrl_d", &["virgin_eof", "virgineof", "virgin", "default"]),
    ("ctrl_d", &["never_eof", "nevereof", "never"]),
    ("ctrl_d", &["empty_eof", "emptyeof", "empty"]),
];

/// Whether a setting is turned on, by a number or one of calc's words.
fn truth(name: &str, value: &Value) -> Result<bool, String> {
    match value {
        Value::Number(x) => Ok(!x.is_zero()),
        Value::Str(s) => match s.as_str() {
            "true" | "t" | "on" | "yes" | "y" | "set" | "1" => Ok(true),
            "false" | "f" | "off" | "no" | "n" | "unset" | "0" => Ok(false),
            _ => Err(format!("config: {name} is on or off")),
        },
        _ => Err(format!("config: {name} is on or off")),
    }
}

/// The value of a numeric setting.
pub fn config_number(it: &Interp, name: &str) -> i64 {
    let preset = CONFIG_NUMBERS.iter().find(|(item, _)| *item == name);
    let preset = preset.map_or(0, |(_, value)| *value);
    *it.debug_levels.get(name).unwrap_or(&preset)
}

/// The rounding mode a setting holds, of which five bits matter.
pub fn config_mode(it: &Interp, name: &str) -> u8 {
    (config_number(it, name) & 31) as u8
}

fn f_config(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("config", a, 1, 2)?;
    let name = str_arg("config", a, 0)?.to_string();
    // As in calc, what is neither a number nor a string sets no flag.
    let flags = [
        "tilde",
        "tilde_space",
        "leadzero",
        "fullzero",
        "fraction_space",
        "complex_space",
    ];
    let ignored = a.len() == 2
        && (flags.contains(&name.as_str()) || CONFIG_FLAGS.contains(&name.as_str()))
        && !matches!(a[1], Value::Number(_) | Value::Str(_));
    let a = if ignored { &a[..1] } else { a };
    // calc's older or other spellings.
    let name = match name.as_str() {
        "all" => return config_all(it, a),
        "maxerr" => "maxscan".to_string(),
        "ctrl-d" => "ctrl_d".to_string(),
        _ => name,
    };
    if a.len() == 2 && CONFIG_FIXED.contains(&name.as_str()) {
        return Err(format!("config: {name} can only be read"));
    }
    let flag = |on: bool| Value::boolean(on);
    let old = match name.as_str() {
        "tilde" => flag(it.cfg.tilde),
        "tilde_space" => flag(it.cfg.tilde_space),
        "leadzero" => flag(it.cfg.leadzero),
        "fullzero" => flag(it.cfg.fullzero),
        "fraction_space" => flag(it.cfg.fraction_space),
        "complex_space" => flag(it.cfg.complex_space),
        "outround" => Value::Number(Num::from_integer(BigInt::from(it.cfg.outround))),
        "mode" => Value::Str(it.cfg.mode.calc_name().to_string().into()),
        "mode2" => Value::Str(
            it.cfg
                .mode2
                .map_or("off", |m| m.calc_name())
                .to_string()
                .into(),
        ),
        "display" => Value::Number(Num::from_integer(BigInt::from(it.cfg.display as i64))),
        "epsilon" => Value::Number(it.cfg.epsilon.clone()),
        "ibase" => Value::Number(Num::from_integer(BigInt::from(it.cfg.ibase as i64))),
        "obase" => Value::Number(Num::from_integer(BigInt::from(it.cfg.obase as i64))),
        _ if CONFIG_NUMBERS.iter().any(|(item, _)| *item == name) => {
            let old = config_number(it, &name);
            if let Some(value) = a.get(1) {
                let value = match CONFIG_FLAGS.contains(&name.as_str()) {
                    true => i64::from(truth(&name, value)?),
                    false => int(a, 1)?.to_i64().ok_or("config: value out of range")?,
                };
                let value = match name.as_str() {
                    // Zero asks for calc's own threshold.
                    "mul2" | "sq2" | "pow2" | "redc2" if value == 0 => {
                        let preset = CONFIG_NUMBERS.iter().find(|(item, _)| *item == name);
                        preset.map_or(0, |(_, value)| *value)
                    }
                    "mul2" | "sq2" if value < 2 => {
                        return Err(format!("config: bad value for {name}"))
                    }
                    "trace" | "resource_debug" | "lib_debug" | "calc_debug" | "user_debug" => value,
                    _ if value < 0 => return Err(format!("config: bad value for {name}")),
                    _ => value,
                };
                if name == "maxprint" {
                    it.cfg.maxprint = usize::try_from(value).unwrap_or(usize::MAX);
                }
                it.debug_levels.insert(name, value);
            }
            return Ok(Value::Number(Num::from_integer(BigInt::from(old))));
        }
        _ if CONFIG_STRINGS.iter().any(|(item, _)| *item == name) => {
            let preset = CONFIG_STRINGS.iter().find(|(item, _)| *item == name);
            let preset = preset.map_or("", |(_, value)| *value);
            let old = it.config_strings.get(&name).map_or(preset, String::as_str);
            let old = Value::Str(old.to_string().into());
            if a.len() == 2 {
                let mut value = str_arg("config", a, 1)?.to_string();
                if CONFIG_WORDS.iter().any(|(item, _)| *item == name) {
                    let row = CONFIG_WORDS
                        .iter()
                        .find(|(item, words)| *item == name && words.contains(&value.as_str()));
                    let (_, words) = row.ok_or_else(|| format!("config: bad value for {name}"))?;
                    value = words[0].to_string();
                }
                it.config_strings.insert(name, value);
            }
            return Ok(old);
        }
        _ => return Err(format!("config: unknown item {}", name)),
    };
    if a.len() == 2 {
        match name.as_str() {
            "mode" => {
                let m = str_arg("config", a, 1)?;
                it.cfg.mode =
                    Mode::parse(m).ok_or_else(|| format!("config: invalid mode {}", m))?;
            }
            "mode2" => {
                let m = str_arg("config", a, 1)?;
                it.cfg.mode2 = match m {
                    "off" => None,
                    _ => Some(Mode::parse(m).ok_or_else(|| format!("config: invalid mode {}", m))?),
                };
            }
            "display" => {
                it.cfg.display = int(a, 1)?
                    .to_usize()
                    .ok_or("config: display out of range")?;
            }
            "epsilon" => {
                let e = n(a, 1)?;
                if e.is_zero() || e.is_negative() {
                    return Err("config: epsilon must be positive".to_string());
                }
                it.cfg.epsilon = e.clone();
            }
            "ibase" => {
                let b = int(a, 1)?.to_u32().ok_or("config: ibase out of range")?;
                if !(2..=36).contains(&b) {
                    return Err("config: ibase must be 2-36".to_string());
                }
                it.cfg.ibase = b;
            }
            "obase" => {
                let b = int(a, 1)?.to_u32().ok_or("config: obase out of range")?;
                if !(2..=36).contains(&b) {
                    return Err("config: obase must be 2-36".to_string());
                }
                it.cfg.obase = b;
            }
            "tilde" | "tilde_space" | "leadzero" | "fullzero" | "fraction_space"
            | "complex_space" => {
                let on = truth(&name, &a[1])?;
                let setting = match name.as_str() {
                    "tilde" => &mut it.cfg.tilde,
                    "tilde_space" => &mut it.cfg.tilde_space,
                    "leadzero" => &mut it.cfg.leadzero,
                    "fraction_space" => &mut it.cfg.fraction_space,
                    "complex_space" => &mut it.cfg.complex_space,
                    _ => &mut it.cfg.fullzero,
                };
                *setting = on;
            }
            "outround" => {
                let mode = int(a, 1)?.to_u32().ok_or("config: outround out of range")?;
                it.cfg.outround = mode;
            }
            _ => unreachable!(),
        }
    }
    Ok(old)
}

/// `config("all")` gives every setting; `config("all", saved)` restores them.
fn config_all(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let mut old = Assoc::new();
    for item in CONFIG_ITEMS {
        let value = f_config(it, &[Value::Str(item.to_string().into())])?;
        old.insert(vec![Atom::Str(item.to_string())], value);
    }
    // The two named sets of calc: the start-up one with these changes.
    if let Some(Value::Str(name)) = a.get(1) {
        let text = |s: &str| Value::Str(s.to_string().into());
        let number = |n: i64| Value::Number(Num::from_integer(n.into()));
        let changes = match name.as_str() {
            "newstd" => vec![("tab", number(1))],
            "oldstd" => vec![
                ("tab", number(1)),
                ("outround", number(2)),
                ("leadzero", number(0)),
                ("prompt", text("> ")),
                ("more", text(">> ")),
            ],
            _ => return Err(format!("config: unknown configuration {name}")),
        };
        it.cfg = crate::config::Config {
            framed: it.cfg.framed,
            ..Default::default()
        };
        it.debug_levels.clear();
        it.config_strings.clear();
        for (item, value) in changes {
            f_config(it, &[text(item), value])?;
        }
    } else if let Some(saved) = a.get(1) {
        let Value::Settings(saved) = saved else {
            return Err("config: \"all\" takes a saved configuration".to_string());
        };
        for item in CONFIG_ITEMS {
            if CONFIG_FIXED.contains(&item) {
                continue;
            }
            if let Some(value) = saved.get(&[Atom::Str(item.to_string())]) {
                f_config(it, &[Value::Str(item.to_string().into()), value.clone()])?;
            }
        }
    }
    Ok(Value::Settings(old))
}

// display([n]): read or set the number of displayed digits; returns the old value
fn f_display(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("display", a, 0, 1)?;
    let old = it.cfg.display as i64;
    match a.first().map(|given| setting(given, 0)) {
        Some(Some(digits)) => it.cfg.display = digits as usize,
        Some(None) => ignored(it, "display")?,
        None => {}
    }
    Ok(integer(BigInt::from(old)))
}

// epsilon([e]): read or set the session epsilon; returns the old value
fn f_epsilon(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("epsilon", a, 0, 1)?;
    let old = it.cfg.epsilon.clone();
    if a.len() == 1 {
        let e = n(a, 0)?;
        if e.is_zero() || e.is_negative() {
            return Err("epsilon: must be positive".to_string());
        }
        it.cfg.epsilon = e.clone();
    }
    Ok(Value::Number(old))
}

// places(x [, base]): digits after the point in x's expansion, -1 if infinite
fn f_places(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("places", a, 1, 2)?;
    let x = n(a, 0)?;
    let base = if a.len() == 2 {
        int(a, 1)?
            .abs()
            .to_u32()
            .ok_or("places: base out of range")?
    } else {
        10
    };
    if base < 2 {
        return Err("places: base must be at least 2".to_string());
    }
    // count k = smallest k with denom | base^k; -1 if none (repeating expansion)
    let mut denom = x.denom().clone();
    let base_big = BigInt::from(base);
    let mut k: i64 = 0;
    loop {
        if denom == BigInt::from(1) {
            return Ok(Value::Number(Num::from_integer(BigInt::from(k))));
        }
        let g = number::gcd_int(&denom, &base_big);
        if g == BigInt::from(1) {
            return Ok(Value::Number(Num::from_integer(BigInt::from(-1))));
        }
        denom /= &g;
        k += 1;
    }
}

// base2([b]): secondary display base — not supported by this renderer
fn f_base2(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("base2", a, 0, 1)?;
    // 0 means off.
    let old = it.cfg.mode2.map_or_else(Num::zero, mode_number);
    if !a.is_empty() {
        let x = n(a, 0)?;
        it.cfg.mode2 = match x.is_zero() {
            true => None,
            false => Some(number_mode("base2", x)?),
        };
    }
    Ok(Value::Number(old))
}

/// `hash(x, ...)`: calc's quick hash of its arguments.
fn f_hash(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("hash", a, 1, 1024)?;
    let unknown = |v: &Value| {
        let pointer = matches!(v, Value::Pointer(_) | Value::Literal(_));
        pointer || matches!(v, Value::Error(_) | Value::Function(..))
    };
    if a.iter().any(unknown) {
        return Err("Hashing unknown value".to_string());
    }
    let h = a.iter().fold(crate::assoc::BASIS, crate::assoc::hash);
    Ok(Value::Number(Num::from_integer(BigInt::from(h))))
}

// scan(): read one line from stdin, split into whitespace tokens (numbers parsed)
fn f_scan(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("scan", a, 0, 1)?;
    let line = it.read_terminal("scan", "")?.unwrap_or_default();
    let vals: Vec<Value> = line
        .split_whitespace()
        .map(|tok| match number::parse_number(tok) {
            Some(v) => Value::Number(v),
            None => Value::Str(tok.to_string().into()),
        })
        .collect();
    Ok(Value::List(vals))
}

// scanf(fmt): read one line from stdin and scan values per the format
fn f_scanf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("scanf", a, 1, 2)?;
    let fmt = str_arg("scanf", a, 0)?.to_string();
    let line = it.read_terminal("scanf", "")?.unwrap_or_default();
    Ok(Value::List(scan_str(&line, &fmt)?))
}

/// The odd modulus of a REDC call, and the powers of two that go with it: `R`
/// modulo `m`, and its inverse. As in calc, `R` is 2 to the number of bits in
/// the 32-bit words that `m` fills.
fn redc_modulus(name: &str, a: &[Value], at: usize) -> Result<(BigInt, BigInt, BigInt), String> {
    let m = int(a, at)?;
    if !m.is_positive() || (&m % BigInt::from(2)).is_zero() {
        return Err(format!("{name}: modulus must be a positive odd integer"));
    }
    let r = (BigInt::one() << (m.bits().div_ceil(32) * 32)).mod_floor(&m);
    let inverse = r.extended_gcd(&m).x.mod_floor(&m);
    Ok((m, r, inverse))
}

// rcin(x, m): convert into REDC form: x*R mod m
fn f_rcin(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcin", a, 2)?;
    let (m, r, _) = redc_modulus("rcin", a, 1)?;
    Ok(integer((int(a, 0)? * r).mod_floor(&m)))
}

// rcout(x, m): convert out of REDC form: x*R^-1 mod m
fn f_rcout(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcout", a, 2)?;
    let (m, _, inverse) = redc_modulus("rcout", a, 1)?;
    Ok(integer((int(a, 0)? * inverse).mod_floor(&m)))
}

// rcpow(x, k, m): x^k within the REDC domain
fn f_rcpow(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcpow", a, 3)?;
    let (m, r, inverse) = redc_modulus("rcpow", a, 2)?;
    let (x, power) = (int(a, 0)?, int(a, 1)?);
    if power.is_negative() {
        return Err("rcpow: negative power".to_string());
    }
    let plain = (x * inverse).mod_floor(&m);
    Ok(integer((plain.modpow(&power, &m) * r).mod_floor(&m)))
}

// rcsq(x, m): x^2 within the REDC domain
fn f_rcsq(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcsq", a, 2)?;
    let (m, _, inverse) = redc_modulus("rcsq", a, 1)?;
    let x = int(a, 0)?;
    Ok(integer((&x * &x * inverse).mod_floor(&m)))
}

// free*(): give up what is kept, which is the Bernoulli numbers alone.
fn f_freebernoulli(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("freebernoulli", a, 0)?;
    number::free_bernoulli();
    Ok(Value::Null)
}
fn f_freeeuler(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("freeeuler", a, 0)?;
    Ok(Value::Null)
}
fn f_freeredc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("freeredc", a, 0)?;
    Ok(Value::Null)
}
fn f_freestatics(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("freestatics", a, 0)?;
    it.free_statics();
    Ok(Value::Null)
}

/// `runtime()`: the processor time used, by the program and by the system.
fn f_runtime(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("runtime", a, 0)?;
    let (own, system) = clock::used();
    Ok(Value::Number(own + system))
}

// links(name): number of hard links to a file
fn f_links(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("links", a, 1)?;
    let path = str_arg("links", a, 0)?;
    let meta = std::fs::metadata(path).map_err(|e| format!("links: {}: {}", path, e))?;
    #[cfg(unix)]
    let nlinks = {
        use std::os::unix::fs::MetadataExt;
        meta.nlink() as i64
    };
    #[cfg(not(unix))]
    let nlinks = {
        let _ = &meta;
        1i64
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(nlinks))))
}

// ltol(a [, eps]): leg-to-leg of a unit right triangle: sqrt(1 - a^2)
fn f_ltol(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("ltol", a, 1, 2)?;
    let x = n(a, 0)?;
    let eps = if a.len() == 2 {
        n(a, 1)?.abs()
    } else {
        it.epsilon()
    };
    let one_minus = Num::one() - &(x * x);
    if one_minus.is_negative() {
        return Err("ltol: |a| must be at most 1".to_string());
    }
    Ok(Value::Number(number::sqrt(&one_minus, &eps)?))
}

// Phase 5.1: Character Classification Functions

fn f_isalnum(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isalnum", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isalnum: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isalnum(&s),
    ))))
}

fn f_isupper(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isupper", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isupper: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isupper(&s),
    ))))
}

fn f_islower(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("islower", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("islower: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::islower(&s),
    ))))
}

fn f_isprint(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isprint", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isprint: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isprint(&s),
    ))))
}

fn f_isgraph(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isgraph", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isgraph: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isgraph(&s),
    ))))
}

fn f_iscntrl(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("iscntrl", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("iscntrl: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::iscntrl(&s),
    ))))
}

fn f_ispunct(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ispunct", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("ispunct: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::ispunct(&s),
    ))))
}

fn f_isxdigit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isxdigit", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isxdigit: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isxdigit(&s),
    ))))
}

fn f_isascii(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isascii", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isascii: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(
        number::isascii(&s),
    ))))
}

fn f_toupper(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("toupper", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("toupper: argument must be a string".to_string()),
    };
    Ok(Value::Str(number::toupper(&s).into()))
}

fn f_tolower(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tolower", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("tolower: argument must be a string".to_string()),
    };
    Ok(Value::Str(number::tolower(&s).into()))
}

fn f_strrev(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strrev", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("strrev: argument must be a string".to_string()),
    };
    Ok(Value::Str(number::strrev(&s).into()))
}

// Phase 5.2: Advanced Modular Arithmetic Functions

fn f_pmod(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("pmod", a, 2, 3)?;
    // With two arguments, an extension to calc: x modulo y in [0, |y|).
    if a.len() == 2 {
        return Ok(Value::Number(number::pmod(n(a, 0)?, n(a, 1)?)?));
    }
    // calc's pmod(x, n, m): x^n mod m.
    let (x, power, m) = (int(a, 0)?, int(a, 1)?, int(a, 2)?);
    if power.is_negative() {
        return Err("pmod: negative power".to_string());
    }
    if m.is_zero() {
        // Nothing to reduce by: the power itself.
        let power = power
            .to_u32()
            .filter(|p| u64::from(*p) * x.bits() < 1 << 28);
        return Ok(integer(x.pow(power.ok_or("pmod: power too large")?)));
    }
    // calc's rules for the sign, as `config("mod")` has them.
    let size = m.abs();
    let residue = x.modpow(&power, &size);
    if residue.is_zero() || size.is_one() {
        return Ok(integer(BigInt::from(0)));
    }
    let mode = config_mode(it, "mod");
    let mut negative = mode & 4 == 0 && m.is_negative();
    negative ^= mode & 1 != 0;
    let other = &size - &residue;
    if mode & 16 != 0 && residue != other {
        negative = residue > other;
    }
    Ok(integer(if negative { -other } else { residue }))
}

fn f_quomod(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("quomod", a, 2)?;
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    let (quotient, remainder) = number::quomod(x, y)?;
    Ok(Value::List(vec![
        Value::Number(quotient),
        Value::Number(remainder),
    ]))
}

fn f_quo(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("quo", a, 2, 3)?;
    if let Value::Complex(re, im) = &a[0] {
        return each_part(it, f_quo, re, im, &a[1..]);
    }
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    // By default the quotient is rounded toward zero; x / 0 gives 0, as calc.
    let mode = mode_arg("quo", a, 2, config_mode(it, "quo"))?;
    Ok(Value::Number(if y.is_zero() {
        Num::zero()
    } else {
        number::appr(x, y, mode) / y
    }))
}

fn f_rem(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rem", a, 2)?;
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    let result = number::rem(x, y)?;
    Ok(Value::Number(result))
}

fn f_hnrmod(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // calc's hnrmod(v, h, n, r): v mod h*2^n+r.
    if a.len() == 4 {
        let (v, h, shift, r) = (int(a, 0)?, int(a, 1)?, int(a, 2)?, int(a, 3)?);
        let shift = shift
            .to_u64()
            .filter(|&s| s > 0 && s <= 1 << 24)
            .ok_or("hnrmod: n out of range")?;
        if !h.is_positive() || r.abs() > BigInt::one() {
            return Err("hnrmod: h must be positive and r -1, 0 or 1".to_string());
        }
        let modulus = (h << shift) + r;
        if modulus.is_zero() {
            return Err("hnrmod: zero modulus".to_string());
        }
        let rem = &v % &modulus;
        return Ok(integer(if rem.is_negative() {
            rem + modulus
        } else {
            rem
        }));
    }
    argc("hnrmod", a, 2)?;
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    let result = number::hnrmod(x, y)?;
    Ok(Value::Number(result))
}

// Phase 5.3: Rational Approximations

/// The optional rounding mode at position `i`; only its five low bits matter.
fn mode_arg(name: &str, a: &[Value], i: usize, default: u8) -> Result<u8, String> {
    if a.len() <= i {
        return Ok(default);
    }
    let mode = int(a, i)?.mod_floor(&BigInt::from(32));
    u8::try_from(mode).map_err(|_| format!("{name}: bad mode"))
}

fn integer(value: BigInt) -> Value {
    Value::Number(Num::from_integer(value))
}

fn f_appr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("appr", a, 1, 3)?;
    let epsilon = if a.len() > 1 && a[1] != Value::Null {
        n(a, 1)?.clone()
    } else {
        it.epsilon()
    };
    let mode = if a.len() > 2 && a[2] != Value::Null {
        // Only the five lowest bits matter.
        let z = int(a, 2)?;
        u8::try_from(z.mod_floor(&BigInt::from(32))).map_err(|_| "appr: bad mode")?
    } else {
        config_mode(it, "appr")
    };
    appr_value(&a[0], &epsilon, mode)
}

/// Apply `appr` to a number, the parts of a complex, or each list element.
fn appr_value(x: &Value, epsilon: &Num, mode: u8) -> Result<Value, String> {
    Ok(match x {
        Value::Number(x) => Value::Number(number::appr(x, epsilon, mode)),
        Value::Complex(re, im) => {
            let re = number::appr(re, epsilon, mode);
            let im = number::appr(im, epsilon, mode);
            if im.is_zero() {
                Value::Number(re)
            } else {
                Value::Complex(re, im)
            }
        }
        Value::List(items) => Value::List(
            items
                .iter()
                .map(|v| appr_value(v, epsilon, mode))
                .collect::<Result<_, _>>()?,
        ),
        Value::Null => Value::Null,
        _ => return Err("not a number".to_string()),
    })
}

/// `cfappr(x [, eps | n [, rnd]])`.
fn f_cfappr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("cfappr", a, 1, 3)?;
    let x = n(a, 0)?;
    let y = match a.len() {
        1 => it.epsilon(),
        _ => n(a, 1)?.clone(),
    };
    let rnd = match a.len() {
        3 => int(a, 2)?
            .mod_floor(&BigInt::from(32))
            .to_i64()
            .unwrap_or(0),
        _ => config_number(it, "cfappr"),
    };
    Ok(Value::Number(number::cfappr(x, &y, rnd)?))
}

fn f_cfsim(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("cfsim", a, 1, 2)?;
    let x = n(a, 0)?;
    let rnd = match a.len() {
        // As in calc, a fraction loses what follows its point.
        2 => n(a, 1)?
            .to_integer()
            .to_i64()
            .ok_or("cfsim: rnd out of range")?,
        _ => config_number(it, "cfsim"),
    };
    Ok(Value::Number(number::cfsim(x, rnd)))
}

fn f_scale(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("scale", a, 2)?;
    let places = int(a, 1)?
        .to_i64()
        .filter(|p| p.unsigned_abs() <= 1 << 24)
        .ok_or("scale: power out of range")?;
    let two = Num::from_integer(BigInt::from(1) << places.unsigned_abs());
    let factor = if places < 0 { two.recip() } else { two };
    match &a[0] {
        Value::Number(x) => Ok(Value::Number(x * factor)),
        Value::Complex(re, im) => Ok(Value::Complex(re * &factor, im * &factor)),
        _ => Err("not a number".to_string()),
    }
}

// Phase 5.4: Matrix Operations

fn f_matdim(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("matdim", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            if rows.is_empty() {
                return Ok(Value::List(vec![
                    Value::Number(Num::from_integer(BigInt::from(0))),
                    Value::Number(Num::from_integer(BigInt::from(0))),
                ]));
            }
            let m = rows.len() as i64;
            let n = match &rows[0] {
                Value::List(row) => row.len() as i64,
                _ => return Err("matdim: matrix rows must be lists".to_string()),
            };
            Ok(Value::List(vec![
                Value::Number(Num::from_integer(BigInt::from(m))),
                Value::Number(Num::from_integer(BigInt::from(n))),
            ]))
        }
        _ => Err("matdim: argument must be a list (matrix)".to_string()),
    }
}

fn f_mattrans(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mattrans", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "mattrans: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("mattrans: matrix rows must be lists".to_string()),
                }
            }
            let transposed = number::mattrans(&matrix)?;
            let result = transposed
                .into_iter()
                .map(|row| Value::List(row.into_iter().map(Value::Number).collect()))
                .collect();
            Ok(Value::List(result))
        }
        _ => Err("mattrans: argument must be a list (matrix)".to_string()),
    }
}

fn f_mattrace(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mattrace", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "mattrace: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("mattrace: matrix rows must be lists".to_string()),
                }
            }
            let trace = number::mattrace(&matrix)?;
            Ok(Value::Number(trace))
        }
        _ => Err("mattrace: argument must be a list (matrix)".to_string()),
    }
}

fn f_det(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("det", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => return Err("det: matrix elements must be numbers".to_string()),
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("det: matrix rows must be lists".to_string()),
                }
            }
            let determinant = number::det(&matrix)?;
            Ok(Value::Number(determinant))
        }
        _ => Err("det: argument must be a list (matrix)".to_string()),
    }
}

fn f_inverse(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if let [Value::Error(10001)] = a {
        return Ok(Value::Number(Num::zero()));
    }
    argc("inverse", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "inverse: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("inverse: matrix rows must be lists".to_string()),
                }
            }
            let inv = number::inverse(&matrix)?;
            let result = inv
                .into_iter()
                .map(|row| Value::List(row.into_iter().map(Value::Number).collect()))
                .collect();
            Ok(Value::List(result))
        }
        Value::Number(x) if !x.is_zero() => Ok(Value::Number(Num::one() / x)),
        Value::Complex(re, im) => {
            let size = re * re + im * im;
            Ok(Value::Complex(re / &size, -im / size))
        }
        Value::Number(_) => Err("inverse: division by zero".to_string()),
        _ => Err("inverse: expects a number or a matrix".to_string()),
    }
}

fn f_matsum(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("matsum", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "matsum: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("matsum: matrix rows must be lists".to_string()),
                }
            }
            let sum = number::matsum(&matrix)?;
            Ok(Value::Number(sum))
        }
        _ => Err("matsum: argument must be a list (matrix)".to_string()),
    }
}

fn f_matmin(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("matmin", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "matmin: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("matmin: matrix rows must be lists".to_string()),
                }
            }
            let min = number::matmin(&matrix)?;
            Ok(Value::Number(min))
        }
        _ => Err("matmin: argument must be a list (matrix)".to_string()),
    }
}

fn f_matmax(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("matmax", a, 1)?;
    match &a[0] {
        Value::List(rows) => {
            let mut matrix: Vec<Vec<Num>> = vec![];
            for row in rows {
                match row {
                    Value::List(cols) => {
                        let mut row_nums = vec![];
                        for col in cols {
                            match col {
                                Value::Number(n) => row_nums.push(n.clone()),
                                _ => {
                                    return Err(
                                        "matmax: matrix elements must be numbers".to_string()
                                    )
                                }
                            }
                        }
                        matrix.push(row_nums);
                    }
                    _ => return Err("matmax: matrix rows must be lists".to_string()),
                }
            }
            let max = number::matmax(&matrix)?;
            Ok(Value::Number(max))
        }
        _ => Err("matmax: argument must be a list (matrix)".to_string()),
    }
}

fn f_matfill(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() != 3 {
        return Err("matfill: expects 3 arguments (rows, cols, value)".to_string());
    }
    let rows = int(a, 0)?.to_i64().ok_or("matfill: rows out of range")?;
    let cols = int(a, 1)?.to_i64().ok_or("matfill: cols out of range")?;
    let val = n(a, 2)?;
    let matrix = number::matfill(rows, cols, val)?;
    let result = matrix
        .into_iter()
        .map(|row| Value::List(row.into_iter().map(Value::Number).collect()))
        .collect();
    Ok(Value::List(result))
}

// Phase 5.5: Hash & Associative Arrays

// Create an associative array from key-value pairs
fn f_assoc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if !a.len().is_multiple_of(2) {
        return Err("assoc: expects even number of arguments (key-value pairs)".to_string());
    }
    let mut map = Assoc::new();
    for pair in a.chunks(2) {
        map.insert(vec![Atom::from_value(&pair[0])?], pair[1].clone());
    }
    Ok(Value::Hash(map))
}

// Get all keys from a hash as a list
fn f_indices(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("indices", a, 1, 2)?;
    if let (Value::Matrix(m), Some(Value::Number(at))) = (&a[0], a.get(1)) {
        let mut at = at.to_integer().to_i64().ok_or("indices: out of range")?;
        if at < 0 || at as usize >= m.data.len() {
            return Ok(Value::Null);
        }
        let mut indices = Vec::new();
        for (low, high) in m.dims.iter().rev() {
            let width = high - low + 1;
            indices.insert(0, integer(BigInt::from(at % width + low)));
            at /= width;
        }
        return Ok(Value::List(indices));
    }
    let Value::Hash(map) = &a[0] else {
        return Err("indices: argument must be a hash".to_string());
    };
    let list = |key: &Vec<Atom>| Value::List(key.iter().map(Atom::value).collect());
    // calc's indices(a, n) gives the indices of the n-th element.
    if a.len() == 2 {
        let at = int(a, 1)?.to_usize().ok_or("indices: out of range")?;
        return Ok(map.keys().nth(at).map_or(Value::Null, list));
    }
    let key = |key: &Vec<Atom>| match key.as_slice() {
        [one] => one.value(),
        _ => list(key),
    };
    Ok(Value::List(map.keys().map(key).collect()))
}

// Insert or update a key-value pair in a hash
fn f_insert(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("insert", a, 3)?;
    let Value::Hash(map) = &a[0] else {
        return Err("insert: first argument must be a hash".to_string());
    };
    let mut new_map = map.clone();
    new_map.insert(vec![Atom::from_value(&a[1])?], a[2].clone());
    Ok(Value::Hash(new_map))
}

// Delete a key from a hash
fn f_delete(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("delete", a, 2)?;
    let Value::Hash(map) = &a[0] else {
        return Err("delete: first argument must be a hash".to_string());
    };
    let mut new_map = map.clone();
    new_map.remove(&[Atom::from_value(&a[1])?]);
    Ok(Value::Hash(new_map))
}

// Count the number of key-value pairs in a hash
fn f_count(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() == 1 {
        // Hash count: count(hash) - counts key-value pairs
        match &a[0] {
            Value::Hash(map) => Ok(Value::Number(Num::from_integer(BigInt::from(
                map.len() as i64
            )))),
            _ => Err("count: argument must be a hash or list".to_string()),
        }
    } else if matches!(a, [_, Value::Str(name)] if it.function(name).is_some()) {
        // calc's: how many elements the function is true for.
        let mut count = 0;
        for item in elements("count", a)? {
            let value = it.call_value(&a[1], &[item])?;
            count += i64::from(it.test_value(&value)?);
        }
        Ok(integer(count.into()))
    } else if a.len() == 2 {
        // List count: count(list, value) - counts occurrences of value
        let items = match &a[0] {
            Value::List(items) => items.clone(),
            _ => return Err("count: first argument must be list".to_string()),
        };
        let search_val = &a[1];

        let count = items.iter().filter(|item| *item == search_val).count();
        Ok(Value::Number(Num::from_integer(BigInt::from(count as i64))))
    } else {
        Err("count: expects 1 or 2 arguments".to_string())
    }
}

// Join all values in a hash with a separator
fn f_join(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // calc's join(x, y, ...) of lists.
    if matches!(a.first(), Some(Value::List(_))) {
        let mut joined = Vec::new();
        for i in 0..a.len() {
            joined.extend(list_arg("join", a, i)?.iter().cloned());
        }
        return Ok(Value::List(joined));
    }
    if a.len() != 2 {
        return Err("join: arguments must be lists".to_string());
    }
    let sep = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("join: separator must be a string".to_string()),
    };
    match &a[0] {
        Value::Hash(map) => {
            let values: Vec<String> = map
                .values()
                .map(|val| match val {
                    Value::Str(s) => s.to_string(),
                    _ => val.render(&crate::config::Config::default()),
                })
                .collect();
            Ok(Value::Str(values.join(&sep).into()))
        }
        _ => Err("join: first argument must be a hash".to_string()),
    }
}

// Phase 6.3: Error & Exception Handling

// Get error count
fn f_errcount(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("errcount", a, 0, 1)?;
    let old = it.error_count;
    if let Some(given) = a.first() {
        // As in calc this ends the line, where `errmax` goes on.
        it.error_count = setting(given, 0).ok_or("errcount: needs a count")?;
    }
    Ok(integer(BigInt::from(old)))
}

/// A whole number from `least` that fits calc's settings.
fn setting(given: &Value, least: i64) -> Option<i64> {
    let Value::Number(n) = given else {
        return None;
    };
    let whole = n.is_integer().then(|| n.to_integer().to_i64()).flatten();
    whole.filter(|n| (least..1 << 31).contains(n))
}

/// Tell of a setting out of range, which leaves the old one.
fn ignored(it: &Interp, name: &str) -> Result<(), String> {
    let message = format!("{name}: value out of range, ignored");
    if !it.console {
        return Err(message);
    }
    eprintln!("{message}");
    Ok(())
}

// Set maximum number of errors before stopping
fn f_errmax(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("errmax", a, 0, 1)?;
    let old = it.error_max;
    match a.first().map(|given| setting(given, -1)) {
        Some(Some(most)) => it.error_max = most,
        Some(None) => ignored(it, "errmax")?,
        None => {}
    }
    Ok(integer(BigInt::from(old)))
}

// Get last error code
fn f_errno(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("errno", a, 0, 1)?;
    // `errno(n)` sets the number and gives the one before.
    let old = it.last_errno;
    if let Some(given) = a.first() {
        it.last_errno = match given {
            Value::Error(code) => *code,
            Value::Null => 0,
            _ => error_code("ERRNO", given, 4)?,
        };
    }
    Ok(integer(BigInt::from(old)))
}

// Get error message for error code
fn f_errsym(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("errsym", a, 1)?;
    if let Value::Error(code) = &a[0] {
        return Ok(Value::Str(errors::name(*code).into()));
    }
    let code = error_code("ERRSYM", &a[0], 4)?;
    Ok(match (&a[0], it.error_messages.get(&code)) {
        (Value::Str(_), _) => integer(BigInt::from(code)),
        // Text given to `newerror(code, text)` for a code of one's own.
        (_, Some(text)) if code < 20000 => Value::Str(text.clone().into()),
        _ => Value::Str(errors::name(code).into()),
    })
}

// Raise an error
fn f_error(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("error", a, 0, 1)?;
    let code = match a.first() {
        None => it.last_errno,
        Some(Value::Error(code)) => *code,
        // Where errors are messages, any text can be raised as one.
        Some(Value::Str(s)) if !it.console && !s.starts_with("E_") => {
            it.raise(1)?;
            return Err(s.to_string());
        }
        Some(given) => error_code("ERROR", given, 4)?,
    };
    // calc's error(0) clears the last error number.
    if code == 0 {
        it.last_errno = 0;
        return Ok(Value::Null);
    }
    it.raise(code)
}

/// The error code that a name or number gives, for the builtin `site`;
/// `fraction` is the last part of the error for a number that is not whole.
fn error_code(site: &str, given: &Value, fraction: u8) -> Result<i64, String> {
    let wrong = |why: u8| format!("E_{site}_{why}");
    match given {
        Value::Str(name) => errors::code(name).ok_or_else(|| wrong(3)),
        Value::Number(n) if !n.is_integer() => Err(wrong(fraction)),
        Value::Number(n) => {
            let code = n.to_integer().to_i64();
            code.filter(|&c| errors::in_range(c))
                .ok_or_else(|| wrong(2))
        }
        _ => Err(wrong(1)),
    }
}

// Register a new error type
fn f_newerror(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("newerror", a, 0, 2)?;
    // calc's message for a missing or empty one.
    let unnamed = [Value::Str("???".to_string().into())];
    let a = match a {
        [] => &unnamed[..],
        [Value::Str(s)] if s.is_empty() => &unnamed[..],
        [Value::Str(_)] => a,
        [_] => &unnamed[..],
        _ => a,
    };
    // calc's form takes only the message and picks the next free code.
    let code = match a.len() {
        // The same message keeps the code it was first given.
        1 => {
            let known = |(c, m): (&i64, &String)| {
                (*c >= 20000 && matches!(&a[0], Value::Str(s) if **s == *m)).then_some(*c)
            };
            let next = it.error_messages.keys().max().map_or(20000, |c| c + 1);
            it.error_messages
                .iter()
                .find_map(known)
                .unwrap_or(next.max(20000))
        }
        _ => int(a, 0)?.to_i64().ok_or("newerror: code out of range")?,
    };
    let msg = match &a[a.len() - 1] {
        Value::Str(s) => s.clone(),
        _ => return Err("newerror: message must be a string".to_string()),
    };
    it.error_messages.insert(code, msg.to_string());
    // calc's one-argument form gives the error value itself, and counts it.
    match a.len() {
        1 => it.raise(code),
        _ => Ok(Value::Number(Num::from_integer(BigInt::from(code)))),
    }
}

// Issue a warning (doesn't count as error)
fn f_warn(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("warn", a, 1)?;
    let msg = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("warn: argument must be a string".to_string()),
    };
    // Print warning to stderr
    eprintln!("warning: {}", msg);
    Ok(Value::Null)
}

// Phase 6.1: File I/O

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};

// Open a file
// ---- File I/O extensions (upstream-parity batch B7) ----

/// Open `path` as calc's `fopen` mode asks (`r`, `w` or `a`, each optionally
/// with `+`; `b` is ignored), creating or truncating as the mode requires.
fn open_with_mode(it: &Interp, name: &str, path: &str, mode: &str) -> Result<FileMode, String> {
    let bad = || format!("{name}: mode must be r, w or a, optionally with + and b");
    let letters: String = mode.chars().filter(|&c| c != 'b').collect();
    let (kind, plus) = match letters.strip_suffix('+') {
        Some(kind) => (kind, true),
        None => (letters.as_str(), false),
    };
    let (read, write) = (plus || kind == "r", plus || kind != "r");
    if (read && !it.allowed.read) || (write && !it.allowed.write) {
        return Err(format!("{name}: opening {path} is not allowed by -m"));
    }
    let mut options = OpenOptions::new();
    match kind {
        "r" => options.read(true).write(plus),
        "w" => options.write(true).create(true).truncate(true),
        "a" => options.append(true).create(true),
        _ => return Err(bad()),
    };
    options
        .open(path)
        .map_err(|e| format!("{name}: cannot open {path}: {e}"))?;
    Ok(FileMode {
        read,
        write,
        append: kind == "a",
    })
}

/// Write at the file's position, or at its end in append mode.
fn write_file(name: &str, it: &mut Interp, fd: i64, bytes: &[u8]) -> Result<(), String> {
    let idx = fd_index(name, it, fd)?;
    if !it.file_modes[idx].write {
        return Err(format!("{name}: file is not open for writing"));
    }
    let (path, pos) = it.open_files[idx].clone();
    let target = if it.file_modes[idx].append {
        SeekFrom::End(0)
    } else {
        SeekFrom::Start(pos)
    };
    let end = OpenOptions::new()
        .write(true)
        .open(&path)
        .and_then(|mut file| {
            file.seek(target)?;
            file.write_all(bytes)?;
            file.stream_position()
        })
        .map_err(|e| format!("{name}: cannot write to {path}: {e}"))?;
    it.pushed.remove(&idx);
    it.open_files[idx].1 = end;
    Ok(())
}

// Validate fd and return its open_files index.
/// A file argument: a file value, or its descriptor number.
fn fd_arg(name: &str, a: &[Value]) -> Result<i64, String> {
    match a.first() {
        Some(Value::File(fd)) => Ok(*fd),
        _ => int(a, 0)?
            .to_i64()
            .ok_or_else(|| format!("{name}: fd out of range")),
    }
}

fn fd_index(name: &str, it: &Interp, fd: i64) -> Result<usize, String> {
    if fd < 3 || fd >= it.next_fd {
        return Err(format!("{}: invalid file descriptor", name));
    }
    let idx = (fd - 3) as usize;
    if it.open_files.get(idx).is_none_or(|f| f.0.is_empty()) {
        return Err(format!("{}: file not open", name));
    }
    Ok(idx)
}

// ferror(fd): 1 if the descriptor's file is in an error state (unreadable), else 0
fn f_ferror(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ferror", a, 1)?;
    if it.wants_errors() && !matches!(a[0], Value::File(_)) {
        return Err("E_FERROR_1".to_string());
    }
    let fd = fd_arg("ferror", a)?;
    let ok = match fd_index("ferror", it, fd) {
        Ok(idx) => std::fs::metadata(&it.open_files[idx].0).is_ok(),
        // The three standard streams are always in order.
        Err(_) => (0..3).contains(&fd),
    };
    Ok(Value::boolean(!ok))
}

// fgetstr(fd): next line without the newline, advancing the position
fn f_fputstr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let mut args = a.to_vec();
    for value in args.iter_mut().skip(1) {
        match value {
            Value::Str(s) => s.push('\0'),
            _ => return Err("fputstr: expects strings".to_string()),
        }
    }
    f_fputs(it, &args)
}

fn f_fgetstr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // A string ends at a NUL, which fputstr writes, or at end of file.
    read_until("fgetstr", it, a, 0, false)
}

/// Whether the port takes this many arguments where calc does not.
pub fn accepts(name: &str, count: usize) -> bool {
    match name {
        "scan" | "pop" => count == 0,
        "scanf" | "ungetc" | "d2dm" | "d2dms" | "g2gm" | "g2gms" | "h2hm" | "h2hms" | "lfactor"
        | "ilog" | "matmin" | "matmax" | "fcnt" | "indices" | "seed" | "ctime" => count == 1,
        "quomod" | "hnrmod" | "newerror" | "pmod" | "substr" => count == 2,
        _ => false,
    }
}

/// Take octets from an open file or standard input as far as `each` says.
fn take_octets(
    name: &str,
    it: &mut Interp,
    fd: i64,
    mut each: impl FnMut(u8) -> Octet,
) -> Result<Vec<u8>, String> {
    if fd == 0 {
        return it.take_typed(name, each);
    }
    let idx = fd_index(name, it, fd)?;
    let mut taken = Vec::new();
    for octet in reader(name, it, idx)?.bytes() {
        let octet = octet.map_err(|e| format!("{name}: {e}"))?;
        match each(octet) {
            Octet::More => taken.push(octet),
            Octet::Last => {
                taken.push(octet);
                break;
            }
            Octet::Before => break,
        }
    }
    if !taken.is_empty() {
        it.advance(idx, taken.len());
    }
    Ok(taken)
}

/// What comes next in an open file: first what `ungetc` put back.
fn reader(name: &str, it: &Interp, idx: usize) -> Result<impl std::io::BufRead, String> {
    let (path, at) = &it.open_files[idx];
    let back = it.pushed_back(idx).to_vec();
    let mut file = File::open(path).map_err(|e| format!("{name}: cannot read {path}: {e}"))?;
    file.seek(SeekFrom::Start(at + back.len() as u64))
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(std::io::Cursor::new(back).chain(std::io::BufReader::new(file)))
}

/// The octets of the file `a[0]` up to `end`, which is kept if asked for;
/// null at the end of the file.
fn read_until(
    name: &str,
    it: &mut Interp,
    a: &[Value],
    end: u8,
    keep: bool,
) -> Result<Value, String> {
    argc(name, a, 1)?;
    let fd = fd_arg(name, a)?;
    let mut text = take_octets(name, it, fd, |octet| match octet == end {
        true => Octet::Last,
        false => Octet::More,
    })?;
    if text.is_empty() {
        return Ok(Value::Null);
    }
    if !keep && text.last() == Some(&end) {
        text.pop();
    }
    Ok(Value::text(String::from_utf8_lossy(&text)))
}

fn f_fgetline(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    read_until("fgetline", it, a, b'\n', false)
}

// fgetfield(fd): next whitespace-delimited token, advancing the position
fn f_fgetfield(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fgetfield", a, 1)?;
    let fd = fd_arg("fgetfield", a)?;
    let mut begun = false;
    let field = take_octets("fgetfield", it, fd, |octet| {
        let blank = octet.is_ascii_whitespace();
        match blank && begun {
            true => Octet::Before,
            false => {
                begun |= !blank;
                Octet::More
            }
        }
    })?;
    if !begun {
        return Ok(Value::Null);
    }
    Ok(Value::text(
        String::from_utf8_lossy(&field).trim_ascii_start(),
    ))
}

// fgetfile(fd): everything from the current position to EOF
fn f_fgetfile(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fgetfile", a, 1)?;
    let fd = fd_arg("fgetfile", a)?;
    let rest = take_octets("fgetfile", it, fd, |_| Octet::More)?;
    if rest.is_empty() {
        return Ok(Value::Null);
    }
    Ok(Value::text(String::from_utf8_lossy(&rest)))
}

// fpathopen(name, mode [, searchpath]): open name, searching a ':'-separated
// path list (argument, else CALCPATH) when name is relative and absent
fn f_fpathopen(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("fpathopen", a, 2, 3)?;
    let name = str_arg("fpathopen", a, 0)?.to_string();
    let mode = str_arg("fpathopen", a, 1)?.to_string();
    let mut candidate = name.clone();
    if !std::path::Path::new(&name).exists() && !name.starts_with('/') {
        let search = if a.len() == 3 {
            str_arg("fpathopen", a, 2)?.to_string()
        } else {
            std::env::var("CALCPATH").unwrap_or_default()
        };
        for dir in search.split(':').filter(|d| !d.is_empty()) {
            let joined = format!("{}/{}", dir, name);
            if std::path::Path::new(&joined).exists() {
                candidate = joined;
                break;
            }
        }
    }
    f_fopen(it, &[Value::Str(candidate.into()), Value::Str(mode.into())])
}

// freopen(fd, mode [, name]): reuse a descriptor for a (new) file
fn f_freopen(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("freopen", a, 2, 3)?;
    let fd = fd_arg("freopen", a)?;
    let idx = fd_index("freopen", it, fd)?;
    let mode = str_arg("freopen", a, 1)?.to_string();
    let name = if a.len() == 3 {
        str_arg("freopen", a, 2)?.to_string()
    } else {
        it.open_files[idx].0.clone()
    };
    it.file_modes[idx] = open_with_mode(it, "freopen", &name, &mode)?;
    it.open_files[idx] = (name, 0);
    // As in calc, success gives nothing.
    Ok(Value::Null)
}

// files([fd]): list of open descriptors, or the filename of one descriptor
fn f_files(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("files", a, 0, 1)?;
    // The number of files that calc can have open.
    if a.is_empty() {
        return Ok(integer(BigInt::from(20)));
    }
    let fd = fd_arg("files", a)?;
    // Any file that has been opened, though it may be closed by now.
    Ok(match (0..it.next_fd).contains(&fd) {
        true => Value::File(fd),
        false => Value::Null,
    })
}

// isatty(fd): 1 if the descriptor is a terminal (only possible for std fds)
fn f_isatty(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isatty", a, 1)?;
    // Anything that is not a file is not a terminal.
    let fd = fd_arg("isatty", a).unwrap_or(-1);
    use std::io::IsTerminal;
    let tty = match fd {
        0 => std::io::stdin().is_terminal(),
        1 => std::io::stdout().is_terminal(),
        2 => std::io::stderr().is_terminal(),
        _ => false, // our descriptors are always regular files
    };
    Ok(Value::boolean(tty))
}

// ungetc(fd): push the last-read byte back (moves the position back one)
fn f_ungetc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("ungetc", a, 1, 2)?;
    let fd = fd_arg("ungetc", a)?;
    let idx = fd_index("ungetc", it, fd)?;
    // The port's own: without a character the last one read is put back.
    let octet = a.get(1).map(|v| octet_of("UNGETC", v)).transpose()?;
    // As in calc, not before anything has been read.
    let at = it.open_files[idx].1;
    if at == 0 {
        return Err("E_UNGETC_3".to_string());
    }
    if let Some(octet) = octet {
        let mut back = vec![octet];
        back.extend(it.pushed_back(idx));
        it.pushed.insert(idx, (at - 1, back));
    }
    it.open_files[idx].1 = at - 1;
    Ok(Value::Null)
}

/// The first octet of a string, or the last of a whole number.
fn octet_of(site: &str, given: &Value) -> Result<u8, String> {
    match given {
        Value::Str(text) => Ok(text.bytes().next().unwrap_or(0)),
        Value::Number(n) if n.is_integer() => {
            let last = n.numer().magnitude() % 256u32;
            Ok(last.to_u8().unwrap_or(0))
        }
        _ => Err(format!("E_{site}_2")),
    }
}

/// Whether `-m` lets a builtin change files.
fn may_write(it: &Interp, name: &str) -> Result<(), String> {
    match it.allowed.write {
        true => Ok(()),
        false => Err(format!("{name}: not allowed by -m")),
    }
}

// cp(src, dst): copy a file, returns bytes copied
fn f_cp(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    may_write(it, "cp")?;
    argc("cp", a, 2)?;
    let src = str_arg("cp", a, 0)?;
    let dst = str_arg("cp", a, 1)?;
    let bytes = std::fs::copy(src, dst).map_err(|e| format!("cp: cannot copy {}: {}", src, e))?;
    Ok(Value::Number(Num::from_integer(BigInt::from(bytes))))
}

fn f_fopen(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fopen", a, 2)?;
    let filename = str_arg("fopen", a, 0)?.to_string();
    let mode = open_with_mode(it, "fopen", &filename, str_arg("fopen", a, 1)?)?;

    let fd = it.next_fd;
    it.open_files.push((filename, 0)); // path, position
    it.file_modes.push(mode);
    it.next_fd += 1;

    Ok(Value::File(fd))
}

// Close a file
fn f_fclose(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fclose", a, 1)?;
    let fd = fd_arg("fclose", a)?;

    if fd < 3 || fd as usize >= it.next_fd as usize || fd as usize - 3 >= it.open_files.len() {
        return Err("fclose: invalid file descriptor".to_string());
    }

    // Remove from open files
    let idx = (fd - 3) as usize;
    // Keep the slot, so that other descriptors still name the same files.
    it.open_files[idx] = (String::new(), 0);

    Ok(Value::Null)
}

// Read a line from a file
fn f_fgets(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    read_until("fgets", it, a, b'\n', true)
}

// Read a character from a file
fn f_fgetc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fgetc", a, 1)?;
    let fd = fd_arg("fgetc", a)?;
    let octet = take_octets("fgetc", it, fd, |_| Octet::Last)?;
    Ok(match octet[..] {
        [octet] => Value::text(char::from(octet).to_string()),
        _ => Value::Null,
    })
}

// Write string to a file
fn f_fputs(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() < 2 {
        return Err("fputs: expects a file and at least one string".to_string());
    }
    let fd = fd_arg("fputs", a)?;
    let mut text = String::new();
    for i in 1..a.len() {
        text.push_str(str_arg("fputs", a, i)?);
    }
    write_file("fputs", it, fd, text.as_bytes())?;
    Ok(Value::Null)
}

// Write character to a file
fn f_fputc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fputc", a, 2)?;
    let fd = fd_arg("fputc", a)?;
    let byte = match &a[1] {
        Value::Null => 0,
        given => octet_of("FPUTC", given)?,
    };
    write_file("fputc", it, fd, &[byte])?;
    Ok(Value::Null)
}

// Seek to position in file
fn f_seek(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("seek", a, 2)?;
    let fd = fd_arg("seek", a)?;
    let offset = int(a, 1)?.to_i64().ok_or("seek: offset out of range")?;

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("seek: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("seek: file not open".to_string());
    }

    if offset < 0 {
        return Err("seek: offset cannot be negative".to_string());
    }

    it.open_files[idx].1 = offset as u64;
    Ok(Value::Number(Num::from_integer(BigInt::from(offset))))
}

// Get current position in file
fn f_tell(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tell", a, 1)?;
    let fd = fd_arg("tell", a)?;

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("tell: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("tell: file not open".to_string());
    }

    let pos = it.open_files[idx].1;
    Ok(Value::Number(Num::from_integer(BigInt::from(pos as i64))))
}

// Check end-of-file
fn f_eof(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("eof", a, 1)?;
    let fd = fd_arg("eof", a)?;

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("eof: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("eof: file not open".to_string());
    }

    let (path, pos) = &it.open_files[idx];

    let metadata =
        std::fs::metadata(path).map_err(|e| format!("eof: cannot stat {}: {}", path, e))?;

    let at_eof = *pos >= metadata.len();
    Ok(Value::Number(Num::from_integer(BigInt::from(if at_eof {
        1
    } else {
        0
    }))))
}

// Remove (delete) a file
// calc's rm(["-f",] name, ...)
fn f_rm(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    may_write(it, "rm")?;
    let force = matches!(a.first(), Some(Value::Str(s)) if s == "-f");
    let names = &a[usize::from(force)..];
    if names.is_empty() {
        return Err("rm: expected a file name".to_string());
    }
    for name in names {
        let Value::Str(name) = name else {
            return Err("rm: filename must be a string".to_string());
        };
        match std::fs::remove_file(name) {
            Err(e) if !(force && e.kind() == std::io::ErrorKind::NotFound) => {
                return Err(format!("rm: cannot delete {name}: {e}"));
            }
            _ => {}
        }
    }
    Ok(Value::Null)
}

fn f_remove(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    may_write(it, "remove")?;
    argc("remove", a, 1)?;
    let filename = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("remove: filename must be a string".to_string()),
    };

    std::fs::remove_file(&filename)
        .map_err(|e| format!("remove: cannot delete {}: {}", filename, e))?;

    Ok(Value::Number(Num::zero()))
}

// Rename a file
fn f_rename(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    may_write(it, "rename")?;
    argc("rename", a, 2)?;
    let old_name = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("rename: old name must be a string".to_string()),
    };
    let new_name = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("rename: new name must be a string".to_string()),
    };

    std::fs::rename(&old_name, &new_name)
        .map_err(|e| format!("rename: cannot rename {} to {}: {}", old_name, new_name, e))?;

    Ok(Value::Number(Num::zero()))
}

// Flush a file: writes go straight to it, so nothing is waiting.
fn f_fflush(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() > 1 {
        for file in a {
            f_fflush(it, std::slice::from_ref(file))?;
        }
        return Ok(Value::Null);
    }
    if a.is_empty() {
        return Ok(Value::Null);
    }
    let fd = fd_arg("fflush", a)?;

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("fflush: invalid file descriptor".to_string());
    }

    Ok(Value::Null)
}

// Rewind file to beginning
fn f_rewind(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Without arguments every open file, and otherwise each one given.
    if a.is_empty() {
        it.pushed.clear();
        for file in &mut it.open_files {
            file.1 = 0;
        }
        return Ok(Value::Null);
    }
    if a.len() > 1 {
        for file in a {
            f_rewind(it, std::slice::from_ref(file))?;
        }
        return Ok(Value::Null);
    }
    let fd = fd_arg("rewind", a)?;

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("rewind: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("rewind: file not open".to_string());
    }

    it.pushed.remove(&idx);
    it.open_files[idx].1 = 0; // Reset position to 0
    Ok(Value::Null)
}

// Get file descriptor number (just returns the fd itself)
fn f_fileno(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fileno", a, 1)?;
    let fd = int(a, 0)?;
    Ok(Value::Number(Num::from_integer(fd)))
}

// Read bytes from file
fn f_fread(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fread", a, 2)?;
    let fd = fd_arg("fread", a)?;
    let size = int(a, 1)?.to_usize().ok_or("fread: size out of range")?;

    let idx = fd_index("fread", it, fd)?;
    let mut data = Vec::new();
    reader("fread", it, idx)?
        .take(size as u64)
        .read_to_end(&mut data)
        .map_err(|e| format!("fread: {e}"))?;
    it.advance(idx, data.len());
    Ok(Value::text(String::from_utf8_lossy(&data)))
}

// Write bytes to file
fn f_fwrite(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fwrite", a, 2)?;
    let fd = fd_arg("fwrite", a)?;
    let data = str_arg("fwrite", a, 1)?.to_string();
    write_file("fwrite", it, fd, data.as_bytes())?;
    Ok(Value::Number(Num::from_integer(BigInt::from(
        data.len() as i64
    ))))
}

// Seek with whence parameter (0=SEEK_SET, 1=SEEK_CUR, 2=SEEK_END)
fn f_fseek(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("fseek", a, 2, 3)?;
    let fd = fd_arg("fseek", a)?;
    let offset = int(a, 1)?.to_i64().ok_or("fseek: offset out of range")?;
    let whence = match a.len() {
        3 => int(a, 2)?.to_i64().ok_or("fseek: whence out of range")?,
        _ => 0,
    };

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("fseek: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("fseek: file not open".to_string());
    }

    let (path, _) = &it.open_files[idx];
    let _file = File::open(path).map_err(|e| format!("fseek: cannot open {}: {}", path, e))?;

    let new_pos = match whence {
        0 => {
            // SEEK_SET
            if offset < 0 {
                return Err("fseek: offset cannot be negative with SEEK_SET".to_string());
            }
            offset as u64
        }
        1 => {
            // SEEK_CUR
            let current = it.open_files[idx].1 as i64;
            let new = current + offset;
            if new < 0 {
                return Err("fseek: resulting position would be negative".to_string());
            }
            new as u64
        }
        2 => {
            // SEEK_END
            let metadata = std::fs::metadata(path)
                .map_err(|e| format!("fseek: cannot stat {}: {}", path, e))?;
            let end = metadata.len() as i64;
            let new = end + offset;
            if new < 0 {
                return Err("fseek: resulting position would be negative".to_string());
            }
            new as u64
        }
        _ => {
            return Err("E_FSEEK_2".to_string());
        }
    };

    it.pushed.remove(&idx);
    it.open_files[idx].1 = new_pos;
    Ok(Value::Null)
}

// Write formatted text to a file.
fn f_fprintf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() < 2 {
        return Err("fprintf: expects at least 2 arguments (fd, format, ...)".to_string());
    }

    let fd = fd_arg("fprintf", a)?;
    let output = format_args_of("fprintf", it, &a[1..])?;

    // 1 and 2 are standard output and standard error.
    match fd {
        1 => it.emit(&output),
        2 => eprint!("{output}"),
        _ => write_file("fprintf", it, fd, output.as_bytes())?,
    }

    // As in calc, writing gives nothing.
    Ok(Value::Null)
}

// Read formatted data from file (simplified scanf)
fn f_fscan(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fscan", a, 2)?;
    let fd = fd_arg("fscan", a)?;
    let fmt = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("fscan: format must be a string".to_string()),
    };

    if fd < 3 || (fd as usize) >= it.next_fd as usize {
        return Err("fscan: invalid file descriptor".to_string());
    }

    let idx = (fd - 3) as usize;
    if idx >= it.open_files.len() {
        return Err("fscan: file not open".to_string());
    }

    let (path, pos) = it.open_files[idx].clone();
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("fscan: cannot read {}: {}", path, e))?;

    // Skip to current position
    let remaining = if (pos as usize) < content.len() {
        &content[(pos as usize)..]
    } else {
        ""
    };

    let mut results = Vec::new();
    let mut input_idx = 0;
    let mut fmt_idx = 0;
    let fmt_bytes = fmt.as_bytes();
    let remaining_bytes = remaining.as_bytes();

    while fmt_idx < fmt_bytes.len() && input_idx < remaining_bytes.len() {
        if fmt_bytes[fmt_idx] == b'%' && fmt_idx + 1 < fmt_bytes.len() {
            fmt_idx += 1;
            let spec = fmt_bytes[fmt_idx] as char;

            // Skip whitespace in input
            while input_idx < remaining_bytes.len()
                && (remaining_bytes[input_idx] as char).is_whitespace()
            {
                input_idx += 1;
            }

            match spec {
                'd' | 'i' => {
                    // Read integer
                    let start = input_idx;
                    if input_idx < remaining_bytes.len() && (remaining_bytes[input_idx] as char) == '-' {
                        input_idx += 1;
                    }
                    while input_idx < remaining_bytes.len() && (remaining_bytes[input_idx] as char).is_ascii_digit() {
                        input_idx += 1;
                    }
                    if input_idx > start {
                        let num_str = String::from_utf8_lossy(&remaining_bytes[start..input_idx]);
                        if let Ok(n) = num_str.parse::<i64>() {
                            results.push(Value::Number(Num::from_integer(BigInt::from(n))));
                        }
                    }
                }
                'x' => {
                    // Read hex integer
                    let start = input_idx;
                    while input_idx < remaining_bytes.len() && (remaining_bytes[input_idx] as char).is_ascii_hexdigit() {
                        input_idx += 1;
                    }
                    if input_idx > start {
                        let num_str = String::from_utf8_lossy(&remaining_bytes[start..input_idx]);
                        if let Ok(n) = i64::from_str_radix(&num_str, 16) {
                            results.push(Value::Number(Num::from_integer(BigInt::from(n))));
                        }
                    }
                }
                'o' => {
                    // Read octal integer
                    let start = input_idx;
                    while input_idx < remaining_bytes.len() && (remaining_bytes[input_idx] as char).is_ascii_digit() && remaining_bytes[input_idx] < b'8' {
                        input_idx += 1;
                    }
                    if input_idx > start {
                        let num_str = String::from_utf8_lossy(&remaining_bytes[start..input_idx]);
                        if let Ok(n) = i64::from_str_radix(&num_str, 8) {
                            results.push(Value::Number(Num::from_integer(BigInt::from(n))));
                        }
                    }
                }
                'f' => {
                    // Read float
                    let start = input_idx;
                    if input_idx < remaining_bytes.len() && (remaining_bytes[input_idx] as char) == '-' {
                        input_idx += 1;
                    }
                    while input_idx < remaining_bytes.len() && ((remaining_bytes[input_idx] as char).is_ascii_digit() || (remaining_bytes[input_idx] as char) == '.') {
                        input_idx += 1;
                    }
                    if input_idx > start {
                        let num_str = String::from_utf8_lossy(&remaining_bytes[start..input_idx]);
                        if let Ok(n) = num_str.parse::<f64>() {
                            if let Some(num) = Num::from_float(n) {
                                results.push(Value::Number(num));
                            }
                        }
                    }
                }
                's' => {
                    // Read string (until whitespace)
                    let start = input_idx;
                    while input_idx < remaining_bytes.len() && !(remaining_bytes[input_idx] as char).is_whitespace() {
                        input_idx += 1;
                    }
                    if input_idx > start {
                        let str_val = String::from_utf8_lossy(&remaining_bytes[start..input_idx]).to_string();
                        results.push(Value::Str(str_val.into()));
                    }
                }
                'c'
                    // Read single character
                    if input_idx < remaining_bytes.len() => {
                        let ch = (remaining_bytes[input_idx] as char).to_string();
                        results.push(Value::Str(ch.into()));
                        input_idx += 1;
                    }
                _ => {}
            }
            fmt_idx += 1;
        } else if (fmt_bytes[fmt_idx] as char).is_whitespace() {
            // Skip whitespace in format string
            while input_idx < remaining_bytes.len()
                && (remaining_bytes[input_idx] as char).is_whitespace()
            {
                input_idx += 1;
            }
            while fmt_idx < fmt_bytes.len() && (fmt_bytes[fmt_idx] as char).is_whitespace() {
                fmt_idx += 1;
            }
        } else {
            // Match literal character
            if remaining_bytes[input_idx] as char == fmt_bytes[fmt_idx] as char {
                input_idx += 1;
            }
            fmt_idx += 1;
        }
    }

    // Update file position
    it.open_files[idx].1 = pos + input_idx as u64;

    // Return results as list
    Ok(Value::List(results))
}

// Formatted read with arguments (reads multiple values according to format string)
fn f_fscanf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() < 2 {
        return Err("fscanf: expects at least 2 arguments (fd, format, ...)".to_string());
    }

    // First call fscan to get the parsed values
    let fscan_result = f_fscan(it, &[a[0].clone(), a[1].clone()])?;

    // If there are additional arguments, we can assign the results to them
    // For now, just return the list from fscan
    Ok(fscan_result)
}

// Additional File I/O functions (Phase 6.1 final - file system operations)

// Get file size in bytes
fn f_fsize(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("fsize", a, 1)?;
    let filename = match &a[0] {
        Value::Str(s) => s.clone(),
        Value::File(fd) => it.open_files[fd_index("fsize", it, *fd)?].0.clone().into(),
        _ => return Err("fsize: filename must be a string".to_string()),
    };

    match std::fs::metadata(&filename) {
        Ok(metadata) => Ok(Value::Number(Num::from_integer(BigInt::from(
            metadata.len() as i64,
        )))),
        Err(e) => Err(format!("fsize: cannot stat {}: {}", filename, e)),
    }
}

// Check if file exists
fn f_exists(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("exists", a, 1)?;
    let filename = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("exists: filename must be a string".to_string()),
    };

    let exists = std::path::Path::new(&filename).exists();
    Ok(Value::Number(Num::from_integer(BigInt::from(if exists {
        1
    } else {
        0
    }))))
}

// Check if path is a directory
fn f_isdir(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isdir", a, 1)?;
    let path = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("isdir: path must be a string".to_string()),
    };

    match std::fs::metadata(&path) {
        Ok(metadata) => Ok(Value::Number(Num::from_integer(BigInt::from(
            if metadata.is_dir() { 1 } else { 0 },
        )))),
        Err(_) => Ok(Value::Number(Num::zero())), // Path doesn't exist or can't be read
    }
}

// Create directory
fn f_mkdir(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    may_write(it, "mkdir")?;
    argc("mkdir", a, 1)?;
    let path = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("mkdir: path must be a string".to_string()),
    };

    match std::fs::create_dir(&path) {
        Ok(_) => Ok(Value::Number(Num::zero())),
        Err(e) => {
            // Return 0 on success, negative on error (for compatibility)
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                // Directory already exists, return success
                Ok(Value::Number(Num::zero()))
            } else {
                Err(format!("mkdir: cannot create directory {}: {}", path, e))
            }
        }
    }
}

// Phase 6.2: Memory & Stack Management

/// An argument that may be left out or blank.
fn size_arg(name: &str, a: &[Value], at: usize, preset: usize) -> Result<usize, String> {
    match a.get(at) {
        None | Some(Value::Null) => Ok(preset),
        _ => int(a, at)?
            .to_usize()
            .ok_or_else(|| format!("{name}: size out of range")),
    }
}

fn named_block(it: &Interp, key: &Value) -> Option<Block> {
    let found = match key {
        Value::Str(name) => {
            let named = |b: &&Block| b.named.as_ref().is_some_and(|n| *n.1 == ***name);
            it.named_blocks.iter().find(named)
        }
        Value::Number(n) if n.is_integer() => it.named_blocks.get(n.numer().to_usize()?),
        _ => None,
    };
    found.cloned()
}

/// `blk([len[, chunk]])` and `blk(name or block[, len[, chunk]])`.
fn f_blk(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("blk", a, 0, 3)?;
    let block = match a.first() {
        Some(Value::Block(b)) => (**b).clone(),
        Some(Value::Str(name)) => match named_block(it, &a[0]) {
            Some(b) => b,
            None => {
                let id = it.named_blocks.len();
                let len = size_arg("blk", a, 1, 0)?;
                let chunk = size_arg("blk", a, 2, block::DEFAULT_CHUNK)?;
                let b = Block::new(len, chunk, Some((id, name.as_str().into())))?;
                it.named_blocks.push(b.clone());
                b
            }
        },
        _ => {
            argc_range("blk", a, 0, 2)?;
            let len = size_arg("blk", a, 0, 0)?;
            let chunk = size_arg("blk", a, 1, block::DEFAULT_CHUNK)?;
            return Ok(Value::Block(Box::new(Block::new(len, chunk, None)?)));
        }
    };
    let len = size_arg("blk", a, 1, block.len())?;
    let chunk = size_arg("blk", a, 2, block.chunk())?;
    // A freed named block gets its memory back.
    if len != block.len() || chunk != block.chunk() || block.capacity() == 0 {
        block.resize(len, chunk)?;
    }
    Ok(Value::Block(Box::new(block)))
}

/// The new value of the destination of `copy`, `blkcpy` or `poke`.
pub(crate) fn write_into(it: &mut Interp, name: &str, a: &[Value]) -> Result<Value, String> {
    if let ("setbit", Some(Value::Str(text))) = (name, a.first()) {
        let mut octets = crate::octets::bytes(text);
        let at = int(a, 1)?.to_usize().ok_or("setbit: bit out of range")?;
        let on = a.len() < 3 || !int(a, 2)?.is_zero();
        let octet = octets.get_mut(at / 8).ok_or("setbit: bit out of range")?;
        *octet = (*octet & !(1 << (at % 8))) | (u8::from(on) << (at % 8));
        return Ok(Value::Str(crate::octets::string(&octets).into()));
    }
    let arg = |at: usize| a.get(at).cloned().unwrap_or(Value::Null);
    let (src, mut dst, rest) = match name {
        "copy" => (arg(0), arg(1), [arg(2), arg(3), arg(4)]),
        // `blkcpy(dst, src, num, dsi, ssi)`
        "blkcpy" => (arg(1), arg(0), [arg(4), arg(2), arg(3)]),
        _ => {
            argc("poke", a, 3)?;
            let Value::Block(b) = &a[0] else {
                return Err("poke: not a block".to_string());
            };
            let at = size_arg("poke", a, 1, 0)?;
            let value = int(a, 2)?.to_u8().ok_or("poke: value must be 0-255")?;
            if at >= b.len() {
                return Err(format!("poke: offset {at} out of bounds"));
            }
            b.write(at, &[value])?;
            return Ok(a[0].clone());
        }
    };
    match (&src, &dst) {
        (_, Value::File(_)) => copy_to_file(it, &src, &dst, &rest)?,
        (Value::File(_), _) => {
            let idx = fd_index("copy", it, fd_arg("copy", std::slice::from_ref(&src))?)?;
            let bytes = std::fs::read(&it.open_files[idx].0).map_err(|_| "E_COPYF_2")?;
            let whole = Block::new(0, bytes.len().max(1), None)?;
            whole.write(0, &bytes)?;
            copy_into(&Value::Block(Box::new(whole)), &mut dst, &rest)?;
        }
        _ => copy_into(&src, &mut dst, &rest)?,
    }
    Ok(dst)
}

/// Copy octets to a file, at its position unless one is given.
fn copy_to_file(it: &mut Interp, src: &Value, dst: &Value, rest: &[Value]) -> Result<(), String> {
    let bytes = block::octets(src, false)?;
    let start = size_arg("copy", rest, 0, 0)?;
    let left = bytes.len().checked_sub(start).ok_or("E_COPY_02")?;
    let count = size_arg("copy", rest, 1, left)?;
    if count > left {
        return Err("E_COPY_05".to_string());
    }
    let fd = fd_arg("copy", std::slice::from_ref(dst))?;
    let idx = fd_index("copy", it, fd)?;
    let at = size_arg("copy", rest, 2, it.open_files[idx].1 as usize)?;
    it.open_files[idx].1 = at as u64;
    write_file("copy", it, fd, &bytes[start..start + count]).map_err(|_| "E_COPYF_3".to_string())
}

/// `copy(src, dst[, ssi[, num[, dsi]]])` with a destination that is not a
/// variable gives the changed destination.
fn f_copy(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("copy", a, 2, 5)?;
    write_into(it, "copy", a)
}

fn f_blkcpy(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("blkcpy", a, 2, 5)?;
    write_into(it, "blkcpy", a)
}

/// Free a named block, given as itself, its name or its number.
fn f_blkfree(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("blkfree", a, 1)?;
    match &a[0] {
        Value::Block(b) => b.free(),
        key => named_block(it, key)
            .ok_or("blkfree: block not found")?
            .free(),
    }
    Ok(Value::Null)
}

fn live_blocks(it: &Interp) -> usize {
    it.named_blocks.iter().filter(|b| b.capacity() > 0).count()
}

/// `blocks()` counts the named blocks in use; `blocks(id)` gives one.
fn f_blocks(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("blocks", a, 0, 1)?;
    match a.first() {
        None => Ok(integer(BigInt::from(live_blocks(it)))),
        Some(id @ Value::Number(n)) if n.is_integer() => named_block(it, id)
            .map(|b| Value::Block(Box::new(b)))
            .ok_or_else(|| "E_BLOCKS_2".to_string()),
        Some(_) => Err("E_BLOCKS_1".to_string()),
    }
}

/// Free every named block, returning how many there were.
fn f_free(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // `free(x, ..)` of variables has cleared them before this.
    let _ = a;
    let count = live_blocks(it);
    it.named_blocks.iter().for_each(Block::free);
    Ok(integer(BigInt::from(count)))
}

// Free all global variables
fn f_freeglobals(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("freeglobals", a, 0)?;
    // As in calc the variables stay, with the null value.
    for (_, value) in it.global_vars.iter_mut().filter(|(name, _)| *name != ".") {
        *value = Value::Null;
    }
    Ok(Value::Null)
}

// Push value onto evaluation stack
fn f_push(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("push", a, 1)?;
    it.eval_stack.push(a[0].clone());
    Ok(Value::Number(Num::from_integer(BigInt::from(
        it.eval_stack.len() as i64,
    ))))
}

// Pop value from evaluation stack
fn f_pop(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.len() == 1 {
        return Err("E_POP".to_string());
    }
    argc("pop", a, 0)?;
    match it.eval_stack.pop() {
        Some(val) => Ok(val),
        None => Err("pop: stack is empty".to_string()),
    }
}

// Get evaluation stack depth
fn f_depth(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("depth", a, 0)?;
    Ok(Value::Number(Num::from_integer(BigInt::from(
        it.eval_stack.len() as i64,
    ))))
}

// Additional Memory Management Functions (Phase 6.2 extended - memory address functions)

fn block_arg<'a>(name: &str, a: &'a [Value]) -> Result<&'a Block, String> {
    match a.first() {
        Some(Value::Block(b)) => Ok(b),
        _ => Err(format!("{name}: not a block")),
    }
}

/// The length of a block.
fn f_blksize(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("blksize", a, 1)?;
    Ok(integer(BigInt::from(block_arg("blksize", a)?.len())))
}

fn f_peek(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("peek", a, 2)?;
    let bytes = block_arg("peek", a)?.bytes();
    let at = size_arg("peek", a, 1, 0)?;
    let octet = bytes
        .get(at)
        .ok_or_else(|| format!("peek: offset {at} out of bounds"))?;
    Ok(integer(BigInt::from(*octet)))
}

fn f_poke(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    write_into(it, "poke", a)
}

/// Octets of a block as a string.
fn f_memread(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("memread", a, 3)?;
    let bytes = block_arg("memread", a)?.bytes();
    let at = size_arg("memread", a, 1, 0)?;
    let size = size_arg("memread", a, 2, 0)?;
    let data = bytes
        .get(at..at.saturating_add(size))
        .ok_or("memread: read extends beyond the block")?;
    Ok(Value::Str(crate::octets::string(data).into()))
}

// Phase 6.4: Command & Script Functions

// Get command-line argument
fn f_argv(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("argv", a, 0, 1)?;
    if a.is_empty() {
        return Ok(integer(it.argv_vec.len().into()));
    }
    let n = int(a, 0)?.to_usize().ok_or("argv: index out of range")?;

    if n < it.argv_vec.len() {
        Ok(Value::Str(it.argv_vec[n].clone().into()))
    } else {
        Ok(Value::Null)
    }
}

// Get current command buffer
fn f_cmdbuf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cmdbuf", a, 0)?;
    Ok(Value::Str(it.current_cmd.clone().into()))
}

// Execute shell command
fn f_command(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if !it.allowed.execute {
        return Err("command: not allowed by -m".to_string());
    }
    argc("command", a, 1)?;
    let cmd = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("command: argument must be a string".to_string()),
    };

    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .output()
        .map_err(|e| format!("command: cannot execute: {}", e))?;

    let exit_code = output.status.code().unwrap_or(-1) as i64;
    Ok(Value::Number(Num::from_integer(BigInt::from(exit_code))))
}

// Evaluate string expression
fn f_eval(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("eval", a, 1)?;
    let expr_str = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("eval: argument must be a string".to_string()),
    };

    // Parse the string as an expression
    // On the command line calc says what is wrong, and gives an error value.
    if it.console && !it.check_text(&expr_str) {
        return Err("E_EVAL".to_string());
    }
    let exprs = crate::parser::parse(&expr_str).map_err(|e| format!("eval: parse error: {}", e))?;

    it.evaluating += 1;
    let result = it.run_apart(exprs);
    it.evaluating -= 1;
    result
}

// Phase 6.5: Obscure Trigonometric Variants

// Haversine: (1 - cos(x)) / 2
fn f_haversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("haversin", a, 1)?;
    let x = n(a, 0)?;
    let cos_x = number::cos(x, &it.cfg.epsilon)?;
    let result =
        (&Num::from_integer(BigInt::from(1)) - &cos_x) / &Num::from_integer(BigInt::from(2));
    Ok(Value::Number(result))
}

// Versine: 1 - cos(x)
fn f_versin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("versin", a, 1)?;
    let x = n(a, 0)?;
    let cos_x = number::cos(x, &it.cfg.epsilon)?;
    let result = Num::from_integer(BigInt::from(1)) - &cos_x;
    Ok(Value::Number(result))
}

// Coversine: 1 - sin(x)
fn f_coversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("coversin", a, 1)?;
    let x = n(a, 0)?;
    let sin_x = number::sin(x, &it.cfg.epsilon)?;
    let result = Num::from_integer(BigInt::from(1)) - &sin_x;
    Ok(Value::Number(result))
}

// Exsecant: sec(x) - 1
fn f_exsecant(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("exsecant", a, 1)?;
    let value = number::sec(n(a, 0)?, &it.cfg.epsilon)?;
    Ok(Value::Number(value - Num::one()))
}

// Chord: 2 * sin(x/2)
fn f_chord(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("chord", a, 1, 2)?;
    let half = it.binary_values(BinOp::Div, a[0].clone(), integer(2.into()))?;
    let sine = through_eps(it, "sin", half, a.get(1))?;
    it.binary_values(BinOp::Mul, sine, integer(2.into()))
}

// Semiversine: haversine(x)
fn f_semiversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for haversine
    f_haversin(it, a)
}

// Hacoversine: (1 - sin(x)) / 2 (upstream calc definition; was wrongly (1+cos)/2)
fn f_hacoversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hacoversin", a, 1)?;
    let x = n(a, 0)?;
    let sin_x = number::sin(x, &it.cfg.epsilon)?;
    let result =
        (&Num::from_integer(BigInt::from(1)) - &sin_x) / &Num::from_integer(BigInt::from(2));
    Ok(Value::Number(result))
}

// Versed sine (alternative name)
fn f_vers(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for versin
    f_versin(it, a)
}

// Exsecant alternative spelling
fn f_exsec(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for exsecant
    f_exsecant(it, a)
}

// Vercosine: 1 + cos(x)
fn f_vercosin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("vercosin", a, 1)?;
    let x = n(a, 0)?;
    let cos_x = number::cos(x, &it.cfg.epsilon)?;
    let result = Num::from_integer(BigInt::from(1)) + &cos_x;
    Ok(Value::Number(result))
}

// Vercosine alternative spelling
fn f_vercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for vercosin
    f_vercosin(it, a)
}

// Covercosine: 1 + sin(x)
fn f_covercosin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("covercosin", a, 1)?;
    let x = n(a, 0)?;
    let sin_x = number::sin(x, &it.cfg.epsilon)?;
    let result = Num::from_integer(BigInt::from(1)) + &sin_x;
    Ok(Value::Number(result))
}

// Covercosine alternative spelling
fn f_covercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for covercosin
    f_covercosin(it, a)
}

// Cohaversine (half-coversine): (1 - sin(x)) / 2
fn f_cohaversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cohaversin", a, 1)?;
    let x = n(a, 0)?;
    let sin_x = number::sin(x, &it.cfg.epsilon)?;
    let result =
        (&Num::from_integer(BigInt::from(1)) - &sin_x) / &Num::from_integer(BigInt::from(2));
    Ok(Value::Number(result))
}

// Hacovercosine (half-covercosine): (1 + sin(x)) / 2
fn f_hacovercosin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hacovercosin", a, 1)?;
    let x = n(a, 0)?;
    let sin_x = number::sin(x, &it.cfg.epsilon)?;
    let result =
        (&Num::from_integer(BigInt::from(1)) + &sin_x) / &Num::from_integer(BigInt::from(2));
    Ok(Value::Number(result))
}

// ---- Inverse rare-trig variants (upstream-parity batch B3) ----
// Each inverts its forward variant via a closed form over asin/acos/asec/acsc.

// aversin: inverse of versin(x) = 1 - cos(x)  =>  acos(1 - x)
fn f_aversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("aversin", a, 1)?;
    let y = it.binary_values(BinOp::Sub, integer(1.into()), a[0].clone())?;
    through(it, "acos", y)
}

// avercos: inverse of vercos(x) = 1 + cos(x)  =>  acos(x - 1)
fn f_avercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("avercos", a, 1)?;
    let y = it.binary_values(BinOp::Sub, a[0].clone(), integer(1.into()))?;
    through(it, "acos", y)
}

// acoversin: inverse of coversin(x) = 1 - sin(x)  =>  asin(1 - x)
fn f_acoversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acoversin", a, 1)?;
    let y = it.binary_values(BinOp::Sub, integer(1.into()), a[0].clone())?;
    through(it, "asin", y)
}

// calc's inverses of the last four versine variants are not inverses
// everywhere: for real arguments from 0 to 2 it takes another formula than
// outside them. This follows what `calc` 2.15.1.0 returns.
fn near_one(x: &Value) -> bool {
    matches!(x, Value::Number(n) if !n.is_negative() && *n <= Num::from_integer(2.into()))
}

/// `1 - k x`
fn one_less(it: &mut Interp, x: &Value, k: i64) -> Result<Value, String> {
    let times = it.binary_values(BinOp::Mul, x.clone(), integer(k.into()))?;
    it.binary_values(BinOp::Sub, integer(1.into()), times)
}

fn f_acovercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("acovercos", a, 1)?;
    let y = match near_one(&a[0]) {
        true => one_less(it, &a[0], 1)?,
        false => it.binary_values(BinOp::Sub, a[0].clone(), integer(1.into()))?,
    };
    through(it, "asin", y)
}

// ahaversin: inverse of haversin(x) = (1 - cos(x))/2  =>  acos(1 - 2x)
fn f_ahaversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ahaversin", a, 1)?;
    let double = it.binary_values(BinOp::Mul, a[0].clone(), integer(2.into()))?;
    let y = it.binary_values(BinOp::Sub, integer(1.into()), double)?;
    through(it, "acos", y)
}

// ahavercos: calc gives ahaversin's values
fn f_ahavercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ahavercos", a, 1)?;
    let y = one_less(it, &a[0], 2)?;
    through(it, "acos", y)
}

// ahacoversin: asin(1 - x) from 0 to 2, asin(1 - 2x) elsewhere
fn f_ahacoversin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ahacoversin", a, 1)?;
    let k = if near_one(&a[0]) { 1 } else { 2 };
    let y = one_less(it, &a[0], k)?;
    through(it, "asin", y)
}

// ahacovercos: acos(1 - x) from 0 to 2, asin(1 - 2x) elsewhere
fn f_ahacovercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ahacovercos", a, 1)?;
    let (name, k) = if near_one(&a[0]) {
        ("acos", 1)
    } else {
        ("asin", 2)
    };
    let y = one_less(it, &a[0], k)?;
    through(it, name, y)
}

// aexsec: inverse of exsec(x) = sec(x) - 1  =>  asec(x + 1)
fn f_aexsec(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("aexsec", a, 1)?;
    let y = it.binary_values(BinOp::Add, a[0].clone(), integer(1.into()))?;
    through(it, "asec", y)
}

// aexcsc: inverse of excsc(x) = csc(x) - 1  =>  acsc(x + 1)
fn f_aexcsc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("aexcsc", a, 1)?;
    let y = it.binary_values(BinOp::Add, a[0].clone(), integer(1.into()))?;
    through(it, "acsc", y)
}

// acrd: inverse of chord(x) = 2 sin(x/2)  =>  2 asin(x/2)
fn f_acrd(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("acrd", a, 1, 2)?;
    let half = it.binary_values(BinOp::Div, a[0].clone(), integer(2.into()))?;
    let angle = through_eps(it, "asin", half, a.get(1))?;
    it.binary_values(BinOp::Mul, angle, integer(2.into()))
}

// Excosecant: csc(x) - 1
fn f_excosec(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("excosec", a, 1)?;
    let value = number::csc(n(a, 0)?, &it.cfg.epsilon)?;
    Ok(Value::Number(value - Num::one()))
}

// Excosecant alternative spelling
fn f_excsc(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for excosec
    f_excosec(it, a)
}

// Haversine short name
fn f_hav(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for haversin
    f_haversin(it, a)
}

// Chord short name
fn f_crd(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for chord
    f_chord(it, a)
}

// Coversine short name
fn f_cvs(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Alias for coversin
    f_coversin(it, a)
}

// Havercosine proper name: (1 + cos(x)) / 2
// Havercosine: (1 + cos(x)) / 2 (was wrongly aliased to hacoversin)
fn f_havercos(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("havercos", a, 1)?;
    let x = n(a, 0)?;
    let cos_x = number::cos(x, &it.cfg.epsilon)?;
    let result =
        (&Num::from_integer(BigInt::from(1)) + &cos_x) / &Num::from_integer(BigInt::from(2));
    Ok(Value::Number(result))
}

// Phase 6.6: Cryptographic & Hashing

use crc::{Crc, CRC_32_CKSUM};
use md5;

// SHA-1 hash, with calc's state model: sha1() is the initial state,
// sha1(h, x, ...) feeds a state, sha1(x, ...) feeds a new one, and sha1(h)
// gives the number.
fn f_sha1(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let (mut state, data) = match a.first() {
        Some(Value::Sha1(state)) if a.len() == 1 => return state.finish().map(integer),
        Some(Value::Sha1(state)) => (state.clone(), &a[1..]),
        _ => (Box::default(), a),
    };
    for value in data {
        match value {
            Value::File(fd) => {
                let facts = file_facts(it, *fd)?;
                state.file(facts);
            }
            value => state.value(value)?,
        }
    }
    Ok(Value::Sha1(state))
}

/// The size, position, device and inode of an open file.
fn file_facts(it: &Interp, fd: i64) -> Result<[u64; 4], String> {
    let (path, position) = &it.open_files[fd_index("sha1", it, fd)?];
    let about = std::fs::metadata(path).map_err(|e| format!("sha1: cannot stat {path}: {e}"))?;
    #[cfg(unix)]
    let (device, inode) = {
        use std::os::unix::fs::MetadataExt;
        (about.dev(), about.ino())
    };
    #[cfg(not(unix))]
    let (device, inode) = (0, 0);
    Ok([about.len(), *position, device, inode])
}

// MD5 hash
fn f_md5(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("md5", a, 1)?;
    let data = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("md5: argument must be a string".to_string()),
    };

    let digest = md5::compute(data.as_bytes());

    // Convert to hex string
    let hex_string = format!("{:x}", digest);
    Ok(Value::Str(hex_string.into()))
}

// CRC32 checksum
fn f_crc32(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("crc32", a, 1)?;
    let data = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("crc32: argument must be a string".to_string()),
    };

    let crc = Crc::<u32>::new(&CRC_32_CKSUM);
    let mut digest = crc.digest();
    digest.update(data.as_bytes());
    let checksum = digest.finalize();

    Ok(Value::Number(Num::from_integer(BigInt::from(
        checksum as i64,
    ))))
}

// Phase 6.7: Residue Class & Modular Operations

// Helper: normalize modulo result to [0, m)
fn normalize_mod(val: &BigInt, m: &BigInt) -> BigInt {
    let r = val % m;
    if r.is_negative() {
        &r + m
    } else {
        r
    }
}

// Create residue class: reduce n modulo m
fn f_rc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rc", a, 2)?;
    let n = int(a, 0)?;
    let m = int(a, 1)?;

    if m.is_zero() {
        return Err("rc: modulus cannot be zero".to_string());
    }

    let result = normalize_mod(&n, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Add in residue class: (a + b) mod m
fn f_rcadd(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcadd", a, 3)?;
    let a_val = int(a, 0)?;
    let b_val = int(a, 1)?;
    let m = int(a, 2)?;

    if m.is_zero() {
        return Err("rcadd: modulus cannot be zero".to_string());
    }

    let sum = &a_val + &b_val;
    let result = normalize_mod(&sum, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Subtract in residue class: (a - b) mod m
fn f_rcsub(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcsub", a, 3)?;
    let a_val = int(a, 0)?;
    let b_val = int(a, 1)?;
    let m = int(a, 2)?;

    if m.is_zero() {
        return Err("rcsub: modulus cannot be zero".to_string());
    }

    let diff = &a_val - &b_val;
    let result = normalize_mod(&diff, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Multiply in residue class: (a * b) mod m
fn f_rcmul(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcmul", a, 3)?;
    let (m, _, inverse) = redc_modulus("rcmul", a, 2)?;
    Ok(integer((int(a, 0)? * int(a, 1)? * inverse).mod_floor(&m)))
}

// Modular inverse using extended Euclidean algorithm
fn f_rcinv(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcinv", a, 2)?;
    let a_val = int(a, 0)?;
    let m = int(a, 1)?;

    if m.is_zero() {
        return Err("rcinv: modulus cannot be zero".to_string());
    }

    // Extended Euclidean algorithm
    let mut old_r = a_val.clone();
    let mut r = m.clone();
    let mut old_s = BigInt::from(1);
    let mut s = BigInt::from(0);

    while !r.is_zero() {
        let quotient = &old_r / &r;
        let temp_r = &old_r - &quotient * &r;
        old_r = r;
        r = temp_r;

        let temp_s = &old_s - &quotient * &s;
        old_s = s;
        s = temp_s;
    }

    if old_r != BigInt::from(1) {
        return Err("rcinv: modular inverse does not exist".to_string());
    }

    let result = normalize_mod(&old_s, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Check equality in residue class: a ≡ b (mod m)
fn f_rceq(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rceq", a, 3)?;
    let a_val = int(a, 0)?;
    let b_val = int(a, 1)?;
    let m = int(a, 2)?;

    if m.is_zero() {
        return Err("rceq: modulus cannot be zero".to_string());
    }

    let a_norm = normalize_mod(&a_val, &m);
    let b_norm = normalize_mod(&b_val, &m);
    let result = a_norm == b_norm;
    Ok(Value::Number(Num::from_integer(BigInt::from(if result {
        1
    } else {
        0
    }))))
}

// Negate in residue class: (-a) mod m
fn f_rcneg(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcneg", a, 2)?;
    let a_val = int(a, 0)?;
    let m = int(a, 1)?;

    if m.is_zero() {
        return Err("rcneg: modulus cannot be zero".to_string());
    }

    let neg = &m - &a_val;
    let result = normalize_mod(&neg, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Divide in residue class: (a / b) mod m = a * (b^-1) mod m
fn f_rcdiv(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rcdiv", a, 3)?;
    let a_val = int(a, 0)?;
    let b_val = int(a, 1)?;
    let m = int(a, 2)?;

    if m.is_zero() {
        return Err("rcdiv: modulus cannot be zero".to_string());
    }

    // Find modular inverse of b
    let mut old_r = b_val.clone();
    let mut r = m.clone();
    let mut old_s = BigInt::from(1);
    let mut s = BigInt::from(0);

    while !r.is_zero() {
        let quotient = &old_r / &r;
        let temp_r = &old_r - &quotient * &r;
        old_r = r;
        r = temp_r;

        let temp_s = &old_s - &quotient * &s;
        old_s = s;
        s = temp_s;
    }

    if old_r != BigInt::from(1) {
        return Err("rcdiv: divisor has no modular inverse".to_string());
    }

    let b_inv = normalize_mod(&old_s, &m);
    let prod = &a_val * &b_inv;
    let result = normalize_mod(&prod, &m);
    Ok(Value::Number(Num::from_integer(result)))
}

// Catalan number
fn f_catalan(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("catalan", a, 1)?;
    if !matches!(&a[0], Value::Number(n) if n.is_integer()) {
        return Err("E_CTLN".to_string());
    }
    let n = int(a, 0)?.to_i64().ok_or("catalan: index out of range")?;
    let result = if n < 0 {
        BigInt::from(0)
    } else {
        number::catalan_num(n)?
    };
    Ok(Value::Number(Num::from_integer(result)))
}

// String length
fn f_strlen(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strlen", a, 1)?;
    let len = match &a[0] {
        // A NUL ends a string in calc, so char(0) is empty.
        Value::Str(s) => crate::octets::text(&crate::octets::bytes(s))
            .chars()
            .count() as i64,
        _ => return Err("strlen: argument must be a string".to_string()),
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(len))))
}

// Find substring index
fn f_index(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("index", a, 2)?;
    let haystack = match &a[0] {
        Value::Str(s) => s,
        _ => return Err("index: first argument must be a string".to_string()),
    };
    let needle = match &a[1] {
        Value::Str(s) => s,
        _ => return Err("index: second argument must be a string".to_string()),
    };

    match haystack.find(needle.as_str()) {
        Some(idx) => Ok(Value::Number(Num::from_integer(BigInt::from(idx as i64)))),
        None => Ok(Value::Number(Num::from_integer(BigInt::from(-1)))),
    }
}

// ---- String ops (upstream-parity batch B2) ----

fn str_arg<'a>(name: &str, a: &'a [Value], i: usize) -> Result<&'a str, String> {
    match &a[i] {
        Value::Str(s) => Ok(s.as_str()),
        _ => Err(format!("{}: argument {} must be a string", name, i + 1)),
    }
}

// Concatenate all string arguments
fn f_strcat(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("strcat", a, 1, 100)?;
    let mut out = String::new();
    for (i, _) in a.iter().enumerate() {
        // Each argument ends at its first NUL.
        out.push_str(
            str_arg("strcat", a, i)?
                .split('\0')
                .next()
                .unwrap_or_default(),
        );
    }
    Ok(Value::Str(out.into()))
}

// String compare: -1 / 0 / 1
fn f_strcmp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strcmp", a, 2)?;
    let x = str_arg("strcmp", a, 0)?;
    let y = str_arg("strcmp", a, 1)?;
    let ord = x.cmp(y) as i64;
    Ok(Value::Number(Num::from_integer(BigInt::from(ord))))
}

// Case-insensitive compare
fn f_strcasecmp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strcasecmp", a, 2)?;
    let x = str_arg("strcasecmp", a, 0)?.to_lowercase();
    let y = str_arg("strcasecmp", a, 1)?.to_lowercase();
    let ord = x.cmp(&y) as i64;
    Ok(Value::Number(Num::from_integer(BigInt::from(ord))))
}

// Compare first n characters
fn f_strncmp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strncmp", a, 3)?;
    let x = str_arg("strncmp", a, 0)?;
    let y = str_arg("strncmp", a, 1)?;
    let n_chars = int(a, 2)?.to_usize().ok_or("strncmp: n out of range")?;
    let xs: String = x.chars().take(n_chars).collect();
    let ys: String = y.chars().take(n_chars).collect();
    let ord = xs.cmp(&ys) as i64;
    Ok(Value::Number(Num::from_integer(BigInt::from(ord))))
}

// Case-insensitive compare of first n characters
fn f_strncasecmp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strncasecmp", a, 3)?;
    let x = str_arg("strncasecmp", a, 0)?.to_lowercase();
    let y = str_arg("strncasecmp", a, 1)?.to_lowercase();
    let n_chars = int(a, 2)?.to_usize().ok_or("strncasecmp: n out of range")?;
    let xs: String = x.chars().take(n_chars).collect();
    let ys: String = y.chars().take(n_chars).collect();
    let ord = xs.cmp(&ys) as i64;
    Ok(Value::Number(Num::from_integer(BigInt::from(ord))))
}

/// Replace the first octets of `s1` by those of `s2`, at most `most` of them,
/// and by NULs after `s2` ends. The size of `s1` does not change.
fn copy_over(s1: &str, s2: &str, most: usize) -> (Vec<u8>, usize) {
    let mut into = crate::octets::bytes(s1);
    let from = crate::octets::bytes(s2);
    let end = into.len().min(most);
    for (i, octet) in into.iter_mut().take(end).enumerate() {
        *octet = from.get(i).copied().unwrap_or(0);
    }
    (into, from.len())
}

// strcpy(s1, s2): s1 with the octets of s2, then one NUL if there is room
fn f_strcpy(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strcpy", a, 2)?;
    let s1 = str_arg("strcpy", a, 0)?;
    let s2 = str_arg("strcpy", a, 1)?;
    let (_, length) = copy_over(s1, s2, 0);
    let (into, _) = copy_over(s1, s2, length.saturating_add(1));
    Ok(Value::Str(crate::octets::string(&into).into()))
}

// strncpy(s1, s2, n): as strcpy for at most n octets, all NUL after s2 ends
fn f_strncpy(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strncpy", a, 3)?;
    let s1 = str_arg("strncpy", a, 0)?;
    let s2 = str_arg("strncpy", a, 1)?;
    let n_chars = int(a, 2)?.to_usize().ok_or("strncpy: n out of range")?;
    let (into, _) = copy_over(s1, s2, n_chars);
    Ok(Value::Str(crate::octets::string(&into).into()))
}

// Position of needle in haystack, 1-based; 0 if absent (calc semantics)
fn f_strpos(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strpos", a, 2)?;
    let haystack = str_arg("strpos", a, 0)?;
    let needle = str_arg("strpos", a, 1)?;
    let pos = match haystack.find(needle) {
        Some(byte_idx) => haystack[..byte_idx].chars().count() as i64 + 1,
        None => 0,
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(pos))))
}

// Message for an error code (defaults to the last error)
fn f_strerror(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("strerror", a, 0, 1)?;
    let code = match a.first() {
        None => it.last_errno,
        Some(Value::Error(code)) => *code,
        Some(given) => error_code("STRERROR", given, 5)?,
    };
    let own = it.error_messages.get(&code).cloned();
    Ok(Value::Str(
        own.unwrap_or_else(|| errors::meaning(code)).into(),
    ))
}

// Character for a code, or first character of a string
fn f_char(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("char", a, 1)?;
    match &a[0] {
        Value::Number(x) => {
            if !x.is_integer() {
                return Err("char: non-integer code".to_string());
            }
            // As in calc, the code is taken modulo 256.
            let octet = x.numer().mod_floor(&BigInt::from(256)).to_u8().unwrap_or(0);
            Ok(Value::Str(crate::octets::string(&[octet]).into()))
        }
        Value::Str(s) => Ok(Value::Str(
            s.chars()
                .next()
                .map(String::from)
                .unwrap_or_default()
                .into(),
        )),
        _ => Err("char: argument must be a number or string".to_string()),
    }
}

// digit(x, n [, base]): coefficient of base^n in |x| (n may be negative)
fn f_digit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("digit", a, 2, 3)?;
    let x = n(a, 0)?.clone();
    let pos = int(a, 1)?.to_i64().ok_or("digit: position out of range")?;
    let base = if a.len() == 3 {
        int(a, 2)?.abs()
    } else {
        BigInt::from(10)
    };
    if base < BigInt::from(2) {
        return Err("digit: base must be at least 2".to_string());
    }
    let base_r = Num::from_integer(base.clone());
    // shift x so the wanted digit lands in the units place, then floor & mod
    let mut shifted = x;
    if pos >= 0 {
        for _ in 0..pos {
            shifted = &shifted / &base_r;
        }
    } else {
        for _ in 0..(-pos) {
            shifted = &shifted * &base_r;
        }
    }
    let floored = number::floor(&shifted);
    let digit = floored.numer().mod_floor(&base);
    Ok(Value::Number(Num::from_integer(digit)))
}

// strscan(s, fmt): scan values out of a string per a simplified scanf format
// (%d %i %f %s %c %x %o), returning a list of the scanned values.
fn f_strscan(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("strscan", a, 2)?;
    let input = str_arg("strscan", a, 0)?;
    let fmt = str_arg("strscan", a, 1)?;
    Ok(Value::List(scan_str(input, fmt)?))
}

fn scan_str(input: &str, fmt: &str) -> Result<Vec<Value>, String> {
    let mut results = Vec::new();
    let bytes = input.as_bytes();
    let fmt_bytes = fmt.as_bytes();
    let mut i = 0usize; // input index
    let mut f = 0usize; // format index
    while f < fmt_bytes.len() && i <= bytes.len() {
        if fmt_bytes[f] == b'%' && f + 1 < fmt_bytes.len() {
            f += 1;
            let spec = fmt_bytes[f] as char;
            // skip leading whitespace in input for all specs except %c
            if spec != 'c' {
                while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                    i += 1;
                }
            }
            match spec {
                'd' | 'i' | 'f' => {
                    let start = i;
                    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                        i += 1;
                    }
                    while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                        i += 1;
                    }
                    if spec == 'f' && i < bytes.len() && bytes[i] == b'.' {
                        i += 1;
                        while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                            i += 1;
                        }
                    }
                    if i > start {
                        let tok = &input[start..i];
                        match number::parse_number(tok) {
                            Some(v) => results.push(Value::Number(v)),
                            None => return Err(format!("strscan: bad number {}", tok)),
                        }
                    }
                }
                'x' | 'o' => {
                    let radix = if spec == 'x' { 16 } else { 8 };
                    let start = i;
                    while i < bytes.len() && (bytes[i] as char).is_digit(radix) {
                        i += 1;
                    }
                    if i > start {
                        match BigInt::parse_bytes(&bytes[start..i], radix) {
                            Some(v) => results.push(Value::Number(Num::from_integer(v))),
                            None => return Err("strscan: bad radix literal".to_string()),
                        }
                    }
                }
                's' => {
                    let start = i;
                    while i < bytes.len() && !(bytes[i] as char).is_whitespace() {
                        i += 1;
                    }
                    results.push(Value::Str(input[start..i].to_string().into()));
                }
                'c' => {
                    if i < bytes.len() {
                        let ch = input[i..].chars().next().unwrap();
                        results.push(Value::Str(ch.to_string().into()));
                        i += ch.len_utf8();
                    }
                }
                '%' => {
                    if i < bytes.len() && bytes[i] == b'%' {
                        i += 1;
                    }
                }
                _ => return Err(format!("strscan: unsupported format %{}", spec)),
            }
            f += 1;
        } else if (fmt_bytes[f] as char).is_whitespace() {
            while i < bytes.len() && (bytes[i] as char).is_whitespace() {
                i += 1;
            }
            f += 1;
        } else {
            // literal character must match
            if i < bytes.len() && bytes[i] == fmt_bytes[f] {
                i += 1;
            }
            f += 1;
        }
    }
    Ok(results)
}

// Check if all characters are alphabetic
fn f_isalpha(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isalpha", a, 1)?;
    let result = match &a[0] {
        Value::Str(s) => !s.is_empty() && s.chars().all(|c| c.is_alphabetic()),
        _ => return Err("isalpha: argument must be a string".to_string()),
    };
    Ok(Value::boolean(result))
}

// Check if all characters are digits
fn f_isdigit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isdigit", a, 1)?;
    let result = match &a[0] {
        Value::Str(s) => !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()),
        _ => return Err("isdigit: argument must be a string".to_string()),
    };
    Ok(Value::boolean(result))
}

// Check if all characters are whitespace
fn f_isspace(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isspace", a, 1)?;
    let result = match &a[0] {
        Value::Str(s) => !s.is_empty() && s.chars().all(|c| c.is_whitespace()),
        _ => return Err("isspace: argument must be a string".to_string()),
    };
    Ok(Value::boolean(result))
}

// Get type of value
fn f_typeof(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("typeof", a, 1)?;
    let type_str = match a[0].bare_ref() {
        Value::Guarded(_) => "guarded", // never outermost here
        Value::Number(_) => "number",
        Value::Complex(_, _) => "complex",
        Value::Str(_) => "string",
        Value::List(_) => "list",
        Value::Function(_, _) => "function",
        Value::Hash(_) => "hash",
        Value::Settings(_) => "config",
        Value::Block(_) => "block",
        Value::Pointer(_) | Value::Literal(_) => "pointer",
        Value::Rand(_) => "rand",
        Value::Random(_) => "random",
        Value::File(_) => "file",
        Value::Sha1(_) => "hash state",
        Value::Matrix(_) => "matrix",
        Value::Object(_) => "object",
        Value::Null => "null",
        Value::Error(_) => "error",
    };
    Ok(Value::Str(type_str.to_string().into()))
}

// Check for NaN (not applicable for rationals, but return 0)
fn f_isnan(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isnan", a, 1)?;
    match &a[0] {
        Value::Number(_) | Value::Complex(_, _) => Ok(Value::Number(Num::zero())),
        _ => Err("isnan: argument must be a number".to_string()),
    }
}

// Check for infinity (not applicable for rationals, but return 0)
fn f_isinf(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isinf", a, 1)?;
    match &a[0] {
        Value::Number(_) | Value::Complex(_, _) => Ok(Value::Number(Num::zero())),
        _ => Err("isinf: argument must be a number".to_string()),
    }
}

// ---- Type predicates (upstream-parity batch B1) ----

// Even integer test: 1 if x is an even integer, 0 otherwise (incl. non-integers)
fn f_iseven(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("iseven", a, 1)?;
    Ok(Value::boolean(match &a[0] {
        Value::Number(x) => x.is_integer() && (x.numer() % BigInt::from(2)).is_zero(),
        _ => false,
    }))
}

// Odd integer test
fn f_isodd(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isodd", a, 1)?;
    Ok(Value::boolean(match &a[0] {
        Value::Number(x) => x.is_integer() && !(x.numer() % BigInt::from(2)).is_zero(),
        _ => false,
    }))
}

// Integer test
fn f_isint(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isint", a, 1)?;
    Ok(Value::boolean(
        matches!(&a[0], Value::Number(x) if x.is_integer()),
    ))
}

// Number test (real or complex)
fn f_isnum(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isnum", a, 1)?;
    Ok(Value::boolean(matches!(
        &a[0],
        Value::Number(_) | Value::Complex(_, _)
    )))
}

// Real number test
fn f_isreal(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isreal", a, 1)?;
    Ok(Value::boolean(matches!(&a[0], Value::Number(_))))
}

// String test
fn f_isstr(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isstr", a, 1)?;
    Ok(Value::boolean(matches!(&a[0], Value::Str(_))))
}

// List test
fn f_islist(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("islist", a, 1)?;
    Ok(Value::boolean(matches!(&a[0], Value::List(_))))
}

// Null test
fn f_isnull(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isnull", a, 1)?;
    Ok(Value::boolean(matches!(&a[0], Value::Null)))
}

// Associative array test (our Hash type)
fn f_isassoc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isassoc", a, 1)?;
    Ok(Value::boolean(matches!(&a[0], Value::Hash(_))))
}

// Hash test (alias semantics of isassoc for our value model)
fn f_ishash(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ishash", a, 1)?;
    // calc's HASH states, not associative arrays; 2 is its number for SHA-1.
    let kind = if matches!(a[0], Value::Sha1(_)) { 2 } else { 0 };
    Ok(integer(BigInt::from(kind)))
}

// Matrix test: list of equal-length lists
fn f_ismat(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ismat", a, 1)?;
    Ok(Value::boolean(is_matrix(&a[0])))
}

fn is_matrix(v: &Value) -> bool {
    match v {
        Value::List(rows) if !rows.is_empty() => {
            let width = match &rows[0] {
                Value::List(r) => r.len(),
                _ => return false,
            };
            rows.iter()
                .all(|r| matches!(r, Value::List(x) if x.len() == width))
        }
        _ => false,
    }
}

// Identity matrix test
fn f_isident(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isident", a, 1)?;
    let rows = match &a[0] {
        Value::List(rows) if is_matrix(&a[0]) => rows,
        _ => return Ok(Value::boolean(false)),
    };
    let n_rows = rows.len();
    for (i, row) in rows.iter().enumerate() {
        let cells = match row {
            Value::List(c) => c,
            _ => return Ok(Value::boolean(false)),
        };
        if cells.len() != n_rows {
            return Ok(Value::boolean(false));
        }
        for (j, cell) in cells.iter().enumerate() {
            let want = if i == j { Num::one() } else { Num::zero() };
            match cell {
                Value::Number(x) if *x == want => {}
                _ => return Ok(Value::boolean(false)),
            }
        }
    }
    Ok(Value::boolean(true))
}

// Error value test: we have no error values, so always 0
fn f_iserror(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("iserror", a, 1)?;
    let code = match &a[0] {
        Value::Error(code) => *code,
        _ => 0,
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(code))))
}

// Multiple test: 1 if x is an integer multiple of y
fn f_ismult(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ismult", a, 2)?;
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    // Only zero is a multiple of zero.
    let multiple = match y.is_zero() {
        true => x.is_zero(),
        false => (x / y).is_integer(),
    };
    Ok(Value::boolean(multiple))
}

// Relatively-prime test: gcd(x, y) == 1 for integers
fn f_isrel(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isrel", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;
    Ok(Value::boolean(number::gcd_int(&x, &y) == BigInt::from(1)))
}

// Perfect-square test for rationals: numerator and denominator both squares
fn f_issq(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("issq", a, 1)?;
    let x = n(a, 0)?;
    if x.is_negative() {
        return Ok(Value::boolean(false));
    }
    let is_square = |v: &BigInt| -> bool {
        let r = v.sqrt();
        &(&r * &r) == v
    };
    Ok(Value::boolean(is_square(x.numer()) && is_square(x.denom())))
}

// Simple value test: number, string, or null
fn f_issimple(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("issimple", a, 1)?;
    Ok(Value::boolean(matches!(
        &a[0],
        Value::Number(_) | Value::Complex(_, _) | Value::Str(_) | Value::Null
    )))
}

// Same-type test
fn f_istype(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("istype", a, 2)?;
    Ok(Value::boolean(match (&a[0], &a[1]) {
        (Value::Object(x), Value::Object(y)) => x.kind.name == y.kind.name,
        (x, y) => std::mem::discriminant(x) == std::mem::discriminant(y),
    }))
}

// Open-file-descriptor test
fn f_isfile(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isfile", a, 1)?;
    // As in calc, a closed file is still a file.
    Ok(Value::boolean(matches!(a[0], Value::File(_))))
}

// Type predicates for types this port does not model as distinct values:
// rand/random state, config, obj, pointer, block, octet. A value can never be
// one of those types here, so these correctly return 0.
fn f_isrand(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isrand", a, 1)?;
    Ok(Value::boolean(matches!(a[0], Value::Rand(_))))
}
fn f_israndom(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("israndom", a, 1)?;
    Ok(Value::boolean(matches!(a[0], Value::Random(_))))
}
fn f_isconfig(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isconfig", a, 1)?;
    Ok(Value::boolean(matches!(a[0], Value::Settings(_))))
}
fn f_isobj(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isobj", a, 1)?;
    Ok(Value::boolean(matches!(a[0], Value::Object(_))))
}
fn f_isobjtype(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isobjtype", a, 1)?;
    let name = str_arg("isobjtype", a, 0)?;
    Ok(Value::boolean(it.obj_types.contains_key(name)))
}
fn f_isptr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isptr", a, 1)?;
    // 1 for a pointer to an octet, 2 for one to a value, 3 for one to a string
    // and 4 for one to a number, as calc.
    let kind = match &a[0] {
        Value::Pointer(place) => 2 - i64::from(it.is_octet(place)),
        Value::Literal(address) => 3 + i64::from(matches!(address, Itself::Number(_))),
        _ => 0,
    };
    Ok(integer(BigInt::from(kind)))
}
fn f_isblk(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isblk", a, 1)?;
    // 1 for an unnamed block, 2 for a named one, as calc.
    let kind = match &a[0] {
        Value::Block(b) => 1 + i64::from(b.named.is_some()),
        _ => 0,
    };
    Ok(integer(BigInt::from(kind)))
}
fn f_isoctet(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isoctet", a, 1)?;
    Ok(Value::boolean(false))
}

// Angle conversions. As in calc they are exact multiples by a constant, with
// pi taken to `eps`, so that a round trip gives the value back.

/// `x * numerator / denominator`, times `pi^power`.
fn convert_angle(
    it: &mut Interp,
    name: &str,
    a: &[Value],
    numerator: i64,
    denominator: i64,
    power: i32,
) -> Result<Value, String> {
    argc_range(name, a, 1, 2)?;
    let eps = match a.get(1) {
        None => it.epsilon(),
        Some(Value::Number(e)) if e.is_positive() => e.clone(),
        Some(_) => return Err(format!("{name}: eps must be a positive number")),
    };
    let mut scale = Num::new(BigInt::from(numerator), BigInt::from(denominator));
    if power != 0 {
        let pi = number::round_to_epsilon(&number::pi_to(&eps), &eps);
        scale = if power > 0 { scale * pi } else { scale / pi };
    }
    match &a[0] {
        Value::Complex(re, im) => Ok(Value::Complex(re * &scale, im * &scale)),
        _ => Ok(Value::Number(n(a, 0)? * &scale)),
    }
}

fn f_d2r(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "d2r", a, 1, 180, 1)
}

fn f_r2d(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "r2d", a, 180, 1, -1)
}

fn f_d2g(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "d2g", a, 10, 9, 0)
}

fn f_g2r(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "g2r", a, 1, 200, 1)
}

fn f_g2d(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "g2d", a, 9, 10, 0)
}

// ---- Sexagesimal & angle conversions (upstream-parity batch B4) ----
// Upstream returns the parts via out-parameters; this port returns lists
// ([whole, minutes] / [whole, minutes, seconds]), noted in the catalog.

// Normalize x into [0, modulus) then split off whole part and 60ths.
fn split_units(x: &Num, modulus: i64, parts: usize) -> Vec<Value> {
    let m = Num::from_integer(BigInt::from(modulus));
    let sixty = Num::from_integer(BigInt::from(60));
    // positive modulus reduction
    let q = number::floor(&(x / &m));
    let mut rest = x - &(&q * &m);
    let mut out = Vec::with_capacity(parts + 1);
    for _ in 0..parts {
        let whole = number::floor(&rest);
        out.push(Value::Number(whole.clone()));
        rest = (&rest - &whole) * &sixty;
    }
    out.push(Value::Number(rest)); // final unit keeps any fraction, exact
    out
}

/// The turn and the number of parts written by `d2dm` and its relatives.
pub fn split_shape(name: &str) -> Option<(i64, usize)> {
    Some(match name {
        "d2dm" => (360, 2),
        "d2dms" => (360, 3),
        "g2gm" => (400, 2),
        "g2gms" => (400, 3),
        "h2hm" => (24, 2),
        "h2hms" => (24, 3),
        _ => return None,
    })
}

/// `d2dm(x, d, m[, rnd])`: `mod(x, turn, rnd)`, and its whole units and 60ths.
/// Each part but the last is cut towards zero.
pub fn split_angle(it: &Interp, name: &str, a: &[Value]) -> Result<(Num, Vec<Num>), String> {
    let (turn, parts) = split_shape(name).ok_or("not an angle split")?;
    argc_range(name, a, 1, 2)?;
    let x = n(a, 0)?;
    let turn = Num::from_integer(BigInt::from(turn));
    let mode = mode_arg(name, a, 1, config_mode(it, "mod"))?;
    let reduced = x - number::appr(x, &turn, mode);
    let sixty = Num::from_integer(BigInt::from(60));
    let mut rest = reduced.clone();
    let mut out = Vec::with_capacity(parts);
    for _ in 1..parts {
        let whole = rest.trunc();
        rest = (rest - &whole) * &sixty;
        out.push(whole);
    }
    out.push(rest);
    Ok((reduced, out))
}

fn f_d2dm(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("d2dm", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 360, 1)))
}

fn f_d2dms(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("d2dms", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 360, 2)))
}

fn f_g2gm(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("g2gm", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 400, 1)))
}

fn f_g2gms(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("g2gms", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 400, 2)))
}

fn f_h2hm(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("h2hm", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 24, 1)))
}

fn f_h2hms(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("h2hms", a, 1)?;
    Ok(Value::List(split_units(n(a, 0)?, 24, 2)))
}

// x + m/60 (+ s/3600): recombine split units, as `mod(total, turn, rnd)`.
// Degrees, gradians and hours wrap to one full turn.
fn recombine(
    it: &Interp,
    a: &[Value],
    name: &str,
    units: usize,
    turn: i64,
) -> Result<Value, String> {
    argc_range(name, a, units, units + 1)?;
    let sixty = Num::from_integer(BigInt::from(60));
    let mut total = n(a, 0)?.clone();
    total += &(n(a, 1)? / &sixty);
    if units == 3 {
        total += &(n(a, 2)? / &(&sixty * &sixty));
    }
    let turn = Num::from_integer(BigInt::from(turn));
    let mode = mode_arg(name, a, units, config_mode(it, "mod"))?;
    Ok(Value::Number(&total - number::appr(&total, &turn, mode)))
}

fn f_dm2d(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "dm2d", 2, 360)
}

fn f_dms2d(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "dms2d", 3, 360)
}

fn f_gm2g(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "gm2g", 2, 400)
}

fn f_gms2g(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "gms2g", 3, 400)
}

fn f_hm2h(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "hm2h", 2, 24)
}

fn f_hms2h(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    recombine(it, a, "hms2h", 3, 24)
}

fn f_r2g(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    convert_angle(it, "r2g", a, 200, 1, -1)
}

// near(x, y [, eps]): -1 if |x-y| < eps, 0 if == eps, 1 if > eps
fn f_near(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("near", a, 2, 3)?;
    let x = n(a, 0)?;
    let y = n(a, 1)?;
    let eps = if a.len() == 3 {
        n(a, 2)?.abs()
    } else {
        it.epsilon()
    };
    let diff = (x - y).abs();
    let sign: i64 = match diff.cmp(&eps) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(sign))))
}

// ---- Number theory & math (upstream-parity batch B5) ----

// frem(x, y): remove all factors of y from x (x with every power of y divided out)
fn f_frem(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("frem", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;
    let y_abs = y.abs();
    if y_abs <= BigInt::from(1) {
        return Ok(Value::Number(Num::from_integer(x.abs())));
    }
    let mut r = x.abs();
    if r.is_zero() {
        return Ok(Value::Number(Num::zero()));
    }
    while (&r % &y_abs).is_zero() {
        r /= &y_abs;
    }
    Ok(Value::Number(Num::from_integer(r)))
}

// lcmfact(n): lcm of 1..n
fn f_lcmfact(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("lcmfact", a, 1)?;
    let n_val = int(a, 0)?.to_i64().ok_or("lcmfact: n too large")?;
    if n_val < 1 {
        return Err("lcmfact: n must be at least 1".to_string());
    }
    if n_val > 100_000 {
        return Err("lcmfact: n too large".to_string());
    }
    let mut acc = BigInt::from(1);
    for k in 2..=n_val {
        let k = BigInt::from(k);
        let g = number::gcd_int(&acc, &k);
        acc = &acc / &g * &k;
    }
    Ok(Value::Number(Num::from_integer(acc)))
}

// pfact(n): product of primes <= n (primorial)
fn f_pfact(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("pfact", a, 1)?;
    let n_val = int(a, 0)?.to_u64().ok_or("pfact: n out of range")?;
    if n_val > 1_000_000 {
        return Err("pfact: n too large".to_string());
    }
    let mut acc = BigInt::from(1);
    for k in 2..=n_val {
        if is_prime(k) {
            acc *= BigInt::from(k);
        }
    }
    Ok(Value::Number(Num::from_integer(acc)))
}

// pix(n): number of primes <= n
fn f_pix(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("pix", a, 1, 2)?;
    let n = n(a, 0)?;
    let limit = BigInt::from(1u64 << 32);
    if !n.is_integer() || *n.numer() >= limit {
        return match a.get(1) {
            Some(err) => Ok(err.clone()),
            None => Err("pix: argument must be an integer below 2^32".to_string()),
        };
    }
    Ok(integer(
        prime_count_up_to(n.numer().to_u64().unwrap_or(0)).into(),
    ))
}

/// The number of primes up to `n`, by Lucy's sieve over the values of `n / i`.
fn prime_count_up_to(n: u64) -> u64 {
    if n < 2 {
        return 0;
    }
    let root = (n as f64).sqrt() as u64;
    let root = if root * root > n { root - 1 } else { root };
    // `small[v]` counts for v <= root, `large[i]` for n / i.
    let mut small: Vec<u64> = (0..=root).map(|v| v.saturating_sub(1)).collect();
    let mut large: Vec<u64> = (0..=root)
        .map(|i| n.checked_div(i).map_or(0, |q| q - 1))
        .collect();
    for p in 2..=root {
        if small[p as usize] == small[p as usize - 1] {
            continue;
        }
        let before = small[p as usize - 1];
        for i in 1..=root.min(n / (p * p)) {
            let d = i * p;
            let smaller = if d <= root {
                large[d as usize]
            } else {
                small[(n / d) as usize]
            };
            large[i as usize] -= smaller - before;
        }
        for v in (p * p..=root).rev() {
            small[v as usize] -= small[(v / p) as usize] - before;
        }
    }
    large[1]
}

// mmin(x, m): residue of x mod m with minimal absolute value
fn f_mmin(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mmin", a, 2)?;
    // calc's mod(x, m, 16): to the nearest multiple of m.
    let nearest = integer(BigInt::from(16));
    f_mod(it, &[a[0].clone(), a[1].clone(), nearest])
}

// minv(a, m): modular inverse, with the sign `config("mod")` asks for
fn f_minv(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("minv", a, 2)?;
    let (x, m) = (int(a, 0)?, int(a, 1)?);
    // As in calc, 0 says that there is no inverse.
    let zero = integer(BigInt::from(0));
    let size = m.abs();
    if m.is_zero() {
        return Ok(if x.abs().is_one() { a[0].clone() } else { zero });
    }
    let found = x.mod_floor(&size).extended_gcd(&size);
    if size.is_one() || !found.gcd.is_one() {
        return Ok(zero);
    }
    let inverse = found.x.mod_floor(&size);
    let below = arguments::below_zero(&inverse, &m, config_mode(it, "mod"));
    Ok(integer(if below { inverse - size } else { inverse }))
}

// meq(a, b, m): 1 if a ≡ b (mod m)
fn f_meq(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("meq", a, 3)?;
    let (difference, m) = (n(a, 0)? - n(a, 1)?, n(a, 2)?);
    Ok(Value::boolean(match m.is_zero() {
        true => difference.is_zero(),
        false => (difference / m).is_integer(),
    }))
}

// mne(a, b, m): 1 if a ≢ b (mod m)
fn f_mne(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mne", a, 3)?;
    match f_meq(it, a)? {
        Value::Number(v) => Ok(Value::boolean(v.is_zero())),
        _ => unreachable!(),
    }
}

// power(x, y [, eps]): x^y; non-integer exponents via exp(y ln x) to epsilon
fn f_power(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("power", a, 2, 3)?;
    let eps = match a.get(2) {
        Some(_) => n(a, 2)?.abs(),
        None => it.epsilon(),
    };
    if eps.is_zero() {
        return Err("power: eps must not be zero".to_string());
    }
    let (x, y) = (parts("power", &a[0])?, parts("power", &a[1])?);
    let mode = config_mode(it, "triground");
    crate::calc::complex::power(&x, &y, &eps, mode).map(from_parts)
}

// poly: poly(coeff_list, x) evaluates sum(c[i]*x^i);
// poly(a_n, ..., a_0, x) evaluates with a_n the highest-order coefficient
/// The polynomial with these coefficients at the first variable, or at 0 when
/// there is none left.
fn poly_of(it: &mut Interp, coefficients: &[Value], variables: &[Value]) -> Result<Value, String> {
    let zero = Value::Number(Num::zero());
    let x = variables.first().unwrap_or(&zero).clone();
    let rest = variables.get(1..).unwrap_or_default();
    let mut sum = zero.clone();
    for c in coefficients.iter().rev() {
        let c = match c {
            Value::List(inner) => poly_of(it, inner, rest)?,
            c => c.clone(),
        };
        sum = it.binary_values(BinOp::Mul, sum, x.clone())?;
        sum = it.binary_values(BinOp::Add, sum, c)?;
    }
    Ok(sum)
}

fn f_poly(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("poly", a, 1, 1024)?;
    // calc's poly(list, x, y, ...): the list holds the constant term first,
    // and a coefficient that is a list is a polynomial in the next variable.
    if let Value::List(items) = &a[0] {
        let mut variables = Vec::new();
        for v in &a[1..] {
            match v {
                Value::List(values) => variables.extend(values.iter().cloned()),
                v => variables.push(v.clone()),
            }
        }
        return poly_of(it, items, &variables);
    }
    // poly(a_0, ..., a_n, x), with a_0 the highest-order coefficient.
    let Some((x, coefficients)) = a.split_last() else {
        return Err("poly: expected coefficients and x".to_string());
    };
    let Some((first, rest)) = coefficients.split_first() else {
        return Ok(x.clone());
    };
    let mut sum = first.clone();
    for c in rest {
        sum = it.binary_values(BinOp::Mul, sum, x.clone())?;
        sum = it.binary_values(BinOp::Add, sum, c.clone())?;
    }
    Ok(sum)
}

// polar(r, theta [, eps]): complex value r*cos(theta) + r*sin(theta)*i
fn f_polar(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("polar", a, 2, 3)?;
    let r = n(a, 0)?;
    let theta = n(a, 1)?;
    let eps = if a.len() == 3 {
        n(a, 2)?.abs()
    } else {
        it.epsilon()
    };
    let mode = config_mode(it, "triground");
    let (re, im) = crate::calc::complex::polar(r, theta, &eps, mode)?;
    if im.is_zero() {
        Ok(Value::Number(re))
    } else {
        Ok(Value::Complex(re, im))
    }
}

// ssq(...): sum of squares of all arguments (lists included)
/// `dp(a, b)` of matrices is handled before the call gets here.
fn f_dp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("dp", a, 2)?;
    Err("dp: needs two matrices".to_string())
}

fn f_ssq(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    fn add(it: &mut Interp, sum: Value, values: &[Value]) -> Result<Value, String> {
        values.iter().try_fold(sum, |sum, v| match v {
            Value::List(items) => add(it, sum, items),
            Value::Null => Ok(sum),
            // calc's error for squaring anything else.
            Value::Str(_) | Value::Hash(_) | Value::File(_) => Err("E_SQUARE".to_string()),
            v => {
                let square = it.binary_values(BinOp::Mul, v.clone(), v.clone())?;
                match sum {
                    Value::Null => Ok(square),
                    sum => it.binary_values(BinOp::Add, sum, square),
                }
            }
        })
    }
    argc_range("ssq", a, 1, usize::MAX)?;
    add(it, Value::Null, a)
}

// setbit(x, n [, v]): set (v=1, default) or clear (v=0) bit n of integer x
fn f_setbit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("setbit", a, 2, 3)?;
    if let Value::Str(_) = &a[0] {
        return Err("setbit: needs a variable to change a string".to_string());
    }
    let x = int(a, 0)?;
    let bit = int(a, 1)?.to_u64().ok_or("setbit: bit out of range")?;
    if bit > 1_000_000 {
        return Err("setbit: bit out of range".to_string());
    }
    let v = if a.len() == 3 {
        let v = int(a, 2)?;
        !v.is_zero()
    } else {
        true
    };
    let mask = BigInt::from(1) << bit;
    let result = if v { x | mask } else { x & !mask };
    Ok(Value::Number(Num::from_integer(result)))
}

// randombit([n]): integer made of n random bits (default 1)
fn f_randombit(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("randombit", a, 0, 1)?;
    let count = match a.len() {
        0 => BigInt::from(1),
        _ => int(a, 0)?,
    };
    let size = count.magnitude().to_u64().filter(|&n| n <= MAX_RANDOM_BITS);
    let size = size.ok_or("randombit: count too large")?;
    // A negative count skips that many bits and returns how many.
    if count.is_negative() {
        it.blum.skip(size);
        return Ok(integer(-count));
    }
    Ok(integer(it.blum.bits(size)))
}

// Simple primality test (trial division for small primes, then test a few bases)
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n.is_multiple_of(2) {
        return false;
    }
    for i in (3..=(n as f64).sqrt() as u64 + 1).step_by(2) {
        if n.is_multiple_of(i) {
            return false;
        }
    }
    true
}

// Bitwise AND
fn f_and(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("and", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;
    Ok(Value::Number(Num::from_integer(&x & &y)))
}

// Bitwise OR
fn f_or(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("or", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;
    Ok(Value::Number(Num::from_integer(&x | &y)))
}

fn f_xor(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let first = a.first().ok_or("xor: expects at least 1 argument")?;
    let kind = std::mem::discriminant(first);
    if a.iter().any(|v| std::mem::discriminant(v) != kind) {
        return Err("E_XOR_1".to_string());
    }
    if !matches!(first, Value::Number(_) | Value::Str(_)) {
        return Err("E_XOR_2".to_string());
    }
    a[1..].iter().try_fold(first.clone(), |out, v| {
        it.binary_values(BinOp::BitXor, out, v.clone())
    })
}

// Bitwise complement (two's complement for negative numbers)
fn f_comp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("comp", a, 1)?;
    let x = int(a, 0)?;
    Ok(Value::Number(Num::from_integer(!&x)))
}

// Left shift
fn f_lshift(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("lshift", a, 2)?;
    let x = int(a, 0)?;
    let shift = int(a, 1)?;
    let shift_u32 = shift.to_u32().ok_or("shift amount too large")?;
    Ok(Value::Number(Num::from_integer(&x << shift_u32)))
}

// Right shift
fn f_rshift(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rshift", a, 2)?;
    let x = int(a, 0)?;
    let shift = int(a, 1)?;
    let shift_u32 = shift.to_u32().ok_or("shift amount too large")?;
    Ok(Value::Number(Num::from_integer(&x >> shift_u32)))
}

// Test if bit n is set
fn f_bit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("bit", a, 2)?;
    let position = int(a, 1)?.to_i64().ok_or("bit position too large")?;
    let is_set = match &a[0] {
        // In a string, bit 0 is the low bit of the first byte.
        Value::Str(s) => {
            let byte = usize::try_from(position / 8)
                .ok()
                .filter(|_| position >= 0)
                .and_then(|i| crate::octets::bytes(s).get(i).copied());
            match byte {
                Some(byte) => byte >> (position % 8) & 1 == 1,
                None => return Ok(Value::Null),
            }
        }
        _ => {
            if position.unsigned_abs() > 10_000_000 {
                return Err("bit position too large".to_string());
            }
            // Test the integer part of x / 2^position.
            let x = n(a, 0)?;
            let scale = Num::from_integer(BigInt::from(1) << position.unsigned_abs());
            let shifted = if position >= 0 { x / scale } else { x * scale };
            shifted.to_integer().magnitude().bit(0)
        }
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(u8::from(
        is_set,
    )))))
}

// Position of highest set bit (most significant bit)
fn f_highbit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("highbit", a, 1)?;
    if let Value::Str(s) = &a[0] {
        let octets = crate::octets::bytes(s);
        let at = octets.iter().rposition(|&b| b != 0);
        let bit = at.map_or(-1, |i| {
            let byte = octets[i];
            i as i64 * 8 + 7 - byte.leading_zeros() as i64
        });
        return Ok(integer(BigInt::from(bit)));
    }
    let x = int(a, 0)?;
    // The sign is ignored; zero has no bits.
    let bits = x.magnitude().bits() as i64;
    Ok(integer(BigInt::from(bits - 1)))
}

// Position of lowest set bit (least significant bit)
fn f_lowbit(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("lowbit", a, 1)?;
    if let Value::Str(s) = &a[0] {
        let octets = crate::octets::bytes(s);
        let at = octets.iter().position(|&b| b != 0);
        let bit = at.map_or(-1, |i| {
            let byte = octets[i];
            i as i64 * 8 + byte.trailing_zeros() as i64
        });
        return Ok(integer(BigInt::from(bit)));
    }
    let x = int(a, 0)?;
    if x.is_zero() {
        return Ok(Value::Number(Num::from_integer(BigInt::from(-1))));
    }
    // Find position of lowest set bit
    let mut pos = 0i64;
    let mut val = if x.is_negative() { -&x } else { x };
    while (&val & BigInt::from(1)).is_zero() {
        val >>= 1;
        pos += 1;
    }
    Ok(Value::Number(Num::from_integer(BigInt::from(pos))))
}

// Count of set bits (population count / Hamming weight)
fn f_fcnt(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("fcnt", a, 1, 2)?;
    let mut x = int(a, 0)?;
    // calc's fcnt(x, f): how many times f divides x.
    if a.len() == 2 {
        let factor = int(a, 1)?.abs();
        let mut count = 0u64;
        if !x.is_zero() && factor > BigInt::from(1) {
            while (&x % &factor).is_zero() {
                x /= &factor;
                count += 1;
            }
        }
        return Ok(integer(BigInt::from(count)));
    }
    // With one argument, an extension: the number of set bits.
    if x.is_negative() {
        return Err("fcnt: undefined for negative numbers".to_string());
    }
    let ones: u64 = x
        .magnitude()
        .iter_u64_digits()
        .map(|d| u64::from(d.count_ones()))
        .sum();
    Ok(integer(BigInt::from(ones)))
}

// Number of digits in given base
fn f_digits(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("digits", a, 1, 2)?;
    // Count the digits of the integer part, ignoring the sign.
    let x = n(a, 0)?.to_integer().abs();
    let base = match a.len() {
        2 => int(a, 1)?.abs(),
        _ => BigInt::from(10),
    };
    if base < BigInt::from(2) {
        return Err("digits: base must be at least 2".to_string());
    }
    let mut count = 1u64;
    let mut rest = x / &base;
    while !rest.is_zero() {
        rest /= &base;
        count += 1;
    }
    Ok(integer(BigInt::from(count)))
}

// Create a list from arguments
fn f_list(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    Ok(Value::List(a.to_vec()))
}

// Get size of a list
fn f_size(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("size", a, 1)?;
    let size = match &a[0] {
        Value::Null => 0,
        Value::Block(b) => b.len(),
        Value::Number(_)
        | Value::Complex(..)
        | Value::Sha1(_)
        | Value::Pointer(_)
        | Value::Literal(_)
        | Value::Rand(_) => 1,
        Value::Str(s) => crate::octets::bytes(s).len(),
        Value::List(items) => items.len(),
        Value::Hash(map) => map.len(),
        Value::File(_) => {
            let idx = fd_index("size", it, fd_arg("size", a)?)?;
            std::fs::metadata(&it.open_files[idx].0)
                .map_err(|e| format!("size: {e}"))?
                .len() as usize
        }
        // Matrices and objects are handled before the call gets here.
        _ => return Err("size: unsupported value".to_string()),
    };
    Ok(integer(BigInt::from(size)))
}

// Append item(s) to a list (mutates in-place and returns the list)
fn f_append(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("append", a, 2, 100)?;
    match a[0].clone() {
        Value::List(mut items) => {
            for v in &a[1..] {
                items.push(v.clone());
            }
            Ok(Value::List(items))
        }
        _ => Err("append() requires a list as first argument".to_string()),
    }
}

// Get the first item of a list
fn f_first(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("first", a, 1)?;
    match &a[0] {
        Value::List(items) => items.first().cloned().ok_or("list is empty".to_string()),
        _ => Err("first() requires a list".to_string()),
    }
}

// Get the last item of a list
fn f_last(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("last", a, 1)?;
    match &a[0] {
        Value::List(items) => items.last().cloned().ok_or("list is empty".to_string()),
        _ => Err("last() requires a list".to_string()),
    }
}

// Get a sublist (slice)
fn f_slice(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("slice", a, 2, 3)?;
    match &a[0] {
        Value::List(items) => {
            let start_num = n(a, 1)?;
            if !start_num.is_integer() {
                return Err("start index must be an integer".to_string());
            }
            let start = start_num.numer();
            let start_idx = if start < &BigInt::from(0) {
                let len = items.len() as i64;
                (len + start.to_i64().unwrap_or(0)) as usize
            } else {
                start.to_usize().unwrap_or(0)
            };

            let end_idx = if a.len() == 3 {
                let end_num = n(a, 2)?;
                if !end_num.is_integer() {
                    return Err("end index must be an integer".to_string());
                }
                let end = end_num.numer();
                if end < &BigInt::from(0) {
                    let len = items.len() as i64;
                    (len + end.to_i64().unwrap_or(0)) as usize
                } else {
                    end.to_usize().unwrap_or(items.len())
                }
            } else {
                items.len()
            };

            let result: Vec<Value> = items
                .iter()
                .skip(start_idx)
                .take(end_idx.saturating_sub(start_idx))
                .cloned()
                .collect();
            Ok(Value::List(result))
        }
        _ => Err("slice() requires a list".to_string()),
    }
}

// Phase 7: String Operations

// Extract substring from string
fn f_substr(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("substr", a, 2, 3)?;
    let s = match &a[0] {
        Value::Str(s) => s,
        _ => return Err("substr: first argument must be string".to_string()),
    };
    // Positions start at 1, as in calc; 0 means the same as 1.
    let start = int(a, 1)?.to_usize().ok_or("substr: start out of range")?;
    let len = match a.len() {
        3 => int(a, 2)?.to_usize().ok_or("substr: length out of range")?,
        _ => usize::MAX,
    };
    Ok(Value::Str(
        s.chars().skip(start.saturating_sub(1)).take(len).collect(),
    ))
}

// Convert value to string
fn f_str(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("str", a, 1)?;
    Ok(Value::Str(match &a[0] {
        // A string ends at its first NUL.
        Value::Str(s) => s.split('\0').next().unwrap_or_default().to_string().into(),
        other => other.render(&it.cfg).into(),
    }))
}

// Replace all occurrences of substring
fn f_replace(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("replace", a, 3)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("replace: first argument must be string".to_string()),
    };
    let old = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("replace: second argument must be string".to_string()),
    };
    let new = match &a[2] {
        Value::Str(s) => s.clone(),
        _ => return Err("replace: third argument must be string".to_string()),
    };

    Ok(Value::Str(s.replace(old.as_str(), &new).into()))
}

// Split string by separator into list
fn f_split(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("split", a, 2)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("split: first argument must be string".to_string()),
    };
    let sep = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("split: separator must be string".to_string()),
    };

    let parts: Vec<Value> = if sep.is_empty() {
        s.chars()
            .map(|c| Value::Str(c.to_string().into()))
            .collect()
    } else {
        s.split(sep.as_str())
            .map(|p| Value::Str(p.to_string().into()))
            .collect()
    };
    Ok(Value::List(parts))
}

// Trim whitespace from left
fn f_ltrim(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ltrim", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("ltrim: argument must be string".to_string()),
    };
    Ok(Value::Str(s.trim_start().to_string().into()))
}

// Trim whitespace from right
fn f_rtrim(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rtrim", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("rtrim: argument must be string".to_string()),
    };
    Ok(Value::Str(s.trim_end().to_string().into()))
}

// Trim whitespace from both sides
fn f_trim(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("trim", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("trim: argument must be string".to_string()),
    };
    Ok(Value::Str(s.trim().to_string().into()))
}

// Repeat string n times
fn f_repeat(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("repeat", a, 2)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("repeat: first argument must be string".to_string()),
    };
    let n = int(a, 1)?.to_usize().ok_or("repeat: count out of range")?;

    Ok(Value::Str(s.repeat(n).into()))
}

// Check if string starts with prefix
fn f_startswith(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("startswith", a, 2)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("startswith: first argument must be string".to_string()),
    };
    let prefix = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("startswith: prefix must be string".to_string()),
    };

    Ok(Value::Number(Num::from_integer(BigInt::from(
        if s.starts_with(prefix.as_str()) { 1 } else { 0 },
    ))))
}

// Check if string ends with suffix
fn f_endswith(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("endswith", a, 2)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("endswith: first argument must be string".to_string()),
    };
    let suffix = match &a[1] {
        Value::Str(s) => s.clone(),
        _ => return Err("endswith: suffix must be string".to_string()),
    };

    Ok(Value::Number(Num::from_integer(BigInt::from(
        if s.ends_with(suffix.as_str()) { 1 } else { 0 },
    ))))
}

// Left pad string to width
fn f_lpad(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("lpad", a, 2, 3)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("lpad: first argument must be string".to_string()),
    };
    let width = int(a, 1)?.to_usize().ok_or("lpad: width out of range")?;
    let fill = if a.len() > 2 {
        match &a[2] {
            Value::Str(s) => {
                if s.is_empty() {
                    ' '
                } else {
                    s.chars().next().unwrap()
                }
            }
            _ => return Err("lpad: fill must be string".to_string()),
        }
    } else {
        ' '
    };

    if s.len() >= width {
        Ok(Value::Str(s))
    } else {
        let padding = fill.to_string().repeat(width - s.len());
        Ok(Value::Str(format!("{}{}", padding, s).into()))
    }
}

// Right pad string to width
fn f_rpad(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("rpad", a, 2, 3)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("rpad: first argument must be string".to_string()),
    };
    let width = int(a, 1)?.to_usize().ok_or("rpad: width out of range")?;
    let fill = if a.len() > 2 {
        match &a[2] {
            Value::Str(s) => {
                if s.is_empty() {
                    ' '
                } else {
                    s.chars().next().unwrap()
                }
            }
            _ => return Err("rpad: fill must be string".to_string()),
        }
    } else {
        ' '
    };

    if s.len() >= width {
        Ok(Value::Str(s))
    } else {
        let padding = fill.to_string().repeat(width - s.len());
        Ok(Value::Str(format!("{}{}", s, padding).into()))
    }
}

// Get ASCII code of character
fn f_ord(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ord", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("ord: argument must be string".to_string()),
    };

    if s.is_empty() {
        Err("ord: string cannot be empty".to_string())
    } else {
        let code = s.chars().next().unwrap() as u32 as i64;
        Ok(Value::Number(Num::from_integer(BigInt::from(code))))
    }
}

// Get character from ASCII code
fn f_chr(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("chr", a, 1)?;
    let code = int(a, 0)?.to_u32().ok_or("chr: code out of range")?;

    match char::from_u32(code) {
        Some(c) => Ok(Value::Str(c.to_string().into())),
        None => Err(format!("chr: invalid Unicode code point: {}", code)),
    }
}

// Swap case of string
fn f_swapcase(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("swapcase", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("swapcase: argument must be string".to_string()),
    };

    let swapped = s
        .chars()
        .map(|c| {
            if c.is_uppercase() {
                c.to_lowercase().to_string()
            } else {
                c.to_uppercase().to_string()
            }
        })
        .collect::<String>();
    Ok(Value::Str(swapped.into()))
}

// Title case string
fn f_title(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("title", a, 1)?;
    let s = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("title: argument must be string".to_string()),
    };

    let mut result = String::new();
    let mut capitalize_next = true;
    for c in s.chars() {
        if c.is_whitespace() {
            result.push(c);
            capitalize_next = true;
        } else if capitalize_next {
            result.push_str(&c.to_uppercase().to_string());
            capitalize_next = false;
        } else {
            result.push_str(&c.to_lowercase().to_string());
        }
    }
    Ok(Value::Str(result.into()))
}

// Phase 8: List Operations

// Sort list in ascending order
fn f_sort(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sort", a, 1)?;
    match &a[0] {
        Value::List(items) => in_order(it, items.clone()).map(Value::List),
        _ => Err("sort: argument must be list".to_string()),
    }
}

/// Values in calc's order, or that of a script's function `precedes`.
pub(crate) fn in_order(it: &mut Interp, values: Vec<Value>) -> Result<Vec<Value>, String> {
    let precedes = it.function("precedes");
    crate::calc::sort::sort(values, |x, y| {
        let (x, y) = (x.bare_ref(), y.bare_ref());
        if let Some(f) = &precedes {
            let answer = it.call_value(f, &[x.clone(), y.clone()])?;
            return Ok(crate::matrix::is_true(&answer));
        }
        if let (Value::Object(_), _) | (_, Value::Object(_)) = (x, y) {
            let less = it.binary_values(BinOp::Lt, x.clone(), y.clone())?;
            return Ok(crate::matrix::is_true(&less));
        }
        Ok(match f_cmp(it, &[x.clone(), y.clone()])? {
            Value::Number(sign) => sign.is_negative(),
            Value::Complex(_, sign) => sign.is_negative(),
            _ => crate::calc::sort::kind(x) < crate::calc::sort::kind(y),
        })
    })
}

/// `protect` and its arguments are handled where the variable is known.
fn f_protect(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("protect", a, 1, 3)?;
    Err("E_PROTECT_1".to_string())
}

// Sort list in descending order
fn f_rsort(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rsort", a, 1)?;
    let mut items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("rsort: argument must be list".to_string()),
    };

    items.sort_by(|a, b| match (a, b) {
        (Value::Number(n1), Value::Number(n2)) => n2.cmp(n1),
        (Value::Str(s1), Value::Str(s2)) => s2.cmp(s1),
        (Value::Number(_), Value::Str(_)) => std::cmp::Ordering::Greater,
        (Value::Str(_), Value::Number(_)) => std::cmp::Ordering::Less,
        (Value::Null, Value::Null) => std::cmp::Ordering::Equal,
        (Value::Null, _) => std::cmp::Ordering::Greater,
        (_, Value::Null) => std::cmp::Ordering::Less,
        _ => std::cmp::Ordering::Equal,
    });
    Ok(Value::List(items))
}

// Reverse list order
fn f_reverse_list(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("reverse", a, 1)?;
    let mut items = match &a[0] {
        Value::List(items) => items.clone(),
        Value::Str(text) => {
            let mut octets = crate::octets::bytes(text);
            octets.reverse();
            return Ok(Value::Str(crate::octets::string(&octets).into()));
        }
        _ => return Err("reverse: argument must be list".to_string()),
    };

    items.reverse();
    Ok(Value::List(items))
}

// Remove duplicates from list
fn f_unique(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("unique", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("unique: argument must be list".to_string()),
    };

    let mut unique_items = Vec::new();
    for item in items {
        if !unique_items.iter().any(|x| x == &item) {
            unique_items.push(item);
        }
    }
    Ok(Value::List(unique_items))
}

// Find minimum value in list
fn f_min_list(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    extreme(it, "min", a, false)
}

/// calc's `min` and `max`: of lists that of their items, of objects what
/// `TYPE_min` or `TYPE_max` gives or else the object.
fn extreme(it: &mut Interp, name: &str, a: &[Value], listed: bool) -> Result<Value, String> {
    let mut best = Value::Null;
    for value in a {
        let term = match value {
            Value::List(items) => extreme(it, name, items, true)?,
            Value::Object(_) => crate::matrix::user_op(it, name, std::slice::from_ref(value))
                .unwrap_or_else(|| Ok(value.clone()))?,
            other => other.clone(),
        };
        if matches!(best, Value::Null) {
            best = term;
            continue;
        }
        match term {
            Value::Null => continue,
            Value::Error(_) if !listed => return Ok(term),
            _ => {}
        }
        let pair = [best, term];
        let order = match pair.iter().any(|v| matches!(v, Value::Object(_))) {
            true => crate::matrix::required(it, "rel", &pair)?,
            false => f_cmp(it, &pair)?,
        };
        let [first, second] = pair;
        let Value::Number(order) = order else {
            let list = if listed { "LIST" } else { "" };
            return Err(format!("E_{list}{}", name.to_uppercase()));
        };
        let replaces = match name {
            "min" => order.is_positive(),
            _ => order.is_negative(),
        };
        best = if replaces { second } else { first };
    }
    Ok(best)
}

// Find maximum value in list
fn f_max_list(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    extreme(it, "max", a, false)
}

// Sum all numeric elements in list
fn f_sum_list(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    fn add(it: &mut Interp, sum: Value, values: &[Value]) -> Result<Value, String> {
        values.iter().try_fold(sum, |sum, v| match (sum, v) {
            (sum, Value::List(items)) => add(it, sum, items),
            (sum, Value::Null) => Ok(sum),
            (sum, v) => {
                let own = match v {
                    Value::Object(_) => crate::matrix::user_op(it, "sum", std::slice::from_ref(v)),
                    _ => None,
                };
                let v = own.unwrap_or_else(|| Ok(v.clone()))?;
                match sum {
                    Value::Null => Ok(v),
                    sum => it.binary_values(BinOp::Add, sum, v),
                }
            }
        })
    }
    // Strings join, as with `+`.
    add(it, Value::Null, a)
}

// Multiply all numeric elements in list
fn f_product(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("product", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("product: argument must be list".to_string()),
    };

    let mut total = Num::from_integer(BigInt::from(1));
    for item in items {
        if let Value::Number(n) = item {
            total = &total * &n;
        }
    }
    Ok(Value::Number(total))
}

// ---- List/struct ops (upstream-parity batch B6) ----

fn list_arg<'a>(name: &str, a: &'a [Value], i: usize) -> Result<&'a [Value], String> {
    match &a[i] {
        Value::List(items) => Ok(items.as_slice()),
        _ => Err(format!("{}: argument {} must be a list", name, i + 1)),
    }
}

// head(list, n): first n elements
fn f_head(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("head", a, 2)?;
    if let Value::Str(s) = &a[0] {
        return end_of_string(s, int(a, 1)?, false);
    }
    let items = list_arg("head", a, 0)?;
    Ok(end_of_list(items, int(a, 1)?, false))
}

/// The first or last `|n|` items of a list, reversed when `n < 0`.
fn end_of_list(items: &[Value], n: BigInt, last: bool) -> Value {
    let count = n.abs().to_usize().unwrap_or(usize::MAX).min(items.len());
    let start = if last { items.len() - count } else { 0 };
    let mut items = items[start..start + count].to_vec();
    if n.is_negative() {
        items.reverse();
    }
    Value::List(items)
}

/// The first or last `|n|` octets of a string, reversed when `n < 0`.
fn end_of_string(s: &str, n: BigInt, last: bool) -> Result<Value, String> {
    let mut octets = crate::octets::bytes(s);
    let count = n.abs().to_usize().unwrap_or(usize::MAX).min(octets.len());
    if last {
        octets.drain(..octets.len() - count);
    } else {
        octets.truncate(count);
    }
    if n.is_negative() {
        octets.reverse();
    }
    Ok(Value::Str(crate::octets::string(&octets).into()))
}

// tail(list, n): last n elements
fn f_tail(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tail", a, 2)?;
    if let Value::Str(s) = &a[0] {
        return end_of_string(s, int(a, 1)?, true);
    }
    let items = list_arg("tail", a, 0)?;
    Ok(end_of_list(items, int(a, 1)?, true))
}

// segment(list, start [, end]): elements start..end inclusive (0-based)
fn f_segment(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("segment", a, 2, 3)?;
    if let Value::Str(s) = &a[0] {
        // The same rule as for a list of the octets.
        let octets = crate::octets::bytes(s);
        let mut args = a.to_vec();
        args[0] = Value::List(octets.iter().map(|&b| integer(b.into())).collect());
        let Value::List(part) = f_segment(_it, &args)? else {
            return Err("segment: not a list".to_string());
        };
        let part = part.iter().map(crate::block::octet);
        return Ok(Value::Str(
            crate::octets::string(&part.collect::<Result<Vec<_>, _>>()?).into(),
        ));
    }
    let items = list_arg("segment", a, 0)?;
    // segment(x, n [, m]): elements n to m, reversed when n > m.
    let first = int(a, 1)?;
    let last = match a.len() {
        3 => int(a, 2)?,
        _ => first.clone(),
    };
    let len = BigInt::from(items.len());
    let (low, high) = (
        first.clone().min(last.clone()),
        first.clone().max(last.clone()),
    );
    if high.is_negative() || low >= len {
        return Ok(Value::List(Vec::new()));
    }
    let low = low.to_usize().unwrap_or(0);
    let high = high.min(len - 1).to_usize().unwrap_or(0);
    let mut part = items[low..=high].to_vec();
    if first > last {
        part.reverse();
    }
    Ok(Value::List(part))
}

// makelist(n): list of n nulls
fn f_makelist(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("makelist", a, 1)?;
    let count = int(a, 0)?.to_usize().ok_or("makelist: n out of range")?;
    if count > 10_000_000 {
        return Err("makelist: n too large".to_string());
    }
    Ok(Value::List(vec![Value::Null; count]))
}

// select(list, f): elements for which f(element) is nonzero
fn f_select(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("select", a, 2)?;
    let items = list_arg("select", a, 0)?.to_vec();
    let func = a[1].clone();
    let mut out = Vec::new();
    for item in items {
        let keep = match it.call_value(&func, std::slice::from_ref(&item))? {
            Value::Number(v) => !v.is_zero(),
            Value::Null => false,
            _ => true,
        };
        if keep {
            out.push(item);
        }
    }
    Ok(Value::List(out))
}

/// The elements of the list or matrix that comes first.
fn elements(name: &str, a: &[Value]) -> Result<Vec<Value>, String> {
    match a.first() {
        Some(Value::Matrix(m)) => Ok(m.data.clone()),
        _ => Ok(list_arg(name, a, 0)?.to_vec()),
    }
}

// forall(list, f): call f on every element (for side effects); returns null
fn f_forall(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("forall", a, 2)?;
    let items = elements("forall", a)?;
    let func = a[1].clone();
    for item in items {
        it.call_value(&func, &[item])?;
    }
    Ok(Value::Null)
}

// modify(list, f): list of f(element) (upstream modifies in place; we return the new list)
fn f_modify(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("modify", a, 2)?;
    let items = list_arg("modify", a, 0)?.to_vec();
    let func = a[1].clone();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(it.call_value(&func, &[item])?);
    }
    Ok(Value::List(out))
}

// search(a, b[, c[, d]]): the first index in [c, d) where b is found
fn f_search(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    search(it, "search", a, false)
}

// rsearch(a, b[, c[, d]]): the last such index
fn f_rsearch(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    search(it, "rsearch", a, true)
}

/// A search bound argument; calc counts a negative one from the end.
fn search_bound(name: &str, v: Option<&Value>) -> Result<Option<i64>, String> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) if n.is_integer() => n
            .numer()
            .to_i64()
            .map(Some)
            .ok_or(format!("{name}: index out of range")),
        _ => Err(format!("{name}: index must be an integer")),
    }
}

/// calc's `search` and `rsearch` over a list, matrix, association, string or
/// file. A user function `accept(item, b)` replaces the equality test.
fn search(it: &mut Interp, name: &str, a: &[Value], backwards: bool) -> Result<Value, String> {
    argc_range(name, a, 2, 4)?;
    let c = search_bound(name, a.get(2))?;
    let d = search_bound(name, a.get(3))?;
    let file = match a[0] {
        Value::File(_) => Some(fd_index(name, it, fd_arg(name, a)?)?),
        _ => None,
    };
    // Text is searched for a substring, anything else for an element.
    let text = match (&a[0], file) {
        (_, Some(idx)) if it.file_modes[idx].read => {
            Some(std::fs::read(&it.open_files[idx].0).map_err(|e| format!("{name}: {e}"))?)
        }
        (_, Some(_)) => Some(Vec::new()),
        (Value::Str(s), None) => Some(s.clone().into_bytes()),
        _ => None,
    };
    let items: Vec<Value> = match &a[0] {
        Value::List(items) => items.clone(),
        Value::Matrix(m) => m.data.clone(),
        Value::Hash(map) => map.values().cloned().collect(),
        _ if text.is_some() => Vec::new(),
        _ => return Err(format!("{name}: argument 1 cannot be searched")),
    };
    let size = text.as_ref().map_or(items.len(), Vec::len) as i64;
    let needle = match (&text, &a[1]) {
        (Some(_), Value::Str(s)) => s.as_bytes(),
        (Some(_), _) => return Err(format!("{name}: argument 2 must be a string")),
        _ => &[],
    };
    if file.is_some_and(|idx| !it.file_modes[idx].read) {
        return Err(format!("E_{}_6", name.to_uppercase()));
    }
    // The first position past the last at which a match could start.
    let width = if text.is_some() {
        needle.len() as i64
    } else {
        1
    };
    let position = file.map(|idx| it.open_files[idx].1 as i64);
    let adjust = |i: i64| if i < 0 { (i + size).max(0) } else { i };
    // rsearch with no `d` looks at `c` and below.
    let downward = backwards && a.len() < 4;
    let low = match c {
        Some(c) if !downward => adjust(c),
        None if !downward && (a.len() == 2 || d.is_some()) => position.unwrap_or(0),
        _ => 0,
    };
    let end = match d {
        Some(d) if d <= 0 => (d + size).max(0),
        Some(d) => d,
        None if a.len() == 4 => position.unwrap_or(size),
        None => size,
    };
    let high = if downward {
        let start = match c {
            Some(c) => adjust(c),
            None if a.len() == 2 => position.unwrap_or(size),
            None => size,
        };
        start.min(size - width)
    } else {
        end.min(size) - width
    };
    let accept = it.function("accept").filter(|_| text.is_none());
    let mut found = None;
    let mut at = if backwards { high } else { low };
    while at >= low && at <= high {
        let i = at as usize;
        let hit = match (&text, &accept) {
            (Some(text), _) => text[i..].starts_with(needle),
            (None, Some(f)) => {
                let result = it.call_value(f, &[items[i].clone(), a[1].clone()])?;
                crate::matrix::is_true(&result)
            }
            (None, None) => items[i] == a[1],
        };
        if hit {
            found = Some(at);
            break;
        }
        at += if backwards { -1 } else { 1 };
    }
    // Leave a file where calc would: after or at the end of a match.
    if let Some(idx) = file {
        let next = match found {
            Some(at) if backwards => Some((at + width - i64::from(width > 0)).max(0)),
            Some(at) => Some(at + width),
            None if low > high => None,
            None if backwards => Some(low),
            None => Some(high + 1),
        };
        if let Some(next) = next {
            it.open_files[idx].1 = next as u64;
        }
    }
    Ok(found.map_or(Value::Null, |i| integer(i.into())))
}

// copy(src, dst): dst with the leading elements replaced by src's elements
// (upstream copies via out-parameter; values are immutable here, so we return it)

// cmp(a, b): -1/0/1 for numbers and strings; lists compare lexicographically
fn f_cmp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cmp", a, 2)?;
    let sign = |x: &Num, y: &Num| Num::from_integer(BigInt::from(x.cmp(y) as i64));
    let parts = |v: &Value| match v {
        Value::Number(n) => Some((n.clone(), Num::zero())),
        Value::Complex(r, i) => Some((r.clone(), i.clone())),
        _ => None,
    };
    if let (Some((xr, xi)), Some((yr, yi))) = (parts(&a[0]), parts(&a[1])) {
        let (re, im) = (sign(&xr, &yr), sign(&xi, &yi));
        return Ok(match im.is_zero() {
            true => Value::Number(re),
            false => Value::Complex(re, im),
        });
    }
    // calc gives null for values that have no order.
    match cmp_values(&a[0], &a[1]) {
        Ok(ord) => Ok(Value::Number(Num::from_integer(BigInt::from(ord)))),
        Err(_) => Ok(Value::Null),
    }
}

fn cmp_values(x: &Value, y: &Value) -> Result<i64, String> {
    match (x, y) {
        (Value::Number(p), Value::Number(q)) => Ok(match p.cmp(q) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }),
        (Value::Str(p), Value::Str(q)) => Ok(p.cmp(q) as i64),
        (Value::Null, Value::Null) => Ok(0),
        (Value::List(p), Value::List(q)) => {
            for (pi, qi) in p.iter().zip(q.iter()) {
                let ord = cmp_values(pi, qi)?;
                if ord != 0 {
                    return Ok(ord);
                }
            }
            Ok(match p.len().cmp(&q.len()) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })
        }
        _ => Err("cmp: values are not comparable".to_string()),
    }
}

// swap(a, b): [b, a] (upstream swaps two lvalues; builtins here receive
// values, so the swapped pair is returned as a list)
fn f_swap(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("swap", a, 2)?;
    // Two variables are exchanged before the call gets here.
    Err("E_SWAP_3".to_string())
}

// test(x): 1 if x is "true" (nonzero / nonempty), else 0
fn f_test(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("test", a, 1)?;
    Ok(Value::boolean(it.test_value(&a[0])?))
}

// null(): the null value
fn f_null(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    // Its arguments are evaluated for what they do.
    let _ = a;
    Ok(Value::Null)
}

// Find index of value in list
fn f_find(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("find", a, 2)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("find: first argument must be list".to_string()),
    };
    let search_val = &a[1];

    for (i, item) in items.iter().enumerate() {
        if item == search_val {
            return Ok(Value::Number(Num::from_integer(BigInt::from(i as i64))));
        }
    }
    Ok(Value::Number(Num::from_integer(BigInt::from(-1))))
}

// Check if list contains value
fn f_contains_list(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("contains", a, 2)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("contains: first argument must be list".to_string()),
    };
    let search_val = &a[1];

    let found = items.iter().any(|item| item == search_val);
    Ok(Value::Number(Num::from_integer(BigInt::from(if found {
        1
    } else {
        0
    }))))
}

// Count occurrences of value in list

// Flatten nested list
fn f_flatten(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("flatten", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("flatten: argument must be list".to_string()),
    };

    let mut result = Vec::new();
    for item in items {
        match item {
            Value::List(inner) => result.extend(inner),
            other => result.push(other),
        }
    }
    Ok(Value::List(result))
}

// Combine two lists (zip)
fn f_zip(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("zip", a, 2)?;
    let list1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("zip: first argument must be list".to_string()),
    };
    let list2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("zip: second argument must be list".to_string()),
    };

    let mut result = Vec::new();
    let len = std::cmp::min(list1.len(), list2.len());
    for i in 0..len {
        result.push(Value::List(vec![list1[i].clone(), list2[i].clone()]));
    }
    Ok(Value::List(result))
}

// Create range of numbers
fn f_range(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("range", a, 2, 3)?;
    let start = int(a, 0)?.to_i64().ok_or("range: start out of range")?;
    let end = int(a, 1)?.to_i64().ok_or("range: end out of range")?;
    let step = if a.len() > 2 {
        int(a, 2)?.to_i64().ok_or("range: step out of range")?
    } else {
        1
    };

    if step == 0 {
        return Err("range: step cannot be zero".to_string());
    }

    let mut result = Vec::new();
    if step > 0 {
        let mut current = start;
        while current <= end {
            result.push(Value::Number(Num::from_integer(BigInt::from(current))));
            current += step;
        }
    } else {
        let mut current = start;
        while current >= end {
            result.push(Value::Number(Num::from_integer(BigInt::from(current))));
            current += step;
        }
    }
    Ok(Value::List(result))
}

// Phase 9: Variable/Scope Management

// List all global variables
fn f_vars(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("vars", a, 0)?;
    let mut names = Vec::new();
    for key in it
        .global_vars
        .keys()
        .filter(|key| *key != "." && !key.contains('\0'))
    {
        names.push(Value::Str(key.clone().into()));
    }
    names.sort_by(|a, b| match (a, b) {
        (Value::Str(s1), Value::Str(s2)) => s1.cmp(s2),
        _ => std::cmp::Ordering::Equal,
    });
    Ok(Value::List(names))
}

// Check if variable is defined
/// `isdefined(name)`: 1 for a builtin, 2 for a user function, 0 otherwise.
fn f_isdefined(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("isdefined", a, 1)?;
    let name = str_arg("isdefined", a, 0)?;
    let kind = if it.functions.contains_key(name) {
        2
    } else {
        i64::from(it.builtins.contains_key(name))
    };
    Ok(Value::Number(Num::from_integer(BigInt::from(kind))))
}

fn f_defined(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("defined", a, 1)?;
    let name = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("defined: argument must be string".to_string()),
    };

    let exists = it.global_vars.contains_key(name.as_str())
        || it.functions.contains_key(name.as_str())
        || it
            .scope_stack
            .iter()
            .rev()
            .any(|scope| scope.contains_key(name.as_str()));
    Ok(Value::Number(Num::from_integer(BigInt::from(if exists {
        1
    } else {
        0
    }))))
}

// Delete/undefine a variable
fn f_undefine(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("undefine", a, 1)?;
    let name = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("undefine: argument must be string".to_string()),
    };

    it.global_vars.remove(name.as_str());
    it.functions.remove(name.as_str());
    Ok(Value::Number(Num::zero()))
}

// Alias for undefine
fn f_del(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    f_undefine(it, a)
}

// Get type name of value
fn f_type_name(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("type", a, 1)?;
    let type_str = match a[0].bare_ref() {
        Value::Guarded(_) => "guarded", // never outermost here
        Value::Number(_) => "number",
        Value::Complex(_, _) => "complex",
        Value::Str(_) => "string",
        Value::List(_) => "list",
        Value::Function(_, _) => "function",
        Value::Hash(_) => "hash",
        Value::Settings(_) => "config",
        Value::Block(_) => "block",
        Value::Pointer(_) | Value::Literal(_) => "pointer",
        Value::Rand(_) => "rand",
        Value::Random(_) => "random",
        Value::File(_) => "file",
        Value::Sha1(_) => "hash state",
        Value::Matrix(_) => "matrix",
        Value::Object(_) => "object",
        Value::Null => "null",
        Value::Error(_) => "error",
    };
    Ok(Value::Str(type_str.to_string().into()))
}

// Get size representation of value
// memsize(x): `sizeof` and the port's own overhead for holding the value
fn f_memsize(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("memsize", a, 1)?;
    let overhead = std::mem::size_of::<Value>() as u64;
    Ok(integer(BigInt::from(storage_size(&a[0]) + overhead)))
}

// name(x): the name of a named block or open file, otherwise null
fn f_name(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("name", a, 1)?;
    let name = match &a[0] {
        Value::Block(b) => b.named.as_ref().map(|(_, name)| name.to_string()),
        Value::File(0) => Some("(stdin)".to_string()),
        Value::File(1) => Some("(stdout)".to_string()),
        Value::File(2) => Some("(stderr)".to_string()),
        Value::File(fd) => fd_index("name", it, *fd)
            .ok()
            .map(|i| it.open_files[i].0.clone()),
        _ => None,
    };
    Ok(name.map_or(Value::Null, Value::text))
}

// calclevel(): how many functions and `eval`s are running
fn f_calclevel(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("calclevel", a, 0)?;
    Ok(integer(BigInt::from(it.frames.len())))
}

// inputlevel(): how many files and `eval` strings are being read
fn f_inputlevel(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("inputlevel", a, 0)?;
    Ok(integer(BigInt::from(it.input_level())))
}

fn f_calcpath(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("calcpath", a, 0)?;
    Ok(Value::Str(Interp::calcpath().into()))
}

// saveval(x): whether values go on becoming `.`
fn f_saveval(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("saveval", a, 1)?;
    it.saving = it.test_value(&a[0])?;
    Ok(Value::Null)
}

fn f_sizeof(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("sizeof", a, 1)?;
    Ok(Value::Number(Num::from_integer(BigInt::from(
        storage_size(&a[0]),
    ))))
}

/// Bytes of value storage as calc counts them: 32-bit words per number, none
/// for the shared values 0, 1 and -1, and the trailing NUL of a string.
fn storage_size(v: &Value) -> u64 {
    fn int_size(i: &BigInt) -> u64 {
        match i.bits() {
            0 | 1 => 0,
            bits => bits.div_ceil(32) * 4,
        }
    }
    fn num_size(x: &Num) -> u64 {
        let denom = if x.is_integer() {
            0
        } else {
            int_size(x.denom())
        };
        int_size(x.numer()) + denom
    }
    match v.bare_ref() {
        Value::Guarded(_) => 0, // never outermost here
        Value::Number(x) => num_size(x),
        Value::Complex(re, im) => num_size(re) + num_size(im),
        Value::Str(s) => s.split('\0').next().map_or(0, str::len) as u64 + 1,
        Value::List(items) => items.iter().map(storage_size).sum(),
        Value::Hash(map) | Value::Settings(map) => map.values().map(storage_size).sum(),
        Value::Matrix(m) => m.data.iter().map(storage_size).sum(),
        Value::Block(b) => b.capacity() as u64,
        Value::Pointer(_) | Value::Literal(_) | Value::Rand(_) | Value::Random(_) => 1,
        Value::Object(o) => o.values.iter().map(storage_size).sum(),
        Value::Null | Value::Error(_) | Value::File(_) | Value::Function(_, _) | Value::Sha1(_) => {
            0
        }
    }
}

// List environment variables
fn f_env(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("env", a, 0)?;
    let mut env_list = Vec::new();
    for (key, val) in std::env::vars() {
        let entry = Value::List(vec![Value::Str(key.into()), Value::Str(val.into())]);
        env_list.push(entry);
    }
    Ok(Value::List(env_list))
}

// Dump all state (variables, functions, etc.)
fn f_dump(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("dump", a, 0)?;

    let mut output = String::new();
    output.push_str("=== Global Variables ===\n");
    for (key, val) in it
        .global_vars
        .iter()
        .filter(|(k, _)| *k != "." && !k.contains('\0'))
    {
        output.push_str(&format!("{} = {}\n", key, val.render(&it.cfg)));
    }

    output.push_str("\n=== Configuration ===\n");
    output.push_str(&format!("epsilon: {}\n", it.cfg.epsilon));
    output.push_str(&format!("display: {}\n", it.cfg.display));
    output.push_str(&format!("ibase: {}\n", it.cfg.ibase));
    output.push_str(&format!("obase: {}\n", it.cfg.obase));

    output.push_str("\n=== Statistics ===\n");
    output.push_str(&format!("Global vars: {}\n", it.variable_count()));
    output.push_str(&format!("Open files: {}\n", it.open_files.len()));
    output.push_str(&format!("Memory blocks: {}\n", it.named_blocks.len()));
    output.push_str(&format!("Stack depth: {}\n", it.eval_stack.len()));

    Ok(Value::Str(output.into()))
}

// Phase 10: I/O & Formatting

// Print with newline
fn f_println(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let mut output = Vec::new();
    for arg in a.iter().filter(|v| !matches!(v, Value::Null)) {
        output.push(it.show(arg)?);
    }
    it.emit(&(output.join(" ") + "\n"));
    Ok(Value::Null)
}

// Put string with newline
fn f_puts(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("puts", a, 1)?;
    let Value::Str(s) = &a[0] else {
        return Err("puts: argument must be string".to_string());
    };
    it.emit(&format!("{s}\n"));
    Ok(Value::Null)
}

fn f_getline(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("getline", a, 0)?;
    let line = it.read_terminal("getline", "")?;
    Ok(Value::Str(line.unwrap_or_default().into()))
}

// Read input with prompt
fn f_input(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("input", a, 1)?;
    let line = it.read_terminal("input", str_arg("input", a, 0)?)?;
    Ok(Value::Str(line.unwrap_or_default().into()))
}

/// `prompt(x)`: show `x` and read a line, null at the end of input.
fn f_prompt(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("prompt", a, 1)?;
    let text = it.show(&a[0])?;
    let line = it.read_terminal("prompt", &text)?;
    Ok(line.map_or(Value::Null, Value::text))
}

/// `calc_tty()`: calc puts the terminal back as it needs it. The port sets it
/// for each line it reads, so only the check for a terminal is left.
fn f_calc_tty(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("calc_tty", a, 0)?;
    match std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        true => Ok(Value::Null),
        false => Err("E_TTY".to_string()),
    }
}

/// `stoponerror(n)`: set whether an error ends the program; gives the old value.
fn f_stoponerror(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("stoponerror", a, 0, 1)?;
    let old = it.stop_on_error;
    if !a.is_empty() {
        let new = int(a, 0).ok().and_then(|n| n.to_i32());
        match new.filter(|&n| n >= -1) {
            Some(n) => it.stop_on_error = n.into(),
            None => eprintln!("stoponerror: value out of range, ignored"),
        }
    }
    Ok(integer(old.into()))
}

/// `estr(x)`: text that gives `x` when evaluated.
fn f_estr(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("estr", a, 1)?;
    Ok(Value::Str(crate::value::source_text(&a[0], &it.cfg).into()))
}

/// `access(file, mode)`: null if the file exists and allows `mode`, which is
/// a sum of 4, 2 and 1 or some of `"rwx"`; otherwise the system's error.
fn f_access(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("access", a, 1, 2)?;
    let Value::Str(name) = &a[0] else {
        return Err("E_ACCESS_1".to_string());
    };
    let bad = || "E_ACCESS_2".to_string();
    let mode = match a.get(1) {
        None | Some(Value::Null) => 0,
        Some(Value::Str(letters)) => letters.chars().try_fold(0, |mode, letter| {
            Ok::<_, String>(
                mode | match letter {
                    'r' => 4,
                    'w' => 2,
                    'x' => 1,
                    _ => return Err(bad()),
                },
            )
        })?,
        Some(Value::Number(n)) if n.is_integer() && !n.is_negative() => {
            (n.to_integer() % BigInt::from(8)).to_i32().unwrap_or(0)
        }
        Some(_) => return Err(bad()),
    };
    number::access(name, mode)?;
    Ok(Value::Null)
}

/// calc's formatted output: `%[-][width][.precision]` followed by a
/// conversion. `d`, `f`, `s` and `e` all print the value itself.
fn format_printf(cfg: &crate::config::Config, format: &str, args: &[Value]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let left = chars.next_if_eq(&'-').is_some();
        let width = format_count(&mut chars).unwrap_or(0);
        let precision = chars
            .next_if_eq(&'.')
            .map(|_| format_count(&mut chars).unwrap_or(0));
        chars.next_if_eq(&'l');
        // As in calc, a format that breaks off prints nothing.
        let Some(conversion) = chars.next() else {
            break;
        };
        if !"dfsgercxobn".contains(conversion) {
            // `%%`, and any other letter, stands for itself.
            out.push(conversion);
            continue;
        }
        // As in calc, a conversion with no argument left prints nothing.
        let Some(value) = args.next() else { continue };
        let text = format_value(cfg, conversion, precision, value);
        let pad = " ".repeat(width.saturating_sub(text.chars().count()));
        if left {
            out.push_str(&text);
            out.push_str(&pad);
        } else {
            out.push_str(&pad);
            out.push_str(&text);
        }
    }
    out
}

/// Read a width or precision, capped so that it cannot exhaust memory.
fn format_count(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<usize> {
    let mut value = None;
    while let Some(d) = chars.next_if(char::is_ascii_digit) {
        let d = d as usize - '0' as usize;
        value = Some((value.unwrap_or(0) * 10 + d).min(10_000));
    }
    value
}

fn format_value(
    cfg: &crate::config::Config,
    conversion: char,
    precision: Option<usize>,
    value: &Value,
) -> String {
    let mut cfg = cfg.clone();
    cfg.display = precision.unwrap_or(cfg.display);
    // `%x`, `%o` and `%b` write a fraction as two prefixed integers.
    let radix = |n: &BigInt| {
        let (radix, prefix) = match conversion {
            'x' => (16, "0x"),
            'o' => (8, "0"),
            _ => (2, "0b"),
        };
        if n.is_zero() {
            return "0".to_string();
        }
        let sign = if n.is_negative() { "-" } else { "" };
        format!("{sign}{prefix}{}", n.magnitude().to_str_radix(radix))
    };
    match value {
        Value::Number(x) if "xob".contains(conversion) => {
            if x.is_integer() {
                radix(x.numer())
            } else {
                format!("{}/{}", radix(x.numer()), radix(x.denom()))
            }
        }
        Value::Number(x) if conversion == 'r' && !x.is_integer() => {
            let bar = if cfg.fraction_space { " / " } else { "/" };
            format!("{}{bar}{}", x.numer(), x.denom())
        }
        // Both parts as fractions, so that `%r` can be read back exactly.
        Value::Complex(re, im) if conversion == 'r' => {
            // The `i` follows the numerator: `3i/7`.
            let part = |x: &Num, unit: &str| {
                let bar = if cfg.fraction_space { " / " } else { "/" };
                match x.is_integer() {
                    true => format!("{}{unit}", x.numer()),
                    false => format!("{}{unit}{bar}{}", x.numer(), x.denom()),
                }
            };
            match (re.is_zero(), im.is_negative()) {
                (true, _) => part(im, "i"),
                (false, true) => format!("{}-{}", part(re, ""), part(&-im, "i")),
                (false, false) => format!("{}+{}", part(re, ""), part(im, "i")),
            }
        }
        Value::Number(x) if conversion == 'e' && !x.is_zero() => {
            crate::value::scientific(x, &cfg, 1)
        }
        Value::Number(_) if conversion == 'n' => {
            cfg.mode = Mode::Eng;
            value.render(&cfg)
        }
        Value::Block(b) if conversion == 's' => b.text_from(0),
        Value::Block(b) if conversion == 'c' => b.text_from(0).chars().take(1).collect(),
        Value::Number(x) if conversion == 'f' => crate::value::decimal_text(x, &cfg),
        Value::Number(x) if conversion == 'g' => general_text(x, &cfg),
        // What holds numbers shows them as the conversion has it.
        _ => {
            let mode = match conversion {
                'f' => Some(Mode::Real),
                'r' => Some(Mode::Frac),
                'e' => Some(Mode::Sci),
                'n' => Some(Mode::Eng),
                'x' => Some(Mode::Hex),
                'o' => Some(Mode::Oct),
                'b' => Some(Mode::Bin),
                _ => None,
            };
            if let Some(mode) = mode {
                cfg.mode = mode;
                cfg.mode2 = None;
            }
            value.render(&cfg)
        }
    }
}

/// `%g`: the precision counts significant digits, and a power of ten is used
/// for numbers below 1e-4 or with more digits than that before the point.
fn general_text(x: &Num, cfg: &crate::config::Config) -> String {
    if x.is_zero() {
        return "0".to_string();
    }
    let digits = cfg.display.clamp(1, 10_000);
    let length = |n: &BigInt| n.magnitude().to_str_radix(10).len() as i64;
    let mut exponent = length(x.numer()) - length(x.denom());
    let power = Num::from_integer(BigInt::from(10).pow(exponent.unsigned_abs() as u32));
    let low = match exponent < 0 {
        true => Num::one() / &power,
        false => power,
    };
    if x.abs() < low {
        exponent -= 1;
    }
    let mut cfg = cfg.clone();
    if exponent < -4 || exponent >= digits as i64 {
        cfg.display = digits - 1;
        crate::value::scientific(x, &cfg, 1)
    } else {
        cfg.display = (digits as i64 - 1 - exponent) as usize;
        crate::value::decimal_text(x, &cfg)
    }
}

/// The format string and the arguments of a printf-style call.
fn format_args_of(name: &str, it: &mut Interp, a: &[Value]) -> Result<String, String> {
    match a.first() {
        Some(Value::Str(format)) => {
            // An object prints as its type's `_print` function has it.
            let mut args = a[1..].to_vec();
            for arg in &mut args {
                if it.prints(arg) {
                    *arg = Value::Str(it.show(arg)?.into());
                }
            }
            Ok(format_printf(&it.cfg, format, &args))
        }
        Some(_) => Err(format!("{name}: format must be string")),
        None => Err(format!("{name}: expects at least 1 argument")),
    }
}

fn f_printf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    let output = format_args_of("printf", it, a)?;
    it.emit(&output);
    Ok(Value::Null)
}

fn f_sprintf(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    Ok(Value::Str(format_args_of("sprintf", it, a)?.into()))
}

fn f_format(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if a.is_empty() {
        return Err("format: expects at least 1 argument".to_string());
    }

    let format_str = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("format: format must be string".to_string()),
    };

    let mut output = format_str.clone();
    for item in a.iter().skip(1) {
        let replacement = match item {
            Value::Str(s) => s.clone(),
            Value::Number(n) => number::to_decimal_string(n, it.cfg.display).into(),
            _ => format!("{:?}", item).into(),
        };
        // Replace next placeholder with the argument
        if let Some(pos) = output.find("{}") {
            output.replace_range(pos..pos + 2, &replacement);
        }
    }

    Ok(Value::Str(output))
}

// Debug output
fn f_debug(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("debug", a, 1)?;
    let debug_str = format!("[DEBUG] {:?}", a[0]);
    eprintln!("{}", debug_str);
    Ok(Value::Str(debug_str.into()))
}

// Format as hexadecimal
fn f_hex(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hex", a, 1)?;
    let n = int(a, 0)?;
    let hex_str = format!("{:x}", n);
    Ok(Value::Str(hex_str.into()))
}

// Format as octal
fn f_oct(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("oct", a, 1)?;
    let n = int(a, 0)?;
    let oct_str = format!("{:o}", n);
    Ok(Value::Str(oct_str.into()))
}

// Format as binary
fn f_bin(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("bin", a, 1)?;
    let n = int(a, 0)?;
    let bin_str = format!("{:b}", n);
    Ok(Value::Str(bin_str.into()))
}

// Phase 11: Math Extensions

// Calculate mean (average) of list
fn f_mean(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mean", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("mean: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    let mut sum = Num::zero();
    let mut count = 0;
    for item in items {
        if let Value::Number(n) = item {
            sum = &sum + &n;
            count += 1;
        }
    }

    if count == 0 {
        return Ok(Value::Null);
    }

    Ok(Value::Number(
        &sum / &Num::from_integer(BigInt::from(count)),
    ))
}

// Calculate median of list
fn f_median(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("median", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("median: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    // Filter to only numeric items and sort
    let mut numbers = Vec::new();
    for item in items {
        if let Value::Number(n) = item {
            numbers.push(n);
        }
    }

    if numbers.is_empty() {
        return Ok(Value::Null);
    }

    numbers.sort();
    let len = numbers.len();

    if len % 2 == 1 {
        Ok(Value::Number(numbers[len / 2].clone()))
    } else {
        let mid1 = &numbers[len / 2 - 1];
        let mid2 = &numbers[len / 2];
        Ok(Value::Number(
            (mid1 + mid2) / &Num::from_integer(BigInt::from(2)),
        ))
    }
}

// Calculate variance of list
fn f_variance(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("variance", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("variance: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    let mut sum = Num::zero();
    let mut count = 0;
    let mut numbers = Vec::new();

    for item in items {
        if let Value::Number(n) = item {
            sum = &sum + &n;
            numbers.push(n);
            count += 1;
        }
    }

    if count == 0 {
        return Ok(Value::Null);
    }

    let mean = &sum / &Num::from_integer(BigInt::from(count));
    let mut var_sum = Num::zero();

    for num in numbers {
        let diff = &num - &mean;
        var_sum = &var_sum + &(&diff * &diff);
    }

    Ok(Value::Number(
        &var_sum / &Num::from_integer(BigInt::from(count)),
    ))
}

// Calculate standard deviation of list
fn f_stdev(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("stdev", a, 1)?;
    let variance = f_variance(it, a)?;

    match variance {
        Value::Number(v) => {
            let result = number::sqrt(&v, &it.cfg.epsilon)?;
            Ok(Value::Number(result))
        }
        _ => Ok(variance),
    }
}

// Count leading zeros in binary representation
fn f_clz(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("clz", a, 1)?;
    let n = int(a, 0)?;

    if n <= BigInt::from(0) {
        return Ok(Value::Number(Num::from_integer(BigInt::from(64))));
    }

    let bits = n.bits();
    let leading_zeros = 64 - bits;

    Ok(Value::Number(Num::from_integer(BigInt::from(
        leading_zeros as i64,
    ))))
}

// Count trailing zeros in binary representation
fn f_ctz(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ctz", a, 1)?;
    let n = int(a, 0)?;

    if n == BigInt::from(0) {
        return Ok(Value::Number(Num::from_integer(BigInt::from(0))));
    }

    let mut count = 0;
    let mut val = n.clone();
    while &val & &BigInt::from(1) == BigInt::from(0) {
        count += 1;
        val = &val >> 1;
    }

    Ok(Value::Number(Num::from_integer(BigInt::from(count))))
}

// Find next power of 2
fn f_nextpow2(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("nextpow2", a, 1)?;
    let n = int(a, 0)?;

    if n <= BigInt::from(1) {
        return Ok(Value::Number(Num::from_integer(BigInt::from(1))));
    }

    let bits = n.bits();
    let next = BigInt::from(1) << bits;

    Ok(Value::Number(Num::from_integer(next)))
}

// Find previous power of 2
fn f_prevpow2(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("prevpow2", a, 1)?;
    let n = int(a, 0)?;

    if n <= BigInt::from(1) {
        return Ok(Value::Number(Num::from_integer(BigInt::from(0))));
    }

    let bits = n.bits();
    let prev = BigInt::from(1) << (bits - 1);
    Ok(Value::Number(Num::from_integer(prev)))
}

// Check if power of 2
fn f_ispow2(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("ispow2", a, 1)?;
    let n = int(a, 0)?;

    if n <= BigInt::from(0) {
        return Ok(Value::Number(Num::from_integer(BigInt::from(0))));
    }

    // A number is a power of 2 if it has exactly one bit set
    // This is true if n & (n-1) == 0
    let n_minus_1 = &n - &BigInt::from(1);
    let is_pow2 = (&n & &n_minus_1) == BigInt::from(0);

    Ok(Value::Number(Num::from_integer(BigInt::from(if is_pow2 {
        1
    } else {
        0
    }))))
}

// Hamming distance between two numbers (count differing bits)
fn f_hammingdist(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hammingdist", a, 2)?;
    let x = int(a, 0)?;
    let y = int(a, 1)?;

    let xor = &x ^ &y;
    let mut count = 0;
    let mut val = xor;

    while val > BigInt::from(0) {
        if &val & &BigInt::from(1) == BigInt::from(1) {
            count += 1;
        }
        val = &val >> 1;
    }

    Ok(Value::Number(Num::from_integer(BigInt::from(count))))
}

// Convert to Gray code
fn f_gray(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("gray", a, 1)?;
    let n = int(a, 0)?;

    let gray = &n ^ &(&n >> 1);
    Ok(Value::Number(Num::from_integer(gray)))
}

// Convert from Gray code
fn f_igray(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("igray", a, 1)?;
    let mut gray = int(a, 0)?;
    let mut result = gray.clone();

    while gray > BigInt::from(0) {
        gray = &gray >> 1;
        result = &result ^ &gray;
    }

    Ok(Value::Number(Num::from_integer(result)))
}

/// `popcnt(x [, bitval])`: the bits of |x| equal to `bitval`; of a fraction,
/// those of its numerator and denominator together.
fn f_popcount(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("popcnt", a, 1, 2)?;
    let x = n(a, 0)?;
    let zeros = a.len() == 2 && n(a, 1)?.is_zero();
    let count = |part: &BigInt| {
        let part = part.magnitude();
        let ones: u64 = part
            .iter_u64_digits()
            .map(|d| u64::from(d.count_ones()))
            .sum();
        if zeros {
            part.bits() - ones
        } else {
            ones
        }
    };
    let below = if x.is_integer() { 0 } else { count(x.denom()) };
    Ok(integer(BigInt::from(count(x.numer()) + below)))
}

// Root mean square
fn f_rms(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("rms", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("rms: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    let mut sum = Num::zero();
    let mut count = 0;

    for item in items {
        if let Value::Number(n) = item {
            sum = &sum + &(&n * &n);
            count += 1;
        }
    }

    if count == 0 {
        return Ok(Value::Null);
    }

    let mean_sq = &sum / &Num::from_integer(BigInt::from(count));
    let result = number::sqrt(&mean_sq, &it.cfg.epsilon)?;
    Ok(Value::Number(result))
}

// Geometric mean
fn f_gmean(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("gmean", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("gmean: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    let mut product = Num::from_integer(BigInt::from(1));
    let mut count = 0;

    for item in items {
        if let Value::Number(n) = item {
            if n < Num::zero() {
                return Err("gmean: all values must be non-negative".to_string());
            }
            product = &product * &n;
            count += 1;
        }
    }

    if count == 0 {
        return Ok(Value::Null);
    }

    // nth root using root function
    let n_inv = Num::from_integer(BigInt::from(1)) / &Num::from_integer(BigInt::from(count));
    it.power_of((product, Num::zero()), (n_inv, Num::zero()))
}

// Harmonic mean
fn f_hmean(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    fn flatten(a: &[Value], out: &mut Vec<Value>) {
        for v in a {
            match v {
                Value::List(items) => flatten(items, out),
                v => out.push(v.clone()),
            }
        }
    }
    let mut items = Vec::new();
    flatten(a, &mut items);
    if items.is_empty() {
        return Ok(Value::Null);
    }
    if items
        .iter()
        .any(|v| matches!(v, Value::Number(x) if x.is_zero()))
    {
        return Ok(Value::Number(Num::zero()));
    }

    // calc's mean: the count over the sum of the inverses.
    let one = || Value::Number(Num::one());
    let count = Value::Number(Num::from_integer(BigInt::from(items.len())));
    let mut sum = Value::Number(Num::zero());
    for item in items {
        if item == Value::Null {
            continue;
        }
        let inverse = it.binary_values(BinOp::Div, one(), item)?;
        sum = it.binary_values(BinOp::Add, sum, inverse)?;
    }
    it.binary_values(BinOp::Div, count, sum)
}

// Phase 12: System & Utility Functions

// Get version string
fn f_version(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("version", a, 0)?;
    Ok(Value::Str(
        format!("toRustCalcMCP {}", crate::RCALC_VERSION).into(),
    ))
}

// Get platform/OS name
fn f_platform(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("platform", a, 0)?;
    let os = std::env::consts::OS;
    Ok(Value::Str(os.to_string().into()))
}

// Get hostname
fn f_hostname(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("hostname", a, 0)?;
    match std::env::var("HOSTNAME") {
        Ok(host) => Ok(Value::Str(host.into())),
        Err(_) => match std::env::var("COMPUTERNAME") {
            Ok(host) => Ok(Value::Str(host.into())),
            Err(_) => Ok(Value::Str("unknown".to_string().into())),
        },
    }
}

// Get process ID
fn f_pid(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("pid", a, 0)?;
    let pid = std::process::id();
    Ok(Value::Number(Num::from_integer(BigInt::from(pid as i64))))
}

// Get username
fn f_username(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("username", a, 0)?;
    match std::env::var("USER") {
        Ok(user) => Ok(Value::Str(user.into())),
        Err(_) => match std::env::var("USERNAME") {
            Ok(user) => Ok(Value::Str(user.into())),
            Err(_) => Ok(Value::Str("unknown".to_string().into())),
        },
    }
}

// Get home directory
fn f_homedir(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("homedir", a, 0)?;
    match std::env::var("HOME") {
        Ok(home) => Ok(Value::Str(home.into())),
        Err(_) => {
            // Try USERPROFILE on Windows
            match std::env::var("USERPROFILE") {
                Ok(home) => Ok(Value::Str(home.into())),
                Err(_) => Ok(Value::Str("/root".to_string().into())),
            }
        }
    }
}

// Get temp directory
fn f_tmpdir(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("tmpdir", a, 0)?;
    let tmp = std::env::temp_dir();
    match tmp.to_str() {
        Some(s) => Ok(Value::Str(s.to_string().into())),
        None => Ok(Value::Str("/tmp".to_string().into())),
    }
}

// Get current working directory
fn f_pwd(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("pwd", a, 0)?;
    match std::env::current_dir() {
        Ok(dir) => match dir.to_str() {
            Some(s) => Ok(Value::Str(s.to_string().into())),
            None => Err("pwd: path contains invalid UTF-8".to_string()),
        },
        Err(e) => Err(format!("pwd: {}", e)),
    }
}

// Change directory
fn f_cd(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cd", a, 1)?;
    let path = match &a[0] {
        Value::Str(s) => s.clone(),
        _ => return Err("cd: argument must be string".to_string()),
    };

    match std::env::set_current_dir(&path) {
        Ok(_) => Ok(Value::Str(path)),
        Err(e) => Err(format!("cd: {}", e)),
    }
}

// Get user ID (returns string representation)
fn f_getuid(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("getuid", a, 0)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match std::fs::metadata(".") {
            Ok(meta) => {
                let uid = meta.uid();
                Ok(Value::Number(Num::from_integer(BigInt::from(uid as i64))))
            }
            Err(_) => Ok(Value::Number(Num::from_integer(BigInt::from(0)))),
        }
    }
    #[cfg(not(unix))]
    {
        Ok(Value::Number(Num::from_integer(BigInt::from(0))))
    }
}

// Get architecture
fn f_arch(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("arch", a, 0)?;
    let arch = std::env::consts::ARCH;
    Ok(Value::Str(arch.to_string().into()))
}

// Get machine info (os-arch)
fn f_uname(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("uname", a, 0)?;
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let info = format!("{}-{}", os, arch);
    Ok(Value::Str(info.into()))
}

// Phase 13: Advanced Operations

// Matrix multiplication
fn f_matmul(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("matmul", a, 2)?;
    let m1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("matmul: first argument must be matrix (list of lists)".to_string()),
    };
    let m2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("matmul: second argument must be matrix (list of lists)".to_string()),
    };

    if m1.is_empty() || m2.is_empty() {
        return Err("matmul: matrices cannot be empty".to_string());
    }

    // Get dimensions
    let rows1 = m1.len();
    let cols1 = match &m1[0] {
        Value::List(row) => row.len(),
        _ => return Err("matmul: first matrix rows must be lists".to_string()),
    };
    let rows2 = m2.len();
    let cols2 = match &m2[0] {
        Value::List(row) => row.len(),
        _ => return Err("matmul: second matrix rows must be lists".to_string()),
    };

    if cols1 != rows2 {
        return Err("matmul: incompatible dimensions for multiplication".to_string());
    }

    let mut result = Vec::new();
    for (i, _) in m1.iter().take(rows1).enumerate() {
        let mut row = Vec::new();
        for j in 0..cols2 {
            let mut sum = Num::zero();
            for k in 0..cols1 {
                let val1 = match &m1[i] {
                    Value::List(r) => match &r[k] {
                        Value::Number(n) => n.clone(),
                        _ => return Err("matmul: non-numeric element".to_string()),
                    },
                    _ => return Err("matmul: row must be list".to_string()),
                };
                let val2 = match &m2[k] {
                    Value::List(r) => match &r[j] {
                        Value::Number(n) => n.clone(),
                        _ => return Err("matmul: non-numeric element".to_string()),
                    },
                    _ => return Err("matmul: row must be list".to_string()),
                };
                sum = &sum + &(&val1 * &val2);
            }
            row.push(Value::Number(sum));
        }
        result.push(Value::List(row));
    }

    Ok(Value::List(result))
}

// Polynomial evaluation (Horner's method)
fn f_polyval(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("polyval", a, 2)?;
    let coeffs = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("polyval: first argument must be coefficient list".to_string()),
    };
    let x = match &a[1] {
        Value::Number(n) => n.clone(),
        _ => return Err("polyval: second argument must be number".to_string()),
    };

    if coeffs.is_empty() {
        return Ok(Value::Number(Num::zero()));
    }

    // Extract numeric coefficients
    let mut nums = Vec::new();
    for c in coeffs {
        match c {
            Value::Number(n) => nums.push(n),
            _ => return Err("polyval: non-numeric coefficient".to_string()),
        }
    }

    // Horner's method: p(x) = a0 + x(a1 + x(a2 + ...))
    let mut result = nums[nums.len() - 1].clone();
    for i in (0..nums.len() - 1).rev() {
        result = &(&result * &x) + &nums[i];
    }

    Ok(Value::Number(result))
}

// Dot product of two vectors
fn f_dot(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("dot", a, 2)?;
    let v1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("dot: first argument must be vector (list)".to_string()),
    };
    let v2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("dot: second argument must be vector (list)".to_string()),
    };

    if v1.len() != v2.len() {
        return Err("dot: vectors must have same length".to_string());
    }

    let mut sum = Num::zero();
    for i in 0..v1.len() {
        let n1 = match &v1[i] {
            Value::Number(n) => n.clone(),
            _ => return Err("dot: non-numeric element".to_string()),
        };
        let n2 = match &v2[i] {
            Value::Number(n) => n.clone(),
            _ => return Err("dot: non-numeric element".to_string()),
        };
        sum = &sum + &(&n1 * &n2);
    }

    Ok(Value::Number(sum))
}

// Vector norm (magnitude)
fn f_norm(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("norm", a, 1)?;
    let v = match &a[0] {
        Value::List(items) => items.clone(),
        // For a number, calc's norm is the squared size.
        Value::Number(x) => return Ok(Value::Number(x * x)),
        Value::Complex(re, im) => return Ok(Value::Number(re * re + im * im)),
        _ => return Err("norm: expects a number or a vector".to_string()),
    };

    let mut sum = Num::zero();
    for item in v {
        match item {
            Value::Number(n) => {
                sum = &sum + &(&n * &n);
            }
            _ => return Err("norm: non-numeric element".to_string()),
        }
    }

    let result = number::sqrt(&sum, &it.cfg.epsilon)?;
    Ok(Value::Number(result))
}

// Polynomial derivative
fn f_polyderiv(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("polyderiv", a, 1)?;
    let coeffs = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("polyderiv: argument must be coefficient list".to_string()),
    };

    if coeffs.len() <= 1 {
        return Ok(Value::List(vec![Value::Number(Num::zero())]));
    }

    let mut deriv = Vec::new();
    for (i, coeff) in coeffs.iter().enumerate().skip(1) {
        match coeff {
            Value::Number(n) => {
                let multiplier = Num::from_integer(BigInt::from(i as i64));
                deriv.push(Value::Number(n * &multiplier));
            }
            _ => return Err("polyderiv: non-numeric coefficient".to_string()),
        }
    }

    if deriv.is_empty() {
        deriv.push(Value::Number(Num::zero()));
    }

    Ok(Value::List(deriv))
}

// Union of two sets (lists with duplicates removed)
fn f_union(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("union", a, 2)?;
    let set1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("union: first argument must be set (list)".to_string()),
    };
    let set2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("union: second argument must be set (list)".to_string()),
    };

    let mut result = set1.clone();
    for item in set2 {
        if !result.iter().any(|x| x == &item) {
            result.push(item);
        }
    }

    Ok(Value::List(result))
}

// Intersection of two sets
fn f_intersection(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("intersection", a, 2)?;
    let set1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("intersection: first argument must be set (list)".to_string()),
    };
    let set2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("intersection: second argument must be set (list)".to_string()),
    };

    let mut result = Vec::new();
    for item in set1 {
        if set2.iter().any(|x| x == &item) && !result.iter().any(|x| x == &item) {
            result.push(item);
        }
    }

    Ok(Value::List(result))
}

// Difference of two sets (set1 - set2)
fn f_difference(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("difference", a, 2)?;
    let set1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("difference: first argument must be set (list)".to_string()),
    };
    let set2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("difference: second argument must be set (list)".to_string()),
    };

    let mut result = Vec::new();
    for item in set1 {
        if !set2.iter().any(|x| x == &item) && !result.iter().any(|x| x == &item) {
            result.push(item);
        }
    }

    Ok(Value::List(result))
}

// Check if set1 is subset of set2
fn f_subset(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("subset", a, 2)?;
    let set1 = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("subset: first argument must be set (list)".to_string()),
    };
    let set2 = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("subset: second argument must be set (list)".to_string()),
    };

    let is_subset = set1.iter().all(|item| set2.iter().any(|x| x == item));
    Ok(Value::Number(Num::from_integer(BigInt::from(
        if is_subset { 1 } else { 0 },
    ))))
}

// Linear interpolation
fn f_interp(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("interp", a, 3)?;
    let x_vals = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("interp: x values must be list".to_string()),
    };
    let y_vals = match &a[1] {
        Value::List(items) => items.clone(),
        _ => return Err("interp: y values must be list".to_string()),
    };
    let x = match &a[2] {
        Value::Number(n) => n.clone(),
        _ => return Err("interp: x must be number".to_string()),
    };

    if x_vals.len() != y_vals.len() || x_vals.is_empty() {
        return Err("interp: x and y must have same non-empty length".to_string());
    }

    // Extract numeric values
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (xv, yv) in x_vals.iter().zip(y_vals.iter()) {
        match (xv, yv) {
            (Value::Number(xn), Value::Number(yn)) => {
                xs.push(xn.clone());
                ys.push(yn.clone());
            }
            _ => return Err("interp: non-numeric values".to_string()),
        }
    }

    // Find interval containing x
    for i in 0..xs.len() - 1 {
        if x >= xs[i] && x <= xs[i + 1] {
            let x0 = &xs[i];
            let x1 = &xs[i + 1];
            let y0 = &ys[i];
            let y1 = &ys[i + 1];

            // Linear interpolation: y = y0 + (x - x0) * (y1 - y0) / (x1 - x0)
            let dx = x1 - x0;
            let dy = y1 - y0;
            let t = &(&x - x0) / &dx;
            let result = y0 + &(&t * &dy);
            return Ok(Value::Number(result));
        }
    }

    // Out of range - extrapolate from endpoints
    let x0 = &xs[0];
    let x1 = &xs[xs.len() - 1];
    let y0 = &ys[0];
    let y1 = &ys[ys.len() - 1];

    let dx = x1 - x0;
    let dy = y1 - y0;
    let t = &(&x - x0) / &dx;
    let result = y0 + &(&t * &dy);
    Ok(Value::Number(result))
}

// Cumulative sum
fn f_cumsum(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("cumsum", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("cumsum: argument must be list".to_string()),
    };

    let mut result = Vec::new();
    let mut sum = Num::zero();
    for item in items {
        match item {
            Value::Number(n) => {
                sum = &sum + &n;
                result.push(Value::Number(sum.clone()));
            }
            _ => return Err("cumsum: non-numeric element".to_string()),
        }
    }

    Ok(Value::List(result))
}

// Differences between consecutive elements
fn f_diff(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("diff", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("diff: argument must be list".to_string()),
    };

    if items.len() < 2 {
        return Ok(Value::List(Vec::new()));
    }

    let mut result = Vec::new();
    for i in 1..items.len() {
        match (&items[i - 1], &items[i]) {
            (Value::Number(n1), Value::Number(n2)) => {
                result.push(Value::Number(n2 - n1));
            }
            _ => return Err("diff: non-numeric element".to_string()),
        }
    }

    Ok(Value::List(result))
}

// Statistical mode (most common value)
fn f_mode(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("mode", a, 1)?;
    let items = match &a[0] {
        Value::List(items) => items.clone(),
        _ => return Err("mode: argument must be list".to_string()),
    };

    if items.is_empty() {
        return Ok(Value::Null);
    }

    let mut max_count = 0;
    let mut mode_val = items[0].clone();

    for item in items.iter() {
        let count = items.iter().filter(|x| *x == item).count();
        if count > max_count {
            max_count = count;
            mode_val = item.clone();
        }
    }

    Ok(mode_val)
}

// Final 5 Functions to reach 100% coverage

// Truncate to integer (remove fractional part)
fn f_trunc(_it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc_range("trunc", a, 1, 2)?;
    let places = match a.len() {
        2 => int(a, 1)?.to_i32().ok_or("trunc: too many places")?,
        _ => 0,
    };
    if places.abs() > 1_000_000 {
        return Err("trunc: too many places".to_string());
    }
    let unit = Num::from_integer(BigInt::from(10)).pow(places);
    Ok(Value::Number((n(a, 0)? * &unit).trunc() / unit))
}

// 2^x (exponential base 2)
fn f_exp2(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("exp2", a, 1)?;
    let base = Num::from_integer(BigInt::from(2));
    it.power_of((base, Num::zero()), (n(a, 0)?.clone(), Num::zero()))
}

// 10^x (exponential base 10)
fn f_exp10(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("exp10", a, 1)?;
    let base = Num::from_integer(BigInt::from(10));
    it.power_of((base, Num::zero()), (n(a, 0)?.clone(), Num::zero()))
}

// pow10 is alias for exp10
fn f_pow10(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    f_exp10(it, a)
}

// exp(x) - 1, accurate for small x
fn f_expm1(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("expm1", a, 1)?;
    let x = match &a[0] {
        Value::Number(n) => n.clone(),
        _ => return Err("expm1: argument must be number".to_string()),
    };

    // For small x, use Taylor series: expm1(x) = x + x^2/2 + x^3/6 + ...
    // For larger x, compute exp(x) - 1 directly
    let threshold = Num::from_float(0.1)
        .unwrap_or(Num::from_integer(BigInt::from(1)) / &Num::from_integer(BigInt::from(10)));

    if x.abs() < threshold {
        // Use Taylor series for small x
        let mut result = x.clone();
        let mut term = x.clone();
        let mut n = 1;

        for _ in 0..50 {
            n += 1;
            term = &term * &x;
            term = &term / &Num::from_integer(BigInt::from(n));
            if term.abs() < it.cfg.epsilon {
                break;
            }
            result = &result + &term;
        }
        Ok(Value::Number(result))
    } else {
        // For larger x, use exp(x) - 1
        let exp_x = number::exp(&x, &it.cfg.epsilon)?;
        Ok(Value::Number(&exp_x - &Num::from_integer(BigInt::from(1))))
    }
}

// log(1 + x), accurate for small x
fn f_log1p(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("log1p", a, 1)?;
    let x = match &a[0] {
        Value::Number(n) => n.clone(),
        _ => return Err("log1p: argument must be number".to_string()),
    };

    // For small x, use Taylor series: log1p(x) = x - x^2/2 + x^3/3 - x^4/4 + ...
    // For larger x, compute log(1 + x) directly
    let threshold = Num::from_float(0.1)
        .unwrap_or(Num::from_integer(BigInt::from(1)) / &Num::from_integer(BigInt::from(10)));

    if x.abs() < threshold {
        // Use Taylor series for small x
        let mut result = x.clone();
        let mut term = x.clone();
        let mut n = 1;

        for _ in 0..50 {
            n += 1;
            term = &term * &(&x * &Num::from_integer(BigInt::from(-1)));
            term = &term / &Num::from_integer(BigInt::from(n));
            if term.abs() < it.cfg.epsilon {
                break;
            }
            result = &result + &term;
        }
        Ok(Value::Number(result))
    } else {
        // For larger x, use log(1 + x)
        let one_plus_x = &Num::from_integer(BigInt::from(1)) + &x;
        let result = number::ln(&one_plus_x, &it.cfg.epsilon)?;
        Ok(Value::Number(result))
    }
}

/// How many arguments `name` takes before calc's optional `eps`, for the
/// functions whose result is only approximate.
fn arity_before_eps(name: &str) -> Option<usize> {
    Some(match name {
        "pi" => 0,
        "atan2" | "hypot" | "logn" => 2,
        "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "asin" | "acos" | "atan" | "acot"
        | "asec" | "acsc" | "sinh" | "cosh" | "tanh" | "coth" | "sech" | "csch" | "asinh"
        | "acosh" | "atanh" | "acoth" | "asech" | "acsch" | "cis" | "exp" | "ln" | "log"
        | "log2" | "gd" | "agd" | "versin" | "coversin" | "vercos" | "covercos" | "haversin"
        | "hacoversin" | "havercos" | "hacovercos" | "exsec" | "excsc" | "aversin"
        | "acoversin" | "avercos" | "acovercos" | "ahaversin" | "ahacoversin" | "ahavercos"
        | "ahacovercos" | "aexsec" | "aexcsc" => 1,
        _ => return None,
    })
}

// param(n): the n-th argument of the running function; param(0) counts them
fn f_param(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    argc("param", a, 1)?;
    let at = int(a, 0)?.to_usize().ok_or("param: out of range")?;
    if at == 0 && it.frames.is_empty() {
        return Ok(Value::Number(Num::zero()));
    }
    if at > 0 {
        return it.argument(at);
    }
    let frame = it.frames.last().ok_or("param: not inside a function")?;
    Ok(integer(frame.args.len().into()))
}

/// `through`, with the `eps` this call was given, if any.
fn through_eps(
    it: &mut Interp,
    name: &str,
    x: Value,
    eps: Option<&Value>,
) -> Result<Value, String> {
    let f = *it.builtins.get(name).ok_or("missing builtin")?;
    let args: Vec<Value> = std::iter::once(x).chain(eps.cloned()).collect();
    call(it, name, f, &args)
}

/// Another builtin of one argument, real or complex.
fn through(it: &mut Interp, name: &str, x: Value) -> Result<Value, String> {
    let f = *it.builtins.get(name).ok_or("missing builtin")?;
    call(it, name, f, &[x])
}

/// Call a builtin. With calc's trailing `eps` argument, the function runs at a
/// finer precision and its result is rounded to a multiple of `eps`.
pub fn call(it: &mut Interp, name: &str, f: BuiltinFn, a: &[Value]) -> Result<Value, String> {
    if !it.protecting {
        return call_bare(it, name, f, a);
    }
    // Only what moves values into or within a list keeps their statuses.
    let plain = |v: &Value| match name {
        "list" | "append" | "push" | "insert" => v.clone(),
        "sort" | "reverse" | "head" | "tail" | "segment" | "join" => v.clone().bare(),
        _ => v.clone().stripped(),
    };
    let a: Vec<Value> = a.iter().map(plain).collect();
    call_bare(it, name, f, &a)
}

fn call_bare(it: &mut Interp, name: &str, f: BuiltinFn, a: &[Value]) -> Result<Value, String> {
    let result = call_checked(it, name, f, a);
    // Some take more forms here than in calc, so only a failure is explained.
    match &result {
        Err(_) => match crate::argcheck::wrong_count(name, a.len()) {
            Some(complaint) => Err(complaint),
            None => result,
        },
        Ok(_) => result,
    }
}

fn call_checked(it: &mut Interp, name: &str, f: BuiltinFn, a: &[Value]) -> Result<Value, String> {
    // calc ignores what follows the angle, where others take an `eps`.
    let a = match (name, a) {
        ("d2g" | "g2d", [angle, _]) => std::slice::from_ref(angle),
        _ => a,
    };
    if it.wants_errors() {
        let mut verdict = arguments::first(name, a);
        if verdict.is_none() {
            if let Some(error) = crate::argcheck::check(name, a) {
                return Err(error);
            }
            verdict = arguments::second(name, a);
        }
        match verdict {
            Some(Verdict::Gives(value)) => return Ok(value),
            Some(Verdict::Fails(error)) => return Err(error),
            None => {}
        }
        let no_list = |v: &Value| !matches!(v, Value::List(_) | Value::Hash(_));
        match (name, a) {
            // calc says so and goes on, with null.
            ("join", [first, rest @ ..])
                if no_list(first)
                    || rest
                        .iter()
                        .any(|v| !matches!(v, Value::List(_) | Value::Str(_))) =>
            {
                it.emit("Non-list argument for join\n");
                return Ok(Value::Null);
            }
            ("mod" | "quo", [_, _, Value::Null]) => return call_checked(it, name, f, &a[..2]),
            // The remainder nearest to zero.
            ("mmin", [x, m]) if !matches!((x, m), (Value::Number(_), Value::Number(_))) => {
                let nearest = integer(BigInt::from(16));
                let args = [x.clone(), m.clone(), nearest];
                let odd = usize::from(matches!(
                    x,
                    Value::Number(_)
                        | Value::Complex(..)
                        | Value::List(_)
                        | Value::Matrix(_)
                        | Value::Object(_)
                ));
                return call_checked(it, "mod", f_mod, &args).map_err(|message| {
                    match message.starts_with("E_") {
                        true => message,
                        false => format!("E_MOD_{}", odd + 1),
                    }
                });
            }
            _ => {}
        }
    }
    // calc gives up on these for a huge imaginary part.
    if let ("tan" | "cot" | "sec" | "csc", Some(Value::Complex(_, im))) = (name, a.first()) {
        if im.abs() > Num::from_integer(BigInt::from(1_000_000_000)) {
            let number = if matches!(name, "tan" | "sec") { 5 } else { 6 };
            return Err(format!("E_{}_{number}", name.to_uppercase()));
        }
    }
    // As in calc, these work on each element of a list.
    if matches!(
        name,
        "mod"
            | "round"
            | "bround"
            | "appr"
            | "btrunc"
            | "trunc"
            | "quo"
            | "int"
            | "frac"
            | "ceil"
            | "floor"
    ) {
        if let Some(Value::Matrix(m)) = a.first() {
            let mut out = m.clone();
            for slot in &mut Rc::make_mut(&mut out).data {
                let mut args = a.to_vec();
                args[0] = std::mem::replace(slot, Value::Null);
                *slot = call(it, name, f, &args)?;
            }
            return Ok(Value::Matrix(out));
        }
        if let Some(Value::List(items)) = a.first() {
            let each = |item: &Value| {
                let mut args = a.to_vec();
                args[0] = item.clone();
                call(it, name, f, &args)
            };
            return Ok(Value::List(
                items.iter().map(each).collect::<Result<_, _>>()?,
            ));
        }
    }
    if a.iter()
        .any(|v| matches!(v, Value::Matrix(_) | Value::Object(_)))
    {
        if let Some(result) = crate::matrix::builtin(it, name, a) {
            return result;
        }
    }
    let mode = config_mode(it, "triground");
    if let Some(result) = complex_result(it, name, a, mode) {
        return result;
    }
    if mode != 24 && !matches!(name, "exp" | "log" | "log2" | "logn") {
        if let Some(arity) = arity_before_eps(name) {
            return rounded_as_set(it, name, f, a, arity, mode);
        }
    }
    let arity = arity_before_eps(name);
    if arity.map(|arity| arity + 1) != Some(a.len()) {
        return f(it, a);
    }
    let (eps, args) = a.split_last().ok_or("missing eps")?;
    let eps = match eps {
        // calc rounds to a multiple of it, whatever its sign.
        Value::Number(e) if e.is_positive() || (either_sign(name) && !e.is_zero()) => e.abs(),
        _ => return Err(format!("{name}: eps must be a positive number")),
    };
    // Each function allows for its own rounding, as calc's do.
    let saved = std::mem::replace(&mut it.cfg.epsilon, eps);
    let result = f(it, args);
    it.cfg.epsilon = saved;
    result
}

/// Whether calc lets the `eps` of a function be negative.
fn either_sign(name: &str) -> bool {
    matches!(name, "atan2" | "hypot" | "pi" | "agd")
}

/// A function of one number, with calc's optional `eps`, whose argument or
/// result is complex: worked out as calc does.
fn complex_result(it: &Interp, name: &str, a: &[Value], mode: u8) -> Option<Result<Value, String>> {
    let (z, eps) = match a {
        [z] => (z, it.epsilon()),
        [z, Value::Number(eps)] if eps.is_positive() => (z, eps.clone()),
        _ => return None,
    };
    let z = match z {
        Value::Complex(re, im) => (re.clone(), im.clone()),
        Value::Number(x) if crate::calc::complex::leaves_reals(name, x) => (x.clone(), Num::zero()),
        _ => return None,
    };
    let result = crate::calc::complex::apply(name, &z, &eps, mode)?;
    Some(result.map(from_parts))
}

/// An elementary function whose last digit `config("triground")` rounds.
fn rounded_as_set(
    it: &mut Interp,
    name: &str,
    f: BuiltinFn,
    a: &[Value],
    arity: usize,
    mode: u8,
) -> Result<Value, String> {
    let eps = match a.get(arity) {
        Some(Value::Number(e)) if e.is_positive() || (either_sign(name) && !e.is_zero()) => {
            e.clone()
        }
        Some(_) => return Err(format!("{name}: eps must be a positive number")),
        None => it.epsilon(),
    };
    let fine = eps.abs() / Num::from_integer(BigInt::from(10).pow(10));
    let mut args = a[..a.len().min(arity)].to_vec();
    args.push(Value::Number(fine));
    it.debug_levels.insert("triground".to_string(), 24);
    let result = call_bare(it, name, f, &args);
    it.debug_levels.insert("triground".to_string(), mode.into());
    match result? {
        x @ (Value::Number(_) | Value::Complex(..)) => appr_value(&x, &eps, mode),
        other => Ok(other),
    }
}

pub fn register(builtins: &mut std::collections::HashMap<String, crate::eval::BuiltinFn>) {
    builtins.insert("abs".to_string(), f_abs as BuiltinFn);
    builtins.insert("sgn".to_string(), f_sgn as BuiltinFn);
    builtins.insert("int".to_string(), f_int as BuiltinFn);
    builtins.insert("frac".to_string(), f_frac as BuiltinFn);
    builtins.insert("floor".to_string(), f_floor as BuiltinFn);
    builtins.insert("ceil".to_string(), f_ceil as BuiltinFn);
    builtins.insert("avg".to_string(), f_avg as BuiltinFn);
    builtins.insert("gcd".to_string(), f_gcd as BuiltinFn);
    builtins.insert("lcm".to_string(), f_lcm as BuiltinFn);
    builtins.insert("mod".to_string(), f_mod as BuiltinFn);
    builtins.insert("sqrt".to_string(), f_sqrt as BuiltinFn);
    builtins.insert("root".to_string(), f_root as BuiltinFn);
    builtins.insert("cbrt".to_string(), f_cbrt as BuiltinFn);
    builtins.insert("isqrt".to_string(), f_isqrt as BuiltinFn);
    builtins.insert("iroot".to_string(), f_iroot as BuiltinFn);
    builtins.insert("re".to_string(), f_re as BuiltinFn);
    builtins.insert("im".to_string(), f_im as BuiltinFn);
    builtins.insert("arg".to_string(), f_arg as BuiltinFn);
    builtins.insert("fact".to_string(), f_fact as BuiltinFn);
    builtins.insert("comb".to_string(), f_comb as BuiltinFn);
    builtins.insert("perm".to_string(), f_perm as BuiltinFn);
    builtins.insert("fib".to_string(), f_fib as BuiltinFn);
    builtins.insert("isprime".to_string(), f_isprime as BuiltinFn);
    builtins.insert("nextprime".to_string(), f_nextprime as BuiltinFn);
    builtins.insert("prevprime".to_string(), f_prevprime as BuiltinFn);
    builtins.insert("config".to_string(), f_config as BuiltinFn);
    builtins.insert("display".to_string(), f_display as BuiltinFn);
    builtins.insert("epsilon".to_string(), f_epsilon as BuiltinFn);
    builtins.insert("places".to_string(), f_places as BuiltinFn);
    builtins.insert("base2".to_string(), f_base2 as BuiltinFn);
    builtins.insert("hash".to_string(), f_hash as BuiltinFn);
    builtins.insert("scan".to_string(), f_scan as BuiltinFn);
    builtins.insert("scanf".to_string(), f_scanf as BuiltinFn);
    builtins.insert("rcin".to_string(), f_rcin as BuiltinFn);
    builtins.insert("rcout".to_string(), f_rcout as BuiltinFn);
    builtins.insert("rcpow".to_string(), f_rcpow as BuiltinFn);
    builtins.insert("rcsq".to_string(), f_rcsq as BuiltinFn);
    builtins.insert("freebernoulli".to_string(), f_freebernoulli as BuiltinFn);
    builtins.insert("freeeuler".to_string(), f_freeeuler as BuiltinFn);
    builtins.insert("freeredc".to_string(), f_freeredc as BuiltinFn);
    builtins.insert("freestatics".to_string(), f_freestatics as BuiltinFn);
    builtins.insert("runtime".to_string(), f_runtime as BuiltinFn);
    builtins.insert("links".to_string(), f_links as BuiltinFn);
    builtins.insert("ltol".to_string(), f_ltol as BuiltinFn);
    builtins.insert("ferror".to_string(), f_ferror as BuiltinFn);
    builtins.insert("fgetstr".to_string(), f_fgetstr as BuiltinFn);
    builtins.insert("fgetfield".to_string(), f_fgetfield as BuiltinFn);
    builtins.insert("fgetfile".to_string(), f_fgetfile as BuiltinFn);
    builtins.insert("fgetline".to_string(), f_fgetline as BuiltinFn);
    builtins.insert("fpathopen".to_string(), f_fpathopen as BuiltinFn);
    builtins.insert("freopen".to_string(), f_freopen as BuiltinFn);
    builtins.insert("files".to_string(), f_files as BuiltinFn);
    builtins.insert("access".to_string(), f_access as BuiltinFn);
    builtins.insert("calc_tty".to_string(), f_calc_tty as BuiltinFn);
    builtins.insert("custom".to_string(), crate::custom::call as BuiltinFn);
    builtins.insert("estr".to_string(), f_estr as BuiltinFn);
    builtins.insert("prompt".to_string(), f_prompt as BuiltinFn);
    builtins.insert("stoponerror".to_string(), f_stoponerror as BuiltinFn);
    builtins.insert("protect".to_string(), f_protect as BuiltinFn);
    builtins.insert("isatty".to_string(), f_isatty as BuiltinFn);
    builtins.insert("ungetc".to_string(), f_ungetc as BuiltinFn);
    builtins.insert("cp".to_string(), f_cp as BuiltinFn);
    builtins.insert("rm".to_string(), f_rm as BuiltinFn);
    builtins.insert("feof".to_string(), f_eof as BuiltinFn);
    builtins.insert("ftell".to_string(), f_tell as BuiltinFn);
    builtins.insert("fputstr".to_string(), f_fputstr as BuiltinFn);
    builtins.insert("head".to_string(), f_head as BuiltinFn);
    builtins.insert("tail".to_string(), f_tail as BuiltinFn);
    builtins.insert("segment".to_string(), f_segment as BuiltinFn);
    builtins.insert("makelist".to_string(), f_makelist as BuiltinFn);
    builtins.insert("select".to_string(), f_select as BuiltinFn);
    builtins.insert("forall".to_string(), f_forall as BuiltinFn);
    builtins.insert("modify".to_string(), f_modify as BuiltinFn);
    builtins.insert("search".to_string(), f_search as BuiltinFn);
    builtins.insert("rsearch".to_string(), f_rsearch as BuiltinFn);
    builtins.insert("copy".to_string(), f_copy as BuiltinFn);
    builtins.insert("cmp".to_string(), f_cmp as BuiltinFn);
    builtins.insert("swap".to_string(), f_swap as BuiltinFn);
    builtins.insert("test".to_string(), f_test as BuiltinFn);
    builtins.insert("null".to_string(), f_null as BuiltinFn);
    builtins.insert("frem".to_string(), f_frem as BuiltinFn);
    builtins.insert("lcmfact".to_string(), f_lcmfact as BuiltinFn);
    builtins.insert("pfact".to_string(), f_pfact as BuiltinFn);
    builtins.insert("pix".to_string(), f_pix as BuiltinFn);
    builtins.insert("mmin".to_string(), f_mmin as BuiltinFn);
    builtins.insert("minv".to_string(), f_minv as BuiltinFn);
    builtins.insert("meq".to_string(), f_meq as BuiltinFn);
    builtins.insert("mne".to_string(), f_mne as BuiltinFn);
    builtins.insert("power".to_string(), f_power as BuiltinFn);
    builtins.insert("poly".to_string(), f_poly as BuiltinFn);
    builtins.insert("polar".to_string(), f_polar as BuiltinFn);
    builtins.insert("ssq".to_string(), f_ssq as BuiltinFn);
    builtins.insert("setbit".to_string(), f_setbit as BuiltinFn);
    builtins.insert("randombit".to_string(), f_randombit as BuiltinFn);
    builtins.insert("popcnt".to_string(), f_popcount as BuiltinFn);
    builtins.insert("d2dm".to_string(), f_d2dm as BuiltinFn);
    builtins.insert("d2dms".to_string(), f_d2dms as BuiltinFn);
    builtins.insert("dm2d".to_string(), f_dm2d as BuiltinFn);
    builtins.insert("dms2d".to_string(), f_dms2d as BuiltinFn);
    builtins.insert("g2gm".to_string(), f_g2gm as BuiltinFn);
    builtins.insert("g2gms".to_string(), f_g2gms as BuiltinFn);
    builtins.insert("gm2g".to_string(), f_gm2g as BuiltinFn);
    builtins.insert("gms2g".to_string(), f_gms2g as BuiltinFn);
    builtins.insert("h2hm".to_string(), f_h2hm as BuiltinFn);
    builtins.insert("h2hms".to_string(), f_h2hms as BuiltinFn);
    builtins.insert("hm2h".to_string(), f_hm2h as BuiltinFn);
    builtins.insert("hms2h".to_string(), f_hms2h as BuiltinFn);
    builtins.insert("r2g".to_string(), f_r2g as BuiltinFn);
    builtins.insert("near".to_string(), f_near as BuiltinFn);
    builtins.insert("aversin".to_string(), f_aversin as BuiltinFn);
    builtins.insert("avercos".to_string(), f_avercos as BuiltinFn);
    builtins.insert("acoversin".to_string(), f_acoversin as BuiltinFn);
    builtins.insert("acovercos".to_string(), f_acovercos as BuiltinFn);
    builtins.insert("ahaversin".to_string(), f_ahaversin as BuiltinFn);
    builtins.insert("ahavercos".to_string(), f_ahavercos as BuiltinFn);
    builtins.insert("ahacoversin".to_string(), f_ahacoversin as BuiltinFn);
    builtins.insert("ahacovercos".to_string(), f_ahacovercos as BuiltinFn);
    builtins.insert("aexsec".to_string(), f_aexsec as BuiltinFn);
    builtins.insert("aexcsc".to_string(), f_aexcsc as BuiltinFn);
    builtins.insert("acrd".to_string(), f_acrd as BuiltinFn);
    builtins.insert("hacovercos".to_string(), f_hacovercosin as BuiltinFn);
    builtins.insert("strcat".to_string(), f_strcat as BuiltinFn);
    builtins.insert("strcmp".to_string(), f_strcmp as BuiltinFn);
    builtins.insert("strcasecmp".to_string(), f_strcasecmp as BuiltinFn);
    builtins.insert("strncmp".to_string(), f_strncmp as BuiltinFn);
    builtins.insert("strncasecmp".to_string(), f_strncasecmp as BuiltinFn);
    builtins.insert("strcpy".to_string(), f_strcpy as BuiltinFn);
    builtins.insert("strncpy".to_string(), f_strncpy as BuiltinFn);
    builtins.insert("strpos".to_string(), f_strpos as BuiltinFn);
    builtins.insert("strerror".to_string(), f_strerror as BuiltinFn);
    builtins.insert("char".to_string(), f_char as BuiltinFn);
    builtins.insert("digit".to_string(), f_digit as BuiltinFn);
    builtins.insert("strscan".to_string(), f_strscan as BuiltinFn);
    builtins.insert("strscanf".to_string(), f_strscan as BuiltinFn);
    builtins.insert("strtolower".to_string(), f_tolower as BuiltinFn);
    builtins.insert("strtoupper".to_string(), f_toupper as BuiltinFn);
    builtins.insert("strprintf".to_string(), f_sprintf as BuiltinFn);
    builtins.insert("iseven".to_string(), f_iseven as BuiltinFn);
    builtins.insert("isodd".to_string(), f_isodd as BuiltinFn);
    builtins.insert("isint".to_string(), f_isint as BuiltinFn);
    builtins.insert("isnum".to_string(), f_isnum as BuiltinFn);
    builtins.insert("isreal".to_string(), f_isreal as BuiltinFn);
    builtins.insert("isstr".to_string(), f_isstr as BuiltinFn);
    builtins.insert("islist".to_string(), f_islist as BuiltinFn);
    builtins.insert("isnull".to_string(), f_isnull as BuiltinFn);
    builtins.insert("isassoc".to_string(), f_isassoc as BuiltinFn);
    builtins.insert("ishash".to_string(), f_ishash as BuiltinFn);
    builtins.insert("ismat".to_string(), f_ismat as BuiltinFn);
    builtins.insert("isident".to_string(), f_isident as BuiltinFn);
    builtins.insert("iserror".to_string(), f_iserror as BuiltinFn);
    builtins.insert("ismult".to_string(), f_ismult as BuiltinFn);
    builtins.insert("isrel".to_string(), f_isrel as BuiltinFn);
    builtins.insert("issq".to_string(), f_issq as BuiltinFn);
    builtins.insert("issimple".to_string(), f_issimple as BuiltinFn);
    builtins.insert("istype".to_string(), f_istype as BuiltinFn);
    builtins.insert("isfile".to_string(), f_isfile as BuiltinFn);
    builtins.insert("isdefined".to_string(), f_isdefined as BuiltinFn);
    builtins.insert("isrand".to_string(), f_isrand as BuiltinFn);
    builtins.insert("israndom".to_string(), f_israndom as BuiltinFn);
    builtins.insert("isconfig".to_string(), f_isconfig as BuiltinFn);
    builtins.insert("isobj".to_string(), f_isobj as BuiltinFn);
    builtins.insert("isobjtype".to_string(), f_isobjtype as BuiltinFn);
    builtins.insert("isptr".to_string(), f_isptr as BuiltinFn);
    builtins.insert("isblk".to_string(), f_isblk as BuiltinFn);
    builtins.insert("isoctet".to_string(), f_isoctet as BuiltinFn);
    builtins.insert("nextcand".to_string(), f_nextcand as BuiltinFn);
    builtins.insert("prevcand".to_string(), f_prevcand as BuiltinFn);
    builtins.insert("gcdrem".to_string(), f_gcdrem as BuiltinFn);
    builtins.insert("bround".to_string(), f_bround as BuiltinFn);
    builtins.insert("btrunc".to_string(), f_btrunc as BuiltinFn);
    builtins.insert("factor".to_string(), f_factor as BuiltinFn);
    builtins.insert("factors".to_string(), f_factors as BuiltinFn);
    builtins.insert("lfactor".to_string(), f_lfactor as BuiltinFn);
    builtins.insert("ptest".to_string(), f_ptest as BuiltinFn);
    builtins.insert("euler".to_string(), f_euler as BuiltinFn);
    builtins.insert("bernoulli".to_string(), f_bernoulli as BuiltinFn);
    builtins.insert("jacobi".to_string(), f_jacobi as BuiltinFn);
    builtins.insert("num".to_string(), f_num as BuiltinFn);
    builtins.insert("den".to_string(), f_den as BuiltinFn);
    builtins.insert("pi".to_string(), f_pi as BuiltinFn);
    builtins.insert("e".to_string(), f_e as BuiltinFn);
    builtins.insert("base".to_string(), f_base as BuiltinFn);
    builtins.insert("exp".to_string(), f_exp as BuiltinFn);
    builtins.insert("ln".to_string(), f_ln as BuiltinFn);
    builtins.insert("log".to_string(), f_log as BuiltinFn);
    builtins.insert("log2".to_string(), f_log2 as BuiltinFn);
    builtins.insert("logn".to_string(), f_logn as BuiltinFn);
    builtins.insert("ilog10".to_string(), f_ilog10 as BuiltinFn);
    builtins.insert("ilog2".to_string(), f_ilog2 as BuiltinFn);
    builtins.insert("ilog".to_string(), f_ilog as BuiltinFn);
    builtins.insert("ilogn".to_string(), f_ilogn as BuiltinFn);
    builtins.insert("sin".to_string(), f_sin as BuiltinFn);
    builtins.insert("cos".to_string(), f_cos as BuiltinFn);
    builtins.insert("tan".to_string(), f_tan as BuiltinFn);
    builtins.insert("cot".to_string(), f_cot as BuiltinFn);
    builtins.insert("sec".to_string(), f_sec as BuiltinFn);
    builtins.insert("csc".to_string(), f_csc as BuiltinFn);
    builtins.insert("asin".to_string(), f_asin as BuiltinFn);
    builtins.insert("acos".to_string(), f_acos as BuiltinFn);
    builtins.insert("atan".to_string(), f_atan as BuiltinFn);
    builtins.insert("atan2".to_string(), f_atan2 as BuiltinFn);
    builtins.insert("acot".to_string(), f_acot as BuiltinFn);
    builtins.insert("asec".to_string(), f_asec as BuiltinFn);
    builtins.insert("acsc".to_string(), f_acsc as BuiltinFn);
    builtins.insert("sinh".to_string(), f_sinh as BuiltinFn);
    builtins.insert("cosh".to_string(), f_cosh as BuiltinFn);
    builtins.insert("tanh".to_string(), f_tanh as BuiltinFn);
    builtins.insert("coth".to_string(), f_coth as BuiltinFn);
    builtins.insert("sech".to_string(), f_sech as BuiltinFn);
    builtins.insert("csch".to_string(), f_csch as BuiltinFn);
    builtins.insert("asinh".to_string(), f_asinh as BuiltinFn);
    builtins.insert("acosh".to_string(), f_acosh as BuiltinFn);
    builtins.insert("atanh".to_string(), f_atanh as BuiltinFn);
    builtins.insert("acoth".to_string(), f_acoth as BuiltinFn);
    builtins.insert("asech".to_string(), f_asech as BuiltinFn);
    builtins.insert("acsch".to_string(), f_acsch as BuiltinFn);
    builtins.insert("cas".to_string(), f_cas as BuiltinFn);
    builtins.insert("cis".to_string(), f_cis as BuiltinFn);
    builtins.insert("conj".to_string(), f_conj as BuiltinFn);
    builtins.insert("round".to_string(), f_round as BuiltinFn);
    builtins.insert("hypot".to_string(), f_hypot as BuiltinFn);
    builtins.insert("erf".to_string(), f_erf as BuiltinFn);
    builtins.insert("erfc".to_string(), f_erfc as BuiltinFn);
    builtins.insert("gd".to_string(), f_gd as BuiltinFn);
    builtins.insert("agd".to_string(), f_agd as BuiltinFn);
    builtins.insert("j0".to_string(), f_j0 as BuiltinFn);
    builtins.insert("j1".to_string(), f_j1 as BuiltinFn);
    builtins.insert("y0".to_string(), f_y0 as BuiltinFn);
    builtins.insert("y1".to_string(), f_y1 as BuiltinFn);
    builtins.insert("gamma".to_string(), f_gamma as BuiltinFn);
    builtins.insert("lgamma".to_string(), f_lgamma as BuiltinFn);
    builtins.insert("polygamma".to_string(), f_polygamma as BuiltinFn);
    builtins.insert("zeta".to_string(), f_zeta as BuiltinFn);
    // Random number functions
    builtins.insert("rand".to_string(), f_rand as BuiltinFn);
    builtins.insert("random".to_string(), f_random as BuiltinFn);
    builtins.insert("randbit".to_string(), f_randbit as BuiltinFn);
    builtins.insert("seed".to_string(), f_seed as BuiltinFn);
    builtins.insert("srand".to_string(), f_srand as BuiltinFn);
    builtins.insert("srandom".to_string(), f_srandom as BuiltinFn);
    builtins.insert("randint".to_string(), f_randint as BuiltinFn);
    builtins.insert("randperm".to_string(), f_randperm as BuiltinFn);
    // Environment & system functions
    builtins.insert("time".to_string(), f_time as BuiltinFn);
    builtins.insert("systime".to_string(), f_systime as BuiltinFn);
    builtins.insert("ctime".to_string(), f_ctime as BuiltinFn);
    builtins.insert("sleep".to_string(), f_sleep as BuiltinFn);
    builtins.insert("getenv".to_string(), f_getenv as BuiltinFn);
    builtins.insert("putenv".to_string(), f_putenv as BuiltinFn);
    builtins.insert("system".to_string(), f_system as BuiltinFn);
    builtins.insert("usertime".to_string(), f_usertime as BuiltinFn);
    // Character classification functions
    builtins.insert("isalnum".to_string(), f_isalnum as BuiltinFn);
    builtins.insert("isupper".to_string(), f_isupper as BuiltinFn);
    builtins.insert("islower".to_string(), f_islower as BuiltinFn);
    builtins.insert("isprint".to_string(), f_isprint as BuiltinFn);
    builtins.insert("isgraph".to_string(), f_isgraph as BuiltinFn);
    builtins.insert("iscntrl".to_string(), f_iscntrl as BuiltinFn);
    builtins.insert("ispunct".to_string(), f_ispunct as BuiltinFn);
    builtins.insert("isxdigit".to_string(), f_isxdigit as BuiltinFn);
    builtins.insert("isascii".to_string(), f_isascii as BuiltinFn);
    builtins.insert("toupper".to_string(), f_toupper as BuiltinFn);
    builtins.insert("tolower".to_string(), f_tolower as BuiltinFn);
    builtins.insert("strrev".to_string(), f_strrev as BuiltinFn);
    // Advanced modular arithmetic functions
    builtins.insert("pmod".to_string(), f_pmod as BuiltinFn);
    builtins.insert("quomod".to_string(), f_quomod as BuiltinFn);
    builtins.insert("quo".to_string(), f_quo as BuiltinFn);
    builtins.insert("rem".to_string(), f_rem as BuiltinFn);
    builtins.insert("hnrmod".to_string(), f_hnrmod as BuiltinFn);
    // Rational approximations
    builtins.insert("appr".to_string(), f_appr as BuiltinFn);
    builtins.insert("cfappr".to_string(), f_cfappr as BuiltinFn);
    builtins.insert("cfsim".to_string(), f_cfsim as BuiltinFn);
    builtins.insert("scale".to_string(), f_scale as BuiltinFn);
    // Matrix operations
    builtins.insert("dp".to_string(), f_dp as BuiltinFn);
    builtins.insert("matdim".to_string(), f_matdim as BuiltinFn);
    builtins.insert("mattrans".to_string(), f_mattrans as BuiltinFn);
    builtins.insert("mattrace".to_string(), f_mattrace as BuiltinFn);
    builtins.insert("det".to_string(), f_det as BuiltinFn);
    builtins.insert("param".to_string(), f_param as BuiltinFn);
    builtins.insert("inverse".to_string(), f_inverse as BuiltinFn);
    builtins.insert("matsum".to_string(), f_matsum as BuiltinFn);
    builtins.insert("matmin".to_string(), f_matmin as BuiltinFn);
    builtins.insert("matmax".to_string(), f_matmax as BuiltinFn);
    builtins.insert("matfill".to_string(), f_matfill as BuiltinFn);
    builtins.insert("catalan".to_string(), f_catalan as BuiltinFn);
    // Bitwise operations
    builtins.insert("and".to_string(), f_and as BuiltinFn);
    builtins.insert("or".to_string(), f_or as BuiltinFn);
    builtins.insert("xor".to_string(), f_xor as BuiltinFn);
    builtins.insert("comp".to_string(), f_comp as BuiltinFn);
    builtins.insert("lshift".to_string(), f_lshift as BuiltinFn);
    builtins.insert("rshift".to_string(), f_rshift as BuiltinFn);
    builtins.insert("bit".to_string(), f_bit as BuiltinFn);
    builtins.insert("highbit".to_string(), f_highbit as BuiltinFn);
    builtins.insert("lowbit".to_string(), f_lowbit as BuiltinFn);
    builtins.insert("fcnt".to_string(), f_fcnt as BuiltinFn);
    builtins.insert("digits".to_string(), f_digits as BuiltinFn);
    // List operations
    builtins.insert("list".to_string(), f_list as BuiltinFn);
    builtins.insert("size".to_string(), f_size as BuiltinFn);
    builtins.insert("append".to_string(), f_append as BuiltinFn);
    builtins.insert("first".to_string(), f_first as BuiltinFn);
    builtins.insert("last".to_string(), f_last as BuiltinFn);
    builtins.insert("slice".to_string(), f_slice as BuiltinFn);
    // String operations
    builtins.insert("strlen".to_string(), f_strlen as BuiltinFn);
    builtins.insert("index".to_string(), f_index as BuiltinFn);
    builtins.insert("isalpha".to_string(), f_isalpha as BuiltinFn);
    builtins.insert("isdigit".to_string(), f_isdigit as BuiltinFn);
    builtins.insert("isspace".to_string(), f_isspace as BuiltinFn);
    // Type operations
    builtins.insert("typeof".to_string(), f_typeof as BuiltinFn);
    builtins.insert("isnan".to_string(), f_isnan as BuiltinFn);
    builtins.insert("isinf".to_string(), f_isinf as BuiltinFn);
    // Angle conversions
    builtins.insert("d2r".to_string(), f_d2r as BuiltinFn);
    builtins.insert("r2d".to_string(), f_r2d as BuiltinFn);
    builtins.insert("d2g".to_string(), f_d2g as BuiltinFn);
    builtins.insert("g2r".to_string(), f_g2r as BuiltinFn);
    builtins.insert("g2d".to_string(), f_g2d as BuiltinFn);
    // Hash & associative arrays (Phase 5.5)
    builtins.insert("assoc".to_string(), f_assoc as BuiltinFn);
    builtins.insert("indices".to_string(), f_indices as BuiltinFn);
    builtins.insert("insert".to_string(), f_insert as BuiltinFn);
    builtins.insert("delete".to_string(), f_delete as BuiltinFn);
    builtins.insert("count".to_string(), f_count as BuiltinFn);
    builtins.insert("join".to_string(), f_join as BuiltinFn);
    // Error & exception handling (Phase 6.3)
    builtins.insert("errcount".to_string(), f_errcount as BuiltinFn);
    builtins.insert("errmax".to_string(), f_errmax as BuiltinFn);
    builtins.insert("errno".to_string(), f_errno as BuiltinFn);
    builtins.insert("errsym".to_string(), f_errsym as BuiltinFn);
    builtins.insert("error".to_string(), f_error as BuiltinFn);
    builtins.insert("newerror".to_string(), f_newerror as BuiltinFn);
    builtins.insert("warn".to_string(), f_warn as BuiltinFn);
    // File I/O (Phase 6.1)
    builtins.insert("fopen".to_string(), f_fopen as BuiltinFn);
    builtins.insert("fclose".to_string(), f_fclose as BuiltinFn);
    builtins.insert("fgets".to_string(), f_fgets as BuiltinFn);
    builtins.insert("fgetc".to_string(), f_fgetc as BuiltinFn);
    builtins.insert("fputs".to_string(), f_fputs as BuiltinFn);
    builtins.insert("fputc".to_string(), f_fputc as BuiltinFn);
    builtins.insert("seek".to_string(), f_seek as BuiltinFn);
    builtins.insert("tell".to_string(), f_tell as BuiltinFn);
    builtins.insert("eof".to_string(), f_eof as BuiltinFn);
    builtins.insert("remove".to_string(), f_remove as BuiltinFn);
    builtins.insert("rename".to_string(), f_rename as BuiltinFn);
    // Additional File I/O functions (Phase 6.1 extended)
    builtins.insert("fflush".to_string(), f_fflush as BuiltinFn);
    builtins.insert("rewind".to_string(), f_rewind as BuiltinFn);
    builtins.insert("fileno".to_string(), f_fileno as BuiltinFn);
    builtins.insert("fread".to_string(), f_fread as BuiltinFn);
    builtins.insert("fwrite".to_string(), f_fwrite as BuiltinFn);
    builtins.insert("fseek".to_string(), f_fseek as BuiltinFn);
    builtins.insert("fprintf".to_string(), f_fprintf as BuiltinFn);
    builtins.insert("fscan".to_string(), f_fscan as BuiltinFn);
    builtins.insert("fscanf".to_string(), f_fscanf as BuiltinFn);
    // File system operations (Phase 6.1 final)
    builtins.insert("fsize".to_string(), f_fsize as BuiltinFn);
    builtins.insert("exists".to_string(), f_exists as BuiltinFn);
    builtins.insert("isdir".to_string(), f_isdir as BuiltinFn);
    builtins.insert("mkdir".to_string(), f_mkdir as BuiltinFn);
    // Memory & stack management (Phase 6.2)
    builtins.insert("blk".to_string(), f_blk as BuiltinFn);
    builtins.insert("blkcpy".to_string(), f_blkcpy as BuiltinFn);
    builtins.insert("blkfree".to_string(), f_blkfree as BuiltinFn);
    builtins.insert("blocks".to_string(), f_blocks as BuiltinFn);
    builtins.insert("free".to_string(), f_free as BuiltinFn);
    builtins.insert("freeglobals".to_string(), f_freeglobals as BuiltinFn);
    builtins.insert("push".to_string(), f_push as BuiltinFn);
    builtins.insert("pop".to_string(), f_pop as BuiltinFn);
    builtins.insert("depth".to_string(), f_depth as BuiltinFn);
    // Memory address functions (Phase 6.2 extended)
    builtins.insert("blksize".to_string(), f_blksize as BuiltinFn);
    builtins.insert("peek".to_string(), f_peek as BuiltinFn);
    builtins.insert("poke".to_string(), f_poke as BuiltinFn);
    builtins.insert("memread".to_string(), f_memread as BuiltinFn);
    // Command & script functions (Phase 6.4)
    builtins.insert("argv".to_string(), f_argv as BuiltinFn);
    builtins.insert("cmdbuf".to_string(), f_cmdbuf as BuiltinFn);
    builtins.insert("command".to_string(), f_command as BuiltinFn);
    builtins.insert("eval".to_string(), f_eval as BuiltinFn);
    // Obscure trigonometric variants (Phase 6.5)
    builtins.insert("haversin".to_string(), f_haversin as BuiltinFn);
    builtins.insert("versin".to_string(), f_versin as BuiltinFn);
    builtins.insert("coversin".to_string(), f_coversin as BuiltinFn);
    builtins.insert("exsecant".to_string(), f_exsecant as BuiltinFn);
    builtins.insert("chord".to_string(), f_chord as BuiltinFn);
    builtins.insert("semiversin".to_string(), f_semiversin as BuiltinFn);
    builtins.insert("hacoversin".to_string(), f_hacoversin as BuiltinFn);
    builtins.insert("vers".to_string(), f_vers as BuiltinFn);
    builtins.insert("exsec".to_string(), f_exsec as BuiltinFn);
    builtins.insert("vercosin".to_string(), f_vercosin as BuiltinFn);
    builtins.insert("vercos".to_string(), f_vercos as BuiltinFn);
    builtins.insert("covercosin".to_string(), f_covercosin as BuiltinFn);
    builtins.insert("covercos".to_string(), f_covercos as BuiltinFn);
    builtins.insert("cohaversin".to_string(), f_cohaversin as BuiltinFn);
    builtins.insert("hacovercosin".to_string(), f_hacovercosin as BuiltinFn);
    builtins.insert("excosec".to_string(), f_excosec as BuiltinFn);
    builtins.insert("excsc".to_string(), f_excsc as BuiltinFn);
    builtins.insert("hav".to_string(), f_hav as BuiltinFn);
    builtins.insert("crd".to_string(), f_crd as BuiltinFn);
    builtins.insert("cvs".to_string(), f_cvs as BuiltinFn);
    builtins.insert("havercos".to_string(), f_havercos as BuiltinFn);
    // Cryptographic & hashing (Phase 6.6)
    builtins.insert("sha1".to_string(), f_sha1 as BuiltinFn);
    builtins.insert("md5".to_string(), f_md5 as BuiltinFn);
    builtins.insert("crc32".to_string(), f_crc32 as BuiltinFn);

    // String operations (Phase 7)
    builtins.insert("substr".to_string(), f_substr as BuiltinFn);
    builtins.insert("str".to_string(), f_str as BuiltinFn);
    builtins.insert("replace".to_string(), f_replace as BuiltinFn);
    builtins.insert("split".to_string(), f_split as BuiltinFn);
    builtins.insert("ltrim".to_string(), f_ltrim as BuiltinFn);
    builtins.insert("rtrim".to_string(), f_rtrim as BuiltinFn);
    builtins.insert("trim".to_string(), f_trim as BuiltinFn);
    builtins.insert("repeat".to_string(), f_repeat as BuiltinFn);
    builtins.insert("startswith".to_string(), f_startswith as BuiltinFn);
    builtins.insert("endswith".to_string(), f_endswith as BuiltinFn);
    builtins.insert("lpad".to_string(), f_lpad as BuiltinFn);
    builtins.insert("rpad".to_string(), f_rpad as BuiltinFn);
    builtins.insert("ord".to_string(), f_ord as BuiltinFn);
    builtins.insert("chr".to_string(), f_chr as BuiltinFn);
    builtins.insert("swapcase".to_string(), f_swapcase as BuiltinFn);
    builtins.insert("title".to_string(), f_title as BuiltinFn);

    // List operations (Phase 8)
    builtins.insert("sort".to_string(), f_sort as BuiltinFn);
    builtins.insert("rsort".to_string(), f_rsort as BuiltinFn);
    builtins.insert("reverse".to_string(), f_reverse_list as BuiltinFn);
    builtins.insert("unique".to_string(), f_unique as BuiltinFn);
    builtins.insert("min".to_string(), f_min_list as BuiltinFn);
    builtins.insert("max".to_string(), f_max_list as BuiltinFn);
    builtins.insert("sum".to_string(), f_sum_list as BuiltinFn);
    builtins.insert("product".to_string(), f_product as BuiltinFn);
    builtins.insert("find".to_string(), f_find as BuiltinFn);
    builtins.insert("contains".to_string(), f_contains_list as BuiltinFn);
    builtins.insert("flatten".to_string(), f_flatten as BuiltinFn);
    builtins.insert("zip".to_string(), f_zip as BuiltinFn);
    builtins.insert("range".to_string(), f_range as BuiltinFn);

    // Variable/scope management (Phase 9)
    builtins.insert("vars".to_string(), f_vars as BuiltinFn);
    builtins.insert("defined".to_string(), f_defined as BuiltinFn);
    builtins.insert("undefine".to_string(), f_undefine as BuiltinFn);
    builtins.insert("del".to_string(), f_del as BuiltinFn);
    builtins.insert("type".to_string(), f_type_name as BuiltinFn);
    builtins.insert("sizeof".to_string(), f_sizeof as BuiltinFn);
    builtins.insert("memsize".to_string(), f_memsize as BuiltinFn);
    builtins.insert("name".to_string(), f_name as BuiltinFn);
    builtins.insert("calclevel".to_string(), f_calclevel as BuiltinFn);
    builtins.insert("inputlevel".to_string(), f_inputlevel as BuiltinFn);
    builtins.insert("calcpath".to_string(), f_calcpath as BuiltinFn);
    builtins.insert("saveval".to_string(), f_saveval as BuiltinFn);
    builtins.insert("env".to_string(), f_env as BuiltinFn);
    builtins.insert("dump".to_string(), f_dump as BuiltinFn);

    // Residue class & modular operations (Phase 6.7)
    builtins.insert("rc".to_string(), f_rc as BuiltinFn);
    builtins.insert("rcadd".to_string(), f_rcadd as BuiltinFn);
    builtins.insert("rcsub".to_string(), f_rcsub as BuiltinFn);
    builtins.insert("rcmul".to_string(), f_rcmul as BuiltinFn);
    builtins.insert("rcinv".to_string(), f_rcinv as BuiltinFn);
    builtins.insert("rceq".to_string(), f_rceq as BuiltinFn);
    builtins.insert("rcneg".to_string(), f_rcneg as BuiltinFn);
    builtins.insert("rcdiv".to_string(), f_rcdiv as BuiltinFn);
    // I/O & Formatting functions (Phase 10)
    builtins.insert("println".to_string(), f_println as BuiltinFn);
    builtins.insert("puts".to_string(), f_puts as BuiltinFn);
    builtins.insert("getline".to_string(), f_getline as BuiltinFn);
    builtins.insert("input".to_string(), f_input as BuiltinFn);
    builtins.insert("printf".to_string(), f_printf as BuiltinFn);
    builtins.insert("sprintf".to_string(), f_sprintf as BuiltinFn);
    builtins.insert("format".to_string(), f_format as BuiltinFn);
    builtins.insert("debug".to_string(), f_debug as BuiltinFn);
    builtins.insert("hex".to_string(), f_hex as BuiltinFn);
    builtins.insert("oct".to_string(), f_oct as BuiltinFn);
    builtins.insert("bin".to_string(), f_bin as BuiltinFn);
    // Math Extensions (Phase 11)
    builtins.insert("mean".to_string(), f_mean as BuiltinFn);
    builtins.insert("median".to_string(), f_median as BuiltinFn);
    builtins.insert("variance".to_string(), f_variance as BuiltinFn);
    builtins.insert("stdev".to_string(), f_stdev as BuiltinFn);
    builtins.insert("clz".to_string(), f_clz as BuiltinFn);
    builtins.insert("ctz".to_string(), f_ctz as BuiltinFn);
    builtins.insert("nextpow2".to_string(), f_nextpow2 as BuiltinFn);
    builtins.insert("prevpow2".to_string(), f_prevpow2 as BuiltinFn);
    builtins.insert("ispow2".to_string(), f_ispow2 as BuiltinFn);
    builtins.insert("hammingdist".to_string(), f_hammingdist as BuiltinFn);
    builtins.insert("gray".to_string(), f_gray as BuiltinFn);
    builtins.insert("igray".to_string(), f_igray as BuiltinFn);
    builtins.insert("popcount".to_string(), f_popcount as BuiltinFn);
    builtins.insert("rms".to_string(), f_rms as BuiltinFn);
    builtins.insert("gmean".to_string(), f_gmean as BuiltinFn);
    builtins.insert("hmean".to_string(), f_hmean as BuiltinFn);
    // System & Utility functions (Phase 12)
    builtins.insert("version".to_string(), f_version as BuiltinFn);
    builtins.insert("platform".to_string(), f_platform as BuiltinFn);
    builtins.insert("hostname".to_string(), f_hostname as BuiltinFn);
    builtins.insert("pid".to_string(), f_pid as BuiltinFn);
    builtins.insert("username".to_string(), f_username as BuiltinFn);
    builtins.insert("homedir".to_string(), f_homedir as BuiltinFn);
    builtins.insert("tmpdir".to_string(), f_tmpdir as BuiltinFn);
    builtins.insert("pwd".to_string(), f_pwd as BuiltinFn);
    builtins.insert("cd".to_string(), f_cd as BuiltinFn);
    builtins.insert("getuid".to_string(), f_getuid as BuiltinFn);
    builtins.insert("arch".to_string(), f_arch as BuiltinFn);
    builtins.insert("uname".to_string(), f_uname as BuiltinFn);
    // Advanced Operations (Phase 13)
    builtins.insert("matmul".to_string(), f_matmul as BuiltinFn);
    builtins.insert("polyval".to_string(), f_polyval as BuiltinFn);
    builtins.insert("dot".to_string(), f_dot as BuiltinFn);
    builtins.insert("norm".to_string(), f_norm as BuiltinFn);
    builtins.insert("polyderiv".to_string(), f_polyderiv as BuiltinFn);
    builtins.insert("union".to_string(), f_union as BuiltinFn);
    builtins.insert("intersection".to_string(), f_intersection as BuiltinFn);
    builtins.insert("difference".to_string(), f_difference as BuiltinFn);
    builtins.insert("subset".to_string(), f_subset as BuiltinFn);
    builtins.insert("interp".to_string(), f_interp as BuiltinFn);
    builtins.insert("cumsum".to_string(), f_cumsum as BuiltinFn);
    builtins.insert("diff".to_string(), f_diff as BuiltinFn);
    builtins.insert("mode".to_string(), f_mode as BuiltinFn);
    // Final functions to reach 100% coverage
    builtins.insert("trunc".to_string(), f_trunc as BuiltinFn);
    builtins.insert("exp2".to_string(), f_exp2 as BuiltinFn);
    builtins.insert("exp10".to_string(), f_exp10 as BuiltinFn);
    builtins.insert("pow10".to_string(), f_pow10 as BuiltinFn);
    builtins.insert("expm1".to_string(), f_expm1 as BuiltinFn);
    builtins.insert("log1p".to_string(), f_log1p as BuiltinFn);
}

pub fn catalog() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("abs", "abs(x)", "absolute value"),
        ("sgn", "sgn(x)", "sign: -1, 0, or 1"),
        ("int", "int(x)", "integer part"),
        ("frac", "frac(x)", "fractional part"),
        ("floor", "floor(x)", "largest integer <= x"),
        ("ceil", "ceil(x)", "smallest integer >= x"),
        ("round", "round(x)", "round to nearest integer"),
        ("min", "min(x,...)", "minimum"),
        ("max", "max(x,...)", "maximum"),
        ("avg", "avg(x,...)", "average"),
        ("gcd", "gcd(x,y)", "greatest common divisor"),
        ("lcm", "lcm(x,y)", "least common multiple"),
        ("mod", "mod(x,y)", "modulus"),
        (
            "sqrt",
            "sqrt(x)",
            "square root (returns complex for negative x)",
        ),
        ("root", "root(x,n)", "nth root"),
        ("cbrt", "cbrt(x)", "cube root"),
        ("isqrt", "isqrt(x)", "integer square root"),
        ("iroot", "iroot(x,n)", "integer nth root"),
        ("re", "re(z)", "real part of complex number"),
        ("im", "im(z)", "imaginary part of complex number"),
        ("arg", "arg(z)", "argument (phase angle) of complex number"),
        ("fact", "fact(n)", "factorial"),
        ("comb", "comb(n,k)", "combinations"),
        ("perm", "perm(n,k)", "permutations"),
        ("fib", "fib(n)", "nth Fibonacci number"),
        ("isprime", "isprime(n)", "is n prime? (1 or 0)"),
        ("nextprime", "nextprime(n)", "next prime after n"),
        ("prevprime", "prevprime(n)", "previous prime before n"),
        (
            "config",
            "config(name[,val])",
            "read or set a named config item",
        ),
        ("display", "display([n])", "read or set displayed digits"),
        (
            "epsilon",
            "epsilon([e])",
            "read or set the largest error of results that are not exact",
        ),
        (
            "places",
            "places(x[,base])",
            "digits after the point, -1 if infinite",
        ),
        (
            "base2",
            "base2([b])",
            "read or set the second base that numbers are shown in, 0 for none",
        ),
        ("hash", "hash(x,...)", "stable hash of values"),
        (
            "scan",
            "scan(x, ...)",
            "read a line of standard input and store the values it holds",
        ),
        (
            "scanf",
            "scanf(fmt, x, ...)",
            "read standard input by a format and store what it finds",
        ),
        ("rcin", "rcin(x,m)", "convert into REDC form: x*R mod m"),
        ("rcout", "rcout(x,m)", "convert out of REDC form: x/R mod m"),
        ("rcpow", "rcpow(x,k,m)", "x^k within the REDC domain"),
        ("rcsq", "rcsq(x,m)", "x^2 within the REDC domain"),
        (
            "freebernoulli",
            "freebernoulli()",
            "forget the Bernoulli numbers kept",
        ),
        (
            "freeeuler",
            "freeeuler()",
            "accepted; no Euler numbers are kept",
        ),
        (
            "freeredc",
            "freeredc()",
            "accepted; no REDC values are kept",
        ),
        (
            "freestatics",
            "freestatics()",
            "make the static variables of functions null",
        ),
        ("runtime", "runtime()", "CPU time used, in seconds"),
        ("links", "links(name)", "number of hard links to a file"),
        ("ltol", "ltol(a[,eps])", "leg-to-leg: sqrt(1 - a^2)"),
        (
            "ferror",
            "ferror(fd)",
            "1 if descriptor is in an error state",
        ),
        (
            "fgetstr",
            "fgetstr(fd)",
            "next line without newline (null at EOF)",
        ),
        (
            "fgetfield",
            "fgetfield(fd)",
            "next whitespace-delimited token (null at EOF)",
        ),
        (
            "fgetfile",
            "fgetfile(fd)",
            "rest of the file from current position",
        ),
        (
            "fgetline",
            "fgetline(fd)",
            "read a line without its newline",
        ),
        (
            "fpathopen",
            "fpathopen(name,mode[,path])",
            "open searching a :-separated path list (default CALCPATH)",
        ),
        (
            "freopen",
            "freopen(fd,mode[,name])",
            "reuse a descriptor for a file",
        ),
        (
            "files",
            "files([fd])",
            "open descriptors, or the filename of one",
        ),
        (
            "access",
            "access(file [,mode])",
            "null if a file exists and allows mode, else an error",
        ),
        (
            "calc_tty",
            "calc_tty()",
            "null on a terminal, else an error",
        ),
        (
            "custom",
            "custom([name [,args]])",
            "call a custom function (needs -C)",
        ),
        ("estr", "estr(x)", "text that gives x when evaluated"),
        (
            "prompt",
            "prompt(x)",
            "show x and read a line from the terminal",
        ),
        (
            "stoponerror",
            "stoponerror([n])",
            "set whether errors end the program",
        ),
        (
            "protect",
            "protect(x [,status [,depth]])",
            "the protection status of a variable, or change it",
        ),
        ("isatty", "isatty(fd)", "1 if descriptor is a terminal"),
        ("ungetc", "ungetc(fd)", "push last-read byte back"),
        (
            "cp",
            "cp(a, b)",
            "cross product of two matrices with 3 elements",
        ),
        (
            "cp",
            "cp(\"from\", \"to\")",
            "copy a file; gives its size in octets",
        ),
        (
            "rm",
            "rm([\"-f\",] name, ...)",
            "delete files; -f ignores missing ones",
        ),
        ("feof", "feof(fd)", "1 at end of file (alias for eof)"),
        (
            "ftell",
            "ftell(fd)",
            "current file position (alias for tell)",
        ),
        (
            "fputstr",
            "fputstr(fd,s,...)",
            "write strings, each ending in NUL",
        ),
        ("head", "head(list,n)", "first n elements"),
        ("tail", "tail(list,n)", "last n elements"),
        (
            "segment",
            "segment(list,start[,end])",
            "elements start..end inclusive (0-based)",
        ),
        ("makelist", "makelist(n)", "list of n nulls"),
        (
            "select",
            "select(list, \"f\")",
            "the elements for which the function f is true",
        ),
        (
            "forall",
            "forall(list, \"f\")",
            "call the function f on every element",
        ),
        (
            "modify",
            "modify(list, \"f\")",
            "replace each element by f(element)",
        ),
        (
            "search",
            "search(list,value[,start])",
            "index of first match, or null",
        ),
        (
            "rsearch",
            "rsearch(list,value[,start])",
            "index of last match, or null",
        ),
        (
            "copy",
            "copy(src, dst [,ssi [,num [,dsi]]])",
            "copy elements, octets or characters into a list, matrix, block or string",
        ),
        ("cmp", "cmp(a,b)", "compare values (-1/0/1)"),
        ("swap", "swap(a,b)", "exchange the values of two variables"),
        ("test", "test(x)", "1 if x is true (nonzero/nonempty)"),
        ("null", "null()", "the null value"),
        ("frem", "frem(x,y)", "x with all factors of y removed"),
        ("lcmfact", "lcmfact(n)", "lcm of 1..n"),
        ("pfact", "pfact(n)", "product of primes <= n (primorial)"),
        ("pix", "pix(n)", "number of primes <= n"),
        (
            "mmin",
            "mmin(x,m)",
            "residue of x mod m with minimal absolute value",
        ),
        ("minv", "minv(a,m)", "modular inverse of a mod m"),
        ("meq", "meq(a, b, m)", "1 if a and b are equal mod m"),
        ("mne", "mne(a, b, m)", "1 if a and b differ mod m"),
        ("power", "power(x,y[,eps])", "x^y computed to epsilon"),
        (
            "poly",
            "poly(a_n,...,a_0,x)",
            "polynomial evaluation (or poly(list,x))",
        ),
        (
            "polar",
            "polar(r,theta[,eps])",
            "complex from polar coordinates",
        ),
        ("ssq", "ssq(x,...)", "sum of squares (lists included)"),
        (
            "setbit",
            "setbit(s, n [,v])",
            "set bit n of a string, or clear it when v is 0",
        ),
        ("randombit", "randombit([n])", "integer of n random bits"),
        ("popcnt", "popcnt(x)", "count set bits (alias for popcount)"),
        (
            "d2dm",
            "d2dm(x, d, m [,rnd])",
            "store x as degrees and minutes, and give x mod 360",
        ),
        (
            "d2dms",
            "d2dms(x, d, m, s [,rnd])",
            "store x as degrees, minutes and seconds, and give x mod 360",
        ),
        ("dm2d", "dm2d(d,m)", "degrees+minutes to degrees"),
        (
            "dms2d",
            "dms2d(d,m,s)",
            "degrees+minutes+seconds to degrees",
        ),
        (
            "g2gm",
            "g2gm(x, g, m [,rnd])",
            "store x as gradians and minutes, and give x mod 400",
        ),
        (
            "g2gms",
            "g2gms(x, g, m, s [,rnd])",
            "store x as gradians, minutes and seconds, and give x mod 400",
        ),
        ("gm2g", "gm2g(g,m)", "gradians+minutes to gradians"),
        (
            "gms2g",
            "gms2g(g,m,s)",
            "gradians+minutes+seconds to gradians",
        ),
        (
            "h2hm",
            "h2hm(x, h, m [,rnd])",
            "store x as hours and minutes, and give x mod 24",
        ),
        (
            "h2hms",
            "h2hms(x, h, m, s [,rnd])",
            "store x as hours, minutes and seconds, and give x mod 24",
        ),
        ("hm2h", "hm2h(h,m)", "hours+minutes to hours"),
        ("hms2h", "hms2h(h,m,s)", "hours+minutes+seconds to hours"),
        ("r2g", "r2g(x)", "radians to gradians"),
        (
            "near",
            "near(x, y [,eps])",
            "-1, 0 or 1 as |x-y| is less than, equal to or greater than eps",
        ),
        ("aversin", "aversin(x [,eps])", "inverse versine: acos(1-x)"),
        (
            "avercos",
            "avercos(x [,eps])",
            "inverse vercosine: acos(x-1)",
        ),
        (
            "acoversin",
            "acoversin(x [,eps])",
            "inverse coversine: asin(1-x)",
        ),
        (
            "acovercos",
            "acovercos(x [,eps])",
            "inverse covercosine: asin(x-1)",
        ),
        (
            "ahaversin",
            "ahaversin(x [,eps])",
            "inverse haversine: acos(1-2x)",
        ),
        (
            "ahavercos",
            "ahavercos(x [,eps])",
            "inverse havercosine: acos(2x-1)",
        ),
        (
            "ahacoversin",
            "ahacoversin(x [,eps])",
            "inverse hacoversine: asin(1-2x)",
        ),
        (
            "ahacovercos",
            "ahacovercos(x [,eps])",
            "inverse hacovercosine: asin(2x-1)",
        ),
        ("aexsec", "aexsec(x [,eps])", "inverse exsecant: asec(x+1)"),
        (
            "aexcsc",
            "aexcsc(x [,eps])",
            "inverse excosecant: acsc(x+1)",
        ),
        ("acrd", "acrd(x [,eps])", "inverse chord: 2*asin(x/2)"),
        (
            "hacovercos",
            "hacovercos(x [,eps])",
            "hacovercosine: (1 + sin(x)) / 2",
        ),
        ("strcat", "strcat(s1,s2,...)", "concatenate strings"),
        ("strcmp", "strcmp(s1,s2)", "compare strings (-1/0/1)"),
        (
            "strcasecmp",
            "strcasecmp(s1,s2)",
            "case-insensitive compare",
        ),
        ("strncmp", "strncmp(s1,s2,n)", "compare first n characters"),
        (
            "strncasecmp",
            "strncasecmp(s1,s2,n)",
            "case-insensitive compare of first n chars",
        ),
        (
            "strcpy",
            "strcpy(dst, src)",
            "copy a string into another, which keeps its length",
        ),
        (
            "strncpy",
            "strncpy(dst, src, n)",
            "copy at most n characters of a string into another",
        ),
        (
            "strpos",
            "strpos(haystack,needle)",
            "1-based position of needle, 0 if absent",
        ),
        ("strerror", "strerror([code])", "message for an error code"),
        (
            "char",
            "char(x)",
            "character for a code, or first char of string",
        ),
        ("digit", "digit(x,n[,base])", "digit of x at base^n place"),
        (
            "strscan",
            "strscan(s, x, ...)",
            "store the values that a string holds; gives how many",
        ),
        (
            "strscanf",
            "strscanf(s, fmt, x, ...)",
            "read a string by a format and store what it finds",
        ),
        (
            "strtolower",
            "strtolower(s)",
            "lowercase (alias for tolower)",
        ),
        (
            "strtoupper",
            "strtoupper(s)",
            "uppercase (alias for toupper)",
        ),
        (
            "strprintf",
            "strprintf(fmt,...)",
            "formatted string (alias for sprintf)",
        ),
        ("iseven", "iseven(x)", "1 if x is an even integer"),
        ("isodd", "isodd(x)", "1 if x is an odd integer"),
        ("isint", "isint(x)", "1 if x is an integer"),
        ("isnum", "isnum(x)", "1 if x is a number (real or complex)"),
        ("isreal", "isreal(x)", "1 if x is a real number"),
        ("isstr", "isstr(x)", "1 if x is a string"),
        ("islist", "islist(x)", "1 if x is a list"),
        ("isnull", "isnull(x)", "1 if x is null"),
        ("isassoc", "isassoc(x)", "1 if x is an associative array"),
        ("ishash", "ishash(x)", "2 for a SHA-1 state, else 0"),
        ("ismat", "ismat(x)", "1 if x is a matrix"),
        ("isident", "isident(m)", "1 if m is an identity matrix"),
        (
            "iserror",
            "iserror(x)",
            "the number of an error value, 0 for other values",
        ),
        (
            "ismult",
            "ismult(x,y)",
            "1 if x is an integer multiple of y",
        ),
        ("isrel", "isrel(x,y)", "1 if x and y are relatively prime"),
        ("issq", "issq(x)", "1 if x is a perfect square (rational)"),
        (
            "issimple",
            "issimple(x)",
            "1 if x is a simple value (number/string/null)",
        ),
        ("istype", "istype(x,y)", "1 if x and y have the same type"),
        ("isfile", "isfile(x)", "1 if x is an open file descriptor"),
        (
            "isdefined",
            "isdefined(name)",
            "1 builtin, 2 user function, 0 neither",
        ),
        ("isrand", "isrand(x)", "1 if x is a state of rand()"),
        ("israndom", "israndom(x)", "1 if x is a state of random()"),
        ("isconfig", "isconfig(x)", "1 if x is a saved configuration"),
        ("isobj", "isobj(x)", "1 if x is an object made by obj"),
        (
            "isobjtype",
            "isobjtype(name)",
            "1 if there is an object type of this name",
        ),
        (
            "isptr",
            "isptr(x)",
            "1 for an octet pointer, 2 for a value pointer, else 0",
        ),
        (
            "isblk",
            "isblk(x)",
            "1 if x is a block, 2 if it has a name, else 0",
        ),
        ("isoctet", "isoctet(x)", "1 if x is an octet of a block"),
        (
            "nextcand",
            "nextcand(n[,count[,skip[,residue[,modulus]]]])",
            "next probable prime after n (optional residue mod modulus)",
        ),
        (
            "prevcand",
            "prevcand(n[,count[,skip[,residue[,modulus]]]])",
            "previous probable prime before n (optional residue mod modulus)",
        ),
        (
            "gcdrem",
            "gcdrem(x,y)",
            "remove from x all prime factors shared with y",
        ),
        (
            "bround",
            "bround(x[,places])",
            "round x to given number of binary places",
        ),
        (
            "btrunc",
            "btrunc(x[,places])",
            "truncate x to given number of binary places",
        ),
        (
            "factor",
            "factor(n[,limit[,err]])",
            "smallest prime factor up to limit, else 1",
        ),
        (
            "factors",
            "factors(n)",
            "prime factorization (returns list)",
        ),
        (
            "lfactor",
            "lfactor(x[,count])",
            "small factor among count primes, or largest",
        ),
        (
            "ptest",
            "ptest(n [,count [,skip]])",
            "1 if n passes count tests for being prime, else 0",
        ),
        ("euler", "euler(n)", "Euler number E_n"),
        ("bernoulli", "bernoulli(n)", "Bernoulli number B_n"),
        ("jacobi", "jacobi(a,n)", "Jacobi symbol (a|n)"),
        ("num", "num(x)", "numerator"),
        ("den", "den(x)", "denominator"),
        ("pi", "pi([eps])", "the number pi"),
        ("e", "e()", "the number e"),
        (
            "base",
            "base([ibase[,obase]])",
            "get/set input and output base (2-36)",
        ),
        ("exp", "exp(x [,eps])", "e^x"),
        ("ln", "ln(x [,eps])", "natural logarithm"),
        ("log", "log(x [,eps])", "base-10 logarithm"),
        ("log2", "log2(x [,eps])", "base-2 logarithm"),
        ("logn", "logn(x,n [,eps])", "logarithm base n"),
        ("ilog10", "ilog10(x)", "integer log base 10"),
        ("ilog2", "ilog2(x)", "integer log base 2"),
        ("ilog", "ilog(x [,b])", "integer log base b, or base e"),
        ("ilogn", "ilogn(x,n)", "integer log base n"),
        ("sin", "sin(x [,eps])", "sine (radians)"),
        ("cos", "cos(x [,eps])", "cosine (radians)"),
        ("tan", "tan(x [,eps])", "tangent (radians)"),
        ("cot", "cot(x [,eps])", "cotangent (radians)"),
        ("sec", "sec(x [,eps])", "secant (radians)"),
        ("csc", "csc(x [,eps])", "cosecant (radians)"),
        ("asin", "asin(x [,eps])", "inverse sine"),
        ("acos", "acos(x [,eps])", "inverse cosine"),
        ("atan", "atan(x [,eps])", "inverse tangent"),
        ("atan2", "atan2(y,x [,eps])", "two-argument inverse tangent"),
        ("acot", "acot(x [,eps])", "inverse cotangent"),
        ("asec", "asec(x [,eps])", "inverse secant"),
        ("acsc", "acsc(x [,eps])", "inverse cosecant"),
        ("sinh", "sinh(x [,eps])", "hyperbolic sine"),
        ("cosh", "cosh(x [,eps])", "hyperbolic cosine"),
        ("tanh", "tanh(x [,eps])", "hyperbolic tangent"),
        ("coth", "coth(x [,eps])", "hyperbolic cotangent"),
        ("sech", "sech(x [,eps])", "hyperbolic secant"),
        ("csch", "csch(x [,eps])", "hyperbolic cosecant"),
        ("asinh", "asinh(x [,eps])", "inverse hyperbolic sine"),
        ("acosh", "acosh(x [,eps])", "inverse hyperbolic cosine"),
        ("atanh", "atanh(x [,eps])", "inverse hyperbolic tangent"),
        ("acoth", "acoth(x [,eps])", "inverse hyperbolic cotangent"),
        ("asech", "asech(x [,eps])", "inverse hyperbolic secant"),
        ("acsch", "acsch(x [,eps])", "inverse hyperbolic cosecant"),
        ("cas", "cas(x [,eps])", "cosine + sine"),
        (
            "cis",
            "cis(x [,eps])",
            "cos(x) + i*sin(x) (returns complex)",
        ),
        ("conj", "conj(x)", "complex conjugate"),
        ("round", "round(x[,places])", "round to decimal places"),
        ("hypot", "hypot(x,y [,eps])", "sqrt(x^2 + y^2)"),
        ("erf", "erf(x)", "error function"),
        ("erfc", "erfc(x)", "complementary error function"),
        ("gd", "gd(x [,eps])", "Gudermannian function"),
        ("agd", "agd(x [,eps])", "inverse Gudermannian function"),
        ("j0", "j0(x)", "Bessel function J0"),
        ("j1", "j1(x)", "Bessel function J1"),
        ("y0", "y0(x)", "Bessel function Y0 (second kind)"),
        ("y1", "y1(x)", "Bessel function Y1 (second kind)"),
        (
            "gamma",
            "gamma(x)",
            "gamma function (generalized factorial)",
        ),
        ("lgamma", "lgamma(x)", "log-gamma function"),
        (
            "polygamma",
            "polygamma(n,x)",
            "polygamma function (nth derivative of log-gamma)",
        ),
        ("zeta", "zeta(s)", "Riemann zeta function"),
        (
            "rand",
            "rand([[min,] beyond])",
            "random integer, 64 bits unless limited",
        ),
        (
            "random",
            "random([[min,] beyond])",
            "random integer of a cryptographic generator, 64 bits unless limited",
        ),
        ("randbit", "randbit([n])", "n random bits, or 1"),
        ("seed", "seed(s)", "set random seed"),
        (
            "srand",
            "srand([seed|table|state])",
            "seed rand(), returning the state before",
        ),
        ("srandom", "srandom([s])", "get or set the generator state"),
        ("randint", "randint(a,b)", "random integer in [a,b]"),
        (
            "randperm",
            "randperm(n)",
            "random permutation of 0..n-1 (returns list)",
        ),
        (
            "time",
            "time()",
            "current Unix timestamp (seconds since epoch)",
        ),
        (
            "systime",
            "systime()",
            "CPU time used by the system for this program, in seconds",
        ),
        ("ctime", "ctime()", "the date and time as text"),
        ("sleep", "sleep(s)", "sleep for s seconds"),
        ("getenv", "getenv(name)", "get environment variable"),
        ("putenv", "putenv(name[,value])", "set environment variable"),
        (
            "system",
            "system(cmd)",
            "execute shell command (returns exit code)",
        ),
        (
            "usertime",
            "usertime()",
            "CPU time used by this program itself, in seconds",
        ),
        ("isalnum", "isalnum(s)", "is alphanumeric (1 or 0)"),
        ("isupper", "isupper(s)", "is uppercase letter (1 or 0)"),
        ("islower", "islower(s)", "is lowercase letter (1 or 0)"),
        ("isprint", "isprint(s)", "is printable (1 or 0)"),
        ("isgraph", "isgraph(s)", "is visible character (1 or 0)"),
        ("iscntrl", "iscntrl(s)", "is control character (1 or 0)"),
        ("ispunct", "ispunct(s)", "is punctuation (1 or 0)"),
        ("isxdigit", "isxdigit(s)", "is hex digit (1 or 0)"),
        ("isascii", "isascii(s)", "1 if s is all ASCII"),
        ("toupper", "toupper(s)", "convert to uppercase"),
        ("tolower", "tolower(s)", "convert to lowercase"),
        ("strrev", "strrev(s)", "reverse string"),
        ("pmod", "pmod(x,n[,m])", "x^n mod m; or x mod n in [0,n)"),
        (
            "quomod",
            "quomod(x, y, q, r [,rnd])",
            "store quotient and remainder; gives whether there is a remainder",
        ),
        ("quo", "quo(x,y)", "quotient (floor(x/y))"),
        ("rem", "rem(x,y)", "remainder (x - y*floor(x/y))"),
        (
            "hnrmod",
            "hnrmod(v, h, n, r)",
            "v mod h*2^n+r, for r of -1, 0 or 1",
        ),
        (
            "appr",
            "appr(x[,eps[,mode]])",
            "multiple of eps near x, rounded per mode",
        ),
        (
            "cfappr",
            "cfappr(x[,maxd])",
            "continued fraction approximation",
        ),
        (
            "cfsim",
            "cfsim(x[,maxd])",
            "continued fraction simplification",
        ),
        ("scale", "scale(x, n)", "x * 2^n"),
        ("dp", "dp(a, b)", "dot product of two matrices"),
        ("matdim", "matdim(m)", "number of dimensions of a matrix"),
        ("mattrans", "mattrans(m)", "matrix transpose"),
        ("mattrace", "mattrace(m)", "matrix trace (sum of diagonal)"),
        (
            "param",
            "param(n)",
            "n-th argument of a function; param(0) counts them",
        ),
        ("det", "det(m)", "determinant of a square matrix"),
        (
            "inverse",
            "inverse(x)",
            "inverse of a square matrix, or 1/x",
        ),
        ("matsum", "matsum(m)", "sum of the numbers in a matrix"),
        (
            "matmin",
            "matmin(m, d)",
            "smallest index of dimension d (1 is the first)",
        ),
        (
            "matmax",
            "matmax(m, d)",
            "largest index of dimension d (1 is the first)",
        ),
        (
            "matfill",
            "matfill(m, v [,d])",
            "fill a matrix with v, and its diagonal with d",
        ),
        ("catalan", "catalan(n)", "Catalan number"),
        ("and", "and(x,y)", "bitwise AND"),
        ("or", "or(x,y)", "bitwise OR"),
        ("xor", "xor(x,...)", "bitwise XOR"),
        ("comp", "comp(x)", "bitwise complement"),
        ("lshift", "lshift(x,n)", "left shift by n bits"),
        ("rshift", "rshift(x,n)", "right shift by n bits"),
        ("bit", "bit(x,n)", "is bit n set? (1 or 0)"),
        ("highbit", "highbit(x)", "position of highest set bit"),
        ("lowbit", "lowbit(x)", "position of lowest set bit"),
        (
            "fcnt",
            "fcnt(x[,f])",
            "times f divides x, or count of set bits",
        ),
        (
            "digits",
            "digits(x[,base])",
            "number of digits (base 10 or specified)",
        ),
        ("list", "list(x,...)", "create a list from items"),
        ("size", "size(list)", "number of items in list"),
        ("append", "append(list,x,...)", "append items to list"),
        ("first", "first(list)", "get first item"),
        ("last", "last(list)", "get last item"),
        (
            "slice",
            "slice(list,start[,end])",
            "the elements from start up to, not including, end",
        ),
        ("strlen", "strlen(s)", "length of string"),
        (
            "index",
            "index(haystack,needle)",
            "find substring position (-1 if not found)",
        ),
        (
            "isalpha",
            "isalpha(s)",
            "is string all alphabetic? (1 or 0)",
        ),
        ("isdigit", "isdigit(s)", "is string all digits? (1 or 0)"),
        (
            "isspace",
            "isspace(s)",
            "is string all whitespace? (1 or 0)",
        ),
        ("typeof", "typeof(x)", "name of the type of x"),
        ("isnan", "isnan(x)", "is NaN? (always 0 for rationals)"),
        ("isinf", "isinf(x)", "is infinite? (always 0 for rationals)"),
        ("d2r", "d2r(x)", "degrees to radians"),
        ("r2d", "r2d(x)", "radians to degrees"),
        ("d2g", "d2g(x)", "degrees to gradians"),
        ("g2r", "g2r(x)", "gradians to radians"),
        ("g2d", "g2d(x)", "gradians to degrees"),
        // Hash & associative arrays (Phase 5.5)
        (
            "assoc",
            "assoc()",
            "an empty association; its indices may be of any type",
        ),
        (
            "indices",
            "indices(x, n)",
            "list of the indices of the n-th element of a matrix or association",
        ),
        (
            "insert",
            "insert(list, i, x, ...)",
            "insert values before element i of a list",
        ),
        (
            "delete",
            "delete(list, i)",
            "remove element i of a list and give it",
        ),
        ("count", "count(h)", "count key-value pairs in hash"),
        (
            "join",
            "join(list, ...)",
            "one list of the elements of several",
        ),
        (
            "join",
            "join(assoc, sep)",
            "the values of an association as text",
        ),
        // Error & exception handling (Phase 6.3)
        ("errcount", "errcount()", "number of errors occurred"),
        (
            "errmax",
            "errmax([n])",
            "read or set how many errors are allowed, -1 for no limit",
        ),
        (
            "errno",
            "errno([code])",
            "the last error number; with an argument, sets it",
        ),
        (
            "errsym",
            "errsym(code)",
            "symbol of an error number, or number of a symbol",
        ),
        ("error", "error([code])", "an error value of this number"),
        (
            "newerror",
            "newerror([text])",
            "an error value with a number of its own for this text",
        ),
        (
            "warn",
            "warn(msg)",
            "issue a warning (not counted as error)",
        ),
        // File I/O (Phase 6.1)
        (
            "fopen",
            "fopen(filename,mode)",
            "open file (mode: 'r', 'w', 'a')",
        ),
        ("fclose", "fclose(fd)", "close file"),
        ("fgets", "fgets(fd)", "read line from file"),
        ("fgetc", "fgetc(fd)", "read character from file"),
        ("fputs", "fputs(fd,str)", "write string to file"),
        ("fputc", "fputc(fd,ch)", "write character to file"),
        ("seek", "seek(fd,offset)", "seek to position in file"),
        ("tell", "tell(fd)", "get current position in file"),
        ("eof", "eof(fd)", "check if at end-of-file"),
        ("remove", "remove(filename)", "delete file"),
        ("rename", "rename(old,new)", "rename file"),
        ("fflush", "fflush(fd)", "flush file buffer"),
        ("rewind", "rewind(fd)", "rewind file to beginning"),
        ("fileno", "fileno(fd)", "the number of an open file"),
        ("fread", "fread(fd,size)", "read bytes from file"),
        ("fwrite", "fwrite(fd,data)", "write bytes to file"),
        (
            "fseek",
            "fseek(fd,offset,whence)",
            "seek with whence (0=SET, 1=CUR, 2=END)",
        ),
        ("fprintf", "fprintf(fd,...)", "formatted write to file"),
        (
            "fscan",
            "fscan(fd, x, ...)",
            "read a line of a file and store the values it holds",
        ),
        (
            "fscanf",
            "fscanf(fd, fmt, x, ...)",
            "read a file by a format and store what it finds",
        ),
        ("fsize", "fsize(fd or name)", "size of a file in octets"),
        (
            "exists",
            "exists(filename)",
            "check if file exists (returns 1 or 0)",
        ),
        (
            "isdir",
            "isdir(path)",
            "check if path is directory (returns 1 or 0)",
        ),
        (
            "mkdir",
            "mkdir(path)",
            "create directory (returns 0 on success)",
        ),
        // Memory & stack management (Phase 6.2)
        (
            "blk",
            "blk([name,] [size [,chunk]])",
            "make a block of octets, or get one by its name",
        ),
        (
            "blkcpy",
            "blkcpy(dst, src [,num [,dsi [,ssi]]])",
            "copy octets into a block",
        ),
        (
            "blkfree",
            "blkfree(name)",
            "free the octets of a named block",
        ),
        (
            "blocks",
            "blocks([n])",
            "number of named blocks, or the one with this number",
        ),
        ("free", "free(x, ...)", "make variables null"),
        ("freeglobals", "freeglobals()", "free all global variables"),
        (
            "push",
            "push(list, x, ...)",
            "insert values at the front of a list",
        ),
        (
            "pop",
            "pop(list)",
            "remove the first element of a list and give it",
        ),
        ("depth", "depth()", "how many values push(x) has put aside"),
        ("blksize", "blksize(b)", "number of octets in a block"),
        ("peek", "peek(b,offset)", "one octet of a block"),
        ("poke", "poke(b,offset,val)", "change one octet of a block"),
        (
            "memread",
            "memread(b,offset,size)",
            "octets of a block as a string",
        ),
        // Command & script functions (Phase 6.4)
        (
            "argv",
            "argv([n])",
            "argument n of the command line, or how many there are",
        ),
        (
            "cmdbuf",
            "cmdbuf()",
            "the commands given on the command line",
        ),
        ("command", "command(text)", "run a command of the system"),
        ("eval", "eval(str)", "evaluate string expression"),
        // Obscure trigonometric variants (Phase 6.5)
        (
            "haversin",
            "haversin(x [,eps])",
            "haversine: (1 - cos(x)) / 2",
        ),
        ("versin", "versin(x [,eps])", "versine: 1 - cos(x)"),
        ("coversin", "coversin(x [,eps])", "coversine: 1 - sin(x)"),
        ("exsecant", "exsecant(x)", "exsecant: sec(x) - 1"),
        ("chord", "chord(x [,eps])", "chord: 2 * sin(x/2)"),
        (
            "semiversin",
            "semiversin(x)",
            "semiversine: alias for haversin",
        ),
        (
            "hacoversin",
            "hacoversin(x [,eps])",
            "hacoversine: (1 - sin(x)) / 2",
        ),
        ("vers", "vers(x)", "versed sine: alias for versin"),
        ("exsec", "exsec(x [,eps])", "exsecant: alias for exsecant"),
        ("vercosin", "vercosin(x)", "vercosine: 1 + cos(x)"),
        (
            "vercos",
            "vercos(x [,eps])",
            "vercosine: alias for vercosin",
        ),
        ("covercosin", "covercosin(x)", "covercosine: 1 + sin(x)"),
        (
            "covercos",
            "covercos(x [,eps])",
            "covercosine: alias for covercosin",
        ),
        (
            "cohaversin",
            "cohaversin(x)",
            "cohaversine: (1 - sin(x)) / 2",
        ),
        (
            "hacovercosin",
            "hacovercosin(x)",
            "hacovercosine: (1 + sin(x)) / 2",
        ),
        ("excosec", "excosec(x)", "excosecant: csc(x) - 1"),
        ("excsc", "excsc(x [,eps])", "excosecant: alias for excosec"),
        ("hav", "hav(x)", "haversine: alias for haversin"),
        ("crd", "crd(x [,eps])", "chord: alias for chord"),
        ("cvs", "cvs(x)", "coversine: alias for coversin"),
        (
            "havercos",
            "havercos(x [,eps])",
            "havercosine: (1 + cos(x)) / 2",
        ),
        // Cryptographic & hashing (Phase 6.6)
        (
            "sha1",
            "sha1([h,] x...)",
            "SHA-1 state; sha1(h) gives the number",
        ),
        ("md5", "md5(str)", "MD5 hash (returns hex string)"),
        ("crc32", "crc32(str)", "CRC32 checksum (returns integer)"),
        // Residue class & modular operations (Phase 6.7)
        ("rc", "rc(n,m)", "residue class: reduce n modulo m"),
        ("rcadd", "rcadd(a,b,m)", "residue addition: (a+b) mod m"),
        ("rcsub", "rcsub(a,b,m)", "residue subtraction: (a-b) mod m"),
        (
            "rcmul",
            "rcmul(a,b,m)",
            "residue multiplication: (a*b) mod m",
        ),
        ("rcdiv", "rcdiv(a,b,m)", "residue division: (a/b) mod m"),
        ("rcinv", "rcinv(a,m)", "modular inverse of a mod m"),
        (
            "rceq",
            "rceq(a,b,m)",
            "residue equality: check if a≡b (mod m)",
        ),
        ("rcneg", "rcneg(a,m)", "residue negation: (-a) mod m"),
        // String operations (Phase 7)
        (
            "substr",
            "substr(s,start[,len])",
            "extract substring from position",
        ),
        ("str", "str(x)", "convert value to string"),
        (
            "replace",
            "replace(s,old,new)",
            "replace all occurrences in string",
        ),
        (
            "split",
            "split(s,sep)",
            "split string by separator into list",
        ),
        ("ltrim", "ltrim(s)", "trim whitespace from left"),
        ("rtrim", "rtrim(s)", "trim whitespace from right"),
        ("trim", "trim(s)", "trim whitespace from both sides"),
        ("repeat", "repeat(s,n)", "repeat string n times"),
        (
            "startswith",
            "startswith(s,prefix)",
            "check if string starts with prefix",
        ),
        (
            "endswith",
            "endswith(s,suffix)",
            "check if string ends with suffix",
        ),
        ("lpad", "lpad(s,width[,fill])", "left pad string to width"),
        ("rpad", "rpad(s,width[,fill])", "right pad string to width"),
        ("ord", "ord(c)", "get ASCII code of character"),
        ("chr", "chr(code)", "get character from ASCII code"),
        ("swapcase", "swapcase(s)", "swap case of all characters"),
        ("title", "title(s)", "convert string to title case"),
        // List operations (Phase 8)
        ("sort", "sort(list)", "sort list in ascending order"),
        ("rsort", "rsort(list)", "sort list in descending order"),
        ("reverse", "reverse(list)", "reverse list order"),
        ("unique", "unique(list)", "remove duplicates from list"),
        ("min", "min(list)", "find minimum value in list"),
        ("max", "max(list)", "find maximum value in list"),
        ("sum", "sum(list)", "sum all numeric elements"),
        ("product", "product(list)", "multiply all numeric elements"),
        (
            "find",
            "find(list,value)",
            "find index of value (-1 if not found)",
        ),
        (
            "contains",
            "contains(list,value)",
            "check if list contains value",
        ),
        ("count", "count(list,value)", "count occurrences of value"),
        ("flatten", "flatten(list)", "flatten nested lists"),
        ("zip", "zip(list1,list2)", "combine two lists into pairs"),
        (
            "range",
            "range(start,end[,step])",
            "list of the numbers from start to end, both included",
        ),
        // Variable/scope management (Phase 9)
        ("vars", "vars()", "list all global variables"),
        ("defined", "defined(name)", "check if variable exists"),
        (
            "undefine",
            "undefine(name)",
            "delete a variable; in rcalc undefine is a command, so use del",
        ),
        ("del", "del(name)", "delete a variable"),
        ("type", "type(x)", "get type name of value"),
        ("sizeof", "sizeof(x)", "get approximate size in bytes"),
        ("memsize", "memsize(x)", "memory used to hold x"),
        ("name", "name(x)", "name of a named block or open file"),
        ("calclevel", "calclevel()", "depth of running calculations"),
        (
            "inputlevel",
            "inputlevel()",
            "depth of files and eval strings being read",
        ),
        ("calcpath", "calcpath()", "search path of read"),
        ("saveval", "saveval(x)", "set whether values become ."),
        (
            "env",
            "env()",
            "list environment variables as [name,value] pairs",
        ),
        (
            "dump",
            "dump()",
            "dump all state (variables, config, stats)",
        ),
        // Phase 10: I/O & Formatting
        ("println", "println(x,...)", "print with newline"),
        ("puts", "puts(s)", "put string with newline"),
        ("getline", "getline()", "read line from stdin"),
        ("input", "input(prompt)", "read input with prompt"),
        ("printf", "printf(fmt,...)", "formatted print"),
        (
            "sprintf",
            "sprintf(fmt, x, ...)",
            "the text that printf would print",
        ),
        (
            "format",
            "format(fmt, x, ...)",
            "text with each {} replaced by a value",
        ),
        ("debug", "debug(x)", "debug output to stderr"),
        ("hex", "hex(x)", "format as hexadecimal"),
        ("oct", "oct(x)", "format as octal"),
        ("bin", "bin(x)", "format as binary"),
        // Phase 11: Math Extensions
        ("mean", "mean(list)", "arithmetic mean (average)"),
        ("median", "median(list)", "median value"),
        (
            "variance",
            "variance(list)",
            "mean of the squared distances from the mean",
        ),
        (
            "stdev",
            "stdev(list)",
            "standard deviation: square root of variance(list)",
        ),
        ("clz", "clz(x)", "count leading zeros of a 64-bit number"),
        ("ctz", "ctz(x)", "count trailing zeros"),
        ("nextpow2", "nextpow2(x)", "next power of 2"),
        ("prevpow2", "prevpow2(x)", "previous power of 2"),
        ("ispow2", "ispow2(x)", "check if power of 2"),
        (
            "hammingdist",
            "hammingdist(x,y)",
            "Hamming distance between two numbers",
        ),
        ("gray", "gray(x)", "convert to Gray code"),
        ("igray", "igray(x)", "convert from Gray code"),
        ("popcount", "popcount(x)", "population count (set bits)"),
        ("rms", "rms(list)", "root mean square"),
        ("gmean", "gmean(list)", "geometric mean"),
        ("hmean", "hmean(x,...)", "harmonic mean"),
        // Phase 12: System & Utility
        ("version", "version()", "get version string"),
        ("platform", "platform()", "get OS platform name"),
        ("hostname", "hostname()", "get system hostname"),
        ("pid", "pid()", "get process ID"),
        ("username", "username()", "get current username"),
        ("homedir", "homedir()", "get home directory path"),
        ("tmpdir", "tmpdir()", "get temp directory path"),
        ("pwd", "pwd()", "get current working directory"),
        ("cd", "cd(path)", "change directory"),
        ("getuid", "getuid()", "get user ID"),
        ("arch", "arch()", "get CPU architecture"),
        ("uname", "uname()", "get system info (os-arch)"),
        // Phase 13: Advanced Operations
        ("matmul", "matmul(m1,m2)", "matrix multiplication"),
        (
            "polyval",
            "polyval(coeffs, x)",
            "value of a polynomial, its constant term first",
        ),
        ("dot", "dot(v1,v2)", "dot product of vectors"),
        ("norm", "norm(v)", "vector norm (magnitude)"),
        (
            "polyderiv",
            "polyderiv(coeffs)",
            "derivative of a polynomial, its constant term first",
        ),
        ("union", "union(set1,set2)", "set union"),
        (
            "intersection",
            "intersection(set1,set2)",
            "set intersection",
        ),
        ("difference", "difference(set1,set2)", "set difference"),
        ("subset", "subset(set1,set2)", "check if subset"),
        ("interp", "interp(xs,ys,x)", "linear interpolation"),
        ("cumsum", "cumsum(list)", "cumulative sum"),
        ("diff", "diff(list)", "consecutive differences"),
        ("mode", "mode(list)", "most common value"),
        // Final functions to 100%
        ("trunc", "trunc(x)", "truncate to integer"),
        ("exp2", "exp2(x)", "exponential base 2 (2^x)"),
        ("exp10", "exp10(x)", "exponential base 10 (10^x)"),
        ("pow10", "pow10(x)", "alias for exp10"),
        ("expm1", "expm1(x)", "exp(x) - 1, accurate for small x"),
        ("log1p", "log1p(x)", "log(1 + x), accurate for small x"),
    ]
}
