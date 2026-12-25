//! calc's error values: their names, and which one a failure stands for.
//!
//! The names and codes are those `calc`'s `errsym` reports.

use crate::value::Value;

const NAMES: &str = include_str!("errnames.txt");

fn table() -> impl Iterator<Item = (i64, &'static str)> {
    NAMES.lines().filter_map(|line| {
        let (code, name) = line.split_once(' ')?;
        Some((code.parse().ok()?, name))
    })
}

/// `E_DIVBYZERO` for 10001; `E_<code>` for a code without a name.
pub fn name(code: i64) -> String {
    if code == 10000 {
        return "E__BASE".to_string();
    }
    table()
        .find(|&(c, _)| c == code)
        .map_or_else(|| format!("E_{code}"), |(_, name)| name.to_string())
}

/// The limits calc names, which are not errors themselves.
fn limit(name: &str) -> Option<i64> {
    Some(match name {
        "E__NONE" => 0,
        "E__BASE" => 10000,
        "E__HIGHEST" => table().map(|(c, _)| c).max()?,
        "E__USERDEF" => 20000,
        "E__USERMAX" => 32767,
        _ => return None,
    })
}

/// The code of an `E_...` name.
pub fn code(name: &str) -> Option<i64> {
    if name.starts_with("E__") {
        return limit(name);
    }
    let number = || {
        let digits = name.strip_prefix("E_")?;
        let plain = digits.bytes().all(|b| b.is_ascii_digit());
        digits.parse().ok().filter(|n| plain && in_range(*n))
    };
    table()
        .find(|&(_, n)| n == name)
        .map(|(c, _)| c)
        .or_else(number)
}

/// Whether `code` can be the number of an error.
pub fn in_range(code: i64) -> bool {
    (0..=32767).contains(&code)
}

/// calc's own texts for its errors: LGPL-2.1, see `calc/errmsgs.txt`.
const MESSAGES: &str = include_str!("calc/errmsgs.txt");

/// What an error means: calc's text for its errors, the system's for its own.
pub fn meaning(code: i64) -> String {
    let ours = || {
        let lines = MESSAGES.lines().filter(|line| !line.starts_with('#'));
        let mut split = lines.filter_map(|line| line.split_once(' '));
        split.find(|(number, _)| number.parse() == Ok(code))
    };
    match code {
        0 => "No error".to_string(),
        1..=9999 => {
            let text = std::io::Error::from_raw_os_error(code as i32).to_string();
            let end = text.rfind(" (os error").unwrap_or(text.len());
            text[..end].to_string()
        }
        20000..=32767 => format!("Unknown user error {code}"),
        _ => ours().map_or_else(
            || format!("Unknown error {code}"),
            |(_, text)| text.to_string(),
        ),
    }
}

/// How an error value prints.
pub fn text(code: i64) -> String {
    match code {
        1..=9999 => format!("System error {}", name(code)),
        _ => format!("Error {}", name(code)),
    }
}

/// The error code for `message`, a failure of the operator or builtin `site`
/// on `args`. `None` if calc has no error value for it.
pub fn classify(site: &str, args: &[Value], message: &str) -> Option<i64> {
    let first = message.split_whitespace().next().unwrap_or_default();
    if first.starts_with("E_") {
        return code(first);
    }
    if message == "power: result too large" {
        return code("E_POWER_4");
    }
    let numeric = |v: &Value| {
        matches!(
            v,
            Value::Number(_) | Value::Complex(..) | Value::List(_) | Value::Error(_)
        )
    };
    let site = match site {
        "INVERSE" if !message.contains("division by zero") => return code("E_INV"),
        "HMEAN" if message.contains("division by zero") && args.iter().all(numeric) => "HMEAN",
        "HMEAN" if matches!(args, [Value::Matrix(_)]) => return code("E_DIV"),
        "HMEAN" if !args.iter().any(|v| matches!(v, Value::Matrix(_))) => return code("E_INV"),
        "SSQ"
            if args
                .iter()
                .any(|v| matches!(v, Value::Block(_) | Value::Str(_) | Value::Hash(_))) =>
        {
            return code("E_SQUARE");
        }
        "AVG" | "HMEAN" | "SSQ" | "SUM" => return code("E_ADD"),
        // A complex value is fine as `abs`'s first argument.
        "ABS" if args.len() == 2 => return code("E_ABS_2"),
        other => other,
    };
    if message.contains("division by zero") {
        let both = site == "DIV" && args.first().is_some_and(|v| !crate::matrix::is_true(v));
        return code(if both { "E_ZERODIVZERO" } else { "E_DIVBYZERO" });
    }
    // A file that cannot be opened gives the system's error number.
    if let Some((_, rest)) = message.split_once("(os error ") {
        return rest.trim_end_matches(')').parse().ok();
    }
    let number = |v: &Value| matches!(v, Value::Number(_));
    let integer = |v: &Value| matches!(v, Value::Number(n) if n.is_integer());
    let text = |v: &Value| matches!(v, Value::Str(_));
    // Which argument is at fault, counting from one.
    let position = match site {
        // The first is a file, whatever else is wrong; or two texts, the
        // second a way to open it.
        "FPUTS" | "FPUTC" | "FREOPEN" | "FSEEK" | "UNGETC" | "FPUTSTR" | "FPRINTF"
            if !matches!(args.first(), Some(Value::File(_))) =>
        {
            Some(1)
        }
        "FPUTS" | "FREOPEN" => Some(2),
        "FOPEN" => Some(if args.iter().all(text) { 2 } else { 1 }),
        "SEARCH" | "RSEARCH" => {
            let text = |v: &Value| matches!(v, Value::Str(_));
            let wrong = |(at, v): &(usize, &Value)| match at {
                1 => !text(v),
                _ => !integer(v),
            };
            args.iter().enumerate().skip(1).find(wrong).map(|w| w.0 + 1)
        }
        "SHIFT" => Some(if args.first().is_some_and(integer) {
            2
        } else {
            1
        }),
        "QUO" | "MOD" if matches!(args.first(), Some(Value::Complex(..))) => Some(2),
        "ADD" | "SUB" | "MUL" | "DIV" | "NEG" | "SQUARE" | "INCV" | "DECV" => None,
        _ => args
            .iter()
            .position(|v| !number(v))
            .map(|at| at + 1)
            .or(Some(args.len())),
    };
    position
        .and_then(|at| code(&format!("E_{site}_{at}")))
        .or_else(|| code(&format!("E_{site}")))
}
