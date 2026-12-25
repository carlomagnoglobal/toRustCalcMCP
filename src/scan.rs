//! calc's `fscanf` formats.

/// One assigned conversion.
#[derive(Debug, PartialEq)]
pub enum Scanned {
    Text(Vec<u8>),
    /// The text of a number, to be worked out by the caller.
    Number(String),
    /// `%n`: the position reached in the input.
    Position(usize),
}

/// What may appear in a number: calc reads sums, ratios and imaginary parts.
fn in_number(c: u8) -> bool {
    c.is_ascii_digit() || b".+-*/ei".contains(&c)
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
                let word = take(&mut at, usize::MAX, &in_number);
                if word.is_empty() {
                    break;
                }
                Scanned::Number(String::from_utf8_lossy(&word).into_owned())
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
