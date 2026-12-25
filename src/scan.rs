//! calc's `fscanf` formats.

use crate::parser::{BinOp, Expr};

/// One assigned conversion.
#[derive(Debug, PartialEq)]
pub enum Scanned {
    Text(Vec<u8>),
    /// The sum that makes up a number, to be worked out by the caller.
    Number(Expr),
    /// `%n`: the position reached in the input.
    Position(usize),
}

/// Read operands joined by the operators in `signs`, from the left.
fn joined(
    input: &[u8],
    at: &mut usize,
    signs: &[(u8, BinOp)],
    operand: &dyn Fn(&[u8], &mut usize) -> Expr,
) -> Expr {
    let mut value = operand(input, at);
    while let Some((_, op)) = signs.iter().find(|(c, _)| input.get(*at) == Some(c)) {
        *at += 1;
        value = Expr::Binary(*op, Box::new(value), Box::new(operand(input, at)));
    }
    value
}

/// What `%f` reads: a sum of products of numbers.
fn sum(input: &[u8], at: &mut usize) -> Expr {
    joined(
        input,
        at,
        &[(b'+', BinOp::Add), (b'-', BinOp::Sub)],
        &product,
    )
}

fn product(input: &[u8], at: &mut usize) -> Expr {
    joined(
        input,
        at,
        &[(b'*', BinOp::Mul), (b'/', BinOp::Div)],
        &factor,
    )
}

/// The largest power of ten in a number read; past it calc gives `E_BIGEXP`.
const MAX_EXPONENT: u64 = 1_000_000;

/// A number with its sign, exponent and `i`, each of them optional: as in
/// calc, one without digits is 0.
fn factor(input: &[u8], at: &mut usize) -> Expr {
    let sign = |at: &mut usize| {
        let found = input.get(*at).filter(|c| b"+-".contains(c));
        *at += usize::from(found.is_some());
        found == Some(&b'-')
    };
    let negative = sign(at);
    let (mut digits, mut point) = (String::new(), false);
    while let Some(&c) = input.get(*at).filter(|c| c.is_ascii_digit() || **c == b'.') {
        *at += 1;
        // Only the first point counts, and a zero in front would make an integer octal.
        if c == b'0' && digits.is_empty() {
            continue;
        }
        if c != b'.' || !std::mem::replace(&mut point, true) {
            digits.push(char::from(c));
        }
    }
    let mut exponent = 0u64;
    if input.get(*at).is_some_and(|c| b"eE".contains(c)) {
        *at += 1;
        let down = sign(at);
        while let Some(c) = input.get(*at).filter(|c| c.is_ascii_digit()) {
            *at += 1;
            exponent = exponent
                .saturating_mul(10)
                .saturating_add((c - b'0').into());
        }
        digits.push_str(&format!("e{}{exponent}", if down { "-" } else { "" }));
    }
    let imaginary = input.get(*at).is_some_and(|c| b"iI".contains(c));
    *at += usize::from(imaginary);
    let mantissa = digits.split('e').next().unwrap_or_default();
    if !mantissa.bytes().any(|c| (b'1'..=b'9').contains(&c)) {
        return Expr::Number("0".to_string());
    }
    if exponent > MAX_EXPONENT {
        let name = Expr::Str("E_BIGEXP".to_string());
        return Expr::Call("error".to_string(), vec![name]);
    }
    if imaginary {
        digits.push('i');
    }
    let value = Expr::Number(digits);
    match negative {
        true => {
            let zero = Expr::Number("0".to_string());
            Expr::Binary(BinOp::Sub, Box::new(zero), Box::new(value))
        }
        false => value,
    }
}

/// Read at most `wanted` values from `input` at `at`, returning them and the
/// position after what was used.
pub fn scan(input: &[u8], mut at: usize, format: &[u8], wanted: usize) -> (Vec<Scanned>, usize) {
    let mut found = Vec::new();
    let mut f = 0;
    let space = |c: &u8| c.is_ascii_whitespace();
    let skip_space = |at: &mut usize| {
        while input.get(*at).is_some_and(space) {
            *at += 1;
        }
    };
    let take = |at: &mut usize, width: usize, keep: &dyn Fn(u8) -> bool| {
        let start = *at;
        while *at - start < width && input.get(*at).is_some_and(|&c| keep(c)) {
            *at += 1;
        }
        input[start.min(*at)..*at].to_vec()
    };
    while let Some(&c) = format.get(f) {
        f += 1;
        if space(&c) {
            skip_space(&mut at);
            continue;
        }
        if c != b'%' || format.get(f) == Some(&b'%') {
            f += usize::from(c == b'%');
            if input.get(at) != Some(&c) {
                break;
            }
            at += 1;
            continue;
        }
        let skip = format.get(f) == Some(&b'*');
        f += usize::from(skip);
        let mut width = 0usize;
        while let Some(d) = format.get(f).filter(|d| d.is_ascii_digit()) {
            width = width
                .saturating_mul(10)
                .saturating_add(usize::from(d - b'0'));
            f += 1;
        }
        let limit = if width == 0 { usize::MAX } else { width };
        // As in calc, the scan ends at the end of the input or at a letter
        // that names no conversion, `d` among them.
        let Some(&kind) = format.get(f).filter(|c| b"csnferi[".contains(c)) else {
            break;
        };
        f += 1;
        if at >= input.len() {
            break;
        }
        if !skip && found.len() == wanted {
            break;
        }
        let value = match kind {
            b'n' => Scanned::Position(at),
            b'c' => Scanned::Text(take(&mut at, width.max(1), &|_| true)),
            b's' => {
                skip_space(&mut at);
                if at >= input.len() {
                    break;
                }
                Scanned::Text(take(&mut at, limit, &|c| !space(&c)))
            }
            b'[' => {
                let not = format.get(f) == Some(&b'^');
                f += usize::from(not);
                // A `]` right at the start belongs to the set.
                let first = f;
                f += usize::from(format.get(f) == Some(&b']'));
                while format.get(f).is_some_and(|&c| c != b']') {
                    f += 1;
                }
                let set = &format[first..f];
                f += 1;
                Scanned::Text(take(&mut at, limit, &|c| set.contains(&c) != not))
            }
            _ => {
                skip_space(&mut at);
                if at >= input.len() {
                    break;
                }
                Scanned::Number(sum(input, &mut at))
            }
        };
        // `%n` is stored even when skipping is asked for.
        if !skip || kind == b'n' {
            if found.len() == wanted {
                break;
            }
            found.push(value);
        }
    }
    (found, at)
}
