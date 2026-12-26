//! Lexer: tokenize source strings.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    // Literals
    Number(String),
    String(String),
    Ident(String),
    // Keywords
    Define,
    If,
    For,
    While,
    Print,
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    SlashSlash, // //
    Percent,
    Caret, // ^ (power)
    // Comparisons
    EqEq,
    BangEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    // Delimiters
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Semicolon,
    Equal,
    Colon,
    Tilde,
    Backtick,
    Backslash,
    Dollar,
    Hash,
    Question,
    Dot,   // member access, as in `p.x`
    Arrow, // member of what a pointer points to, as in `p->x`
    // Logic, factorial and in-place updates
    Bang,
    AndAnd,
    OrOr,
    PlusPlus,
    MinusMinus,
    Amp,
    Pipe,
    Shl,
    Shr,
    OpEqual(&'static str), // += -= *= /= //= %= ^= &= |= <<= >>=
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Tok::Number(s) => write!(f, "Num({})", s),
            Tok::String(s) => write!(f, "Str({})", s),
            Tok::Ident(s) => write!(f, "Id({})", s),
            Tok::Define => write!(f, "define"),
            Tok::If => write!(f, "if"),
            Tok::For => write!(f, "for"),
            Tok::While => write!(f, "while"),
            Tok::Print => write!(f, "print"),
            Tok::Plus => write!(f, "+"),
            Tok::Minus => write!(f, "-"),
            Tok::Star => write!(f, "*"),
            Tok::Slash => write!(f, "/"),
            Tok::SlashSlash => write!(f, "//"),
            Tok::Percent => write!(f, "%"),
            Tok::Caret => write!(f, "^"),
            Tok::EqEq => write!(f, "=="),
            Tok::BangEq => write!(f, "!="),
            Tok::Lt => write!(f, "<"),
            Tok::LtEq => write!(f, "<="),
            Tok::Gt => write!(f, ">"),
            Tok::GtEq => write!(f, ">="),
            Tok::LParen => write!(f, "("),
            Tok::RParen => write!(f, ")"),
            Tok::LBrace => write!(f, "{{"),
            Tok::RBrace => write!(f, "}}"),
            Tok::LBracket => write!(f, "["),
            Tok::RBracket => write!(f, "]"),
            Tok::Comma => write!(f, ","),
            Tok::Semicolon => write!(f, ";"),
            Tok::Equal => write!(f, "="),
            Tok::Colon => write!(f, ":"),
            Tok::Question => write!(f, "?"),
            Tok::Tilde => write!(f, "~"),
            Tok::Backtick => write!(f, "`"),
            Tok::Backslash => write!(f, "\\"),
            Tok::Dollar => write!(f, "$"),
            Tok::Hash => write!(f, "#"),
            Tok::Dot => write!(f, "."),
            Tok::Arrow => write!(f, "->"),
            Tok::Bang => write!(f, "!"),
            Tok::AndAnd => write!(f, "&&"),
            Tok::OrOr => write!(f, "||"),
            Tok::PlusPlus => write!(f, "++"),
            Tok::MinusMinus => write!(f, "--"),
            Tok::Amp => write!(f, "&"),
            Tok::Pipe => write!(f, "|"),
            Tok::Shl => write!(f, "<<"),
            Tok::Shr => write!(f, ">>"),
            Tok::OpEqual(c) => write!(f, "{}=", c),
        }
    }
}

pub fn lex(src: &str) -> Result<Vec<Tok>, String> {
    Ok(lex_lines(src)?.0)
}

/// The tokens of `src`, and the indices of those that follow a newline.
pub fn lex_lines(src: &str) -> Result<(Vec<Tok>, Vec<usize>), String> {
    let mut toks = Vec::new();
    let mut lines = Vec::new();
    let mut chars = src.chars().peekable();
    // Whether the last token touches the next character, for `p.x`.
    let mut spaced = false;

    while let Some(&ch) = chars.peek() {
        let attached = !spaced;
        spaced = matches!(ch, ' ' | '\t' | '\n' | '\r' | '#');
        match ch {
            // Whitespace
            ' ' | '\t' | '\n' | '\r' => {
                if ch == '\n' {
                    lines.push(toks.len());
                }
                chars.next();
            }
            // As in calc, `##` and `#!` start a comment. Any other `#` is an
            // operator, unless it ends its line.
            '#' => {
                chars.next();
                match chars.peek() {
                    Some('#' | '!') => while chars.next_if(|&c| c != '\n').is_some() {},
                    Some('=') => {
                        chars.next();
                        toks.push(Tok::OpEqual("#"));
                    }
                    Some('\n') | None => {}
                    Some(_) => toks.push(Tok::Hash),
                }
            }
            '/' if chars.clone().nth(1) == Some('*') => {
                chars.next();
                chars.next();
                let mut star = false;
                loop {
                    match chars.next() {
                        Some('/') if star => break,
                        Some(c) => star = c == '*',
                        None => return Err("unterminated comment".to_string()),
                    }
                }
                spaced = true;
            }
            // A backslash at the end of a line joins it to the next.
            '\\' if chars.clone().nth(1) == Some('\n') => {
                chars.next();
                chars.next();
                spaced = true;
            }
            // Operators and delimiters
            '+' | '-' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::OpEqual(if ch == '+' { "+" } else { "-" }));
                } else if ch == '-' && chars.peek() == Some(&'>') {
                    chars.next();
                    toks.push(Tok::Arrow);
                } else if chars.peek() == Some(&ch)
                    && is_step(
                        if begins_line(&toks, &lines) {
                            &[]
                        } else {
                            &toks
                        },
                        chars.clone(),
                    )
                {
                    chars.next();
                    toks.push(if ch == '+' {
                        Tok::PlusPlus
                    } else {
                        Tok::MinusMinus
                    });
                } else {
                    toks.push(if ch == '+' { Tok::Plus } else { Tok::Minus });
                }
            }
            '*' => {
                chars.next();
                if chars.peek() == Some(&'*') {
                    chars.next();
                    // ** -> ^
                    if chars.next_if_eq(&'=').is_some() {
                        toks.push(Tok::OpEqual("^"));
                    } else {
                        toks.push(Tok::Caret);
                    }
                } else if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::OpEqual("*"));
                } else {
                    toks.push(Tok::Star);
                }
            }
            '/' => {
                chars.next();
                if chars.peek() == Some(&'/') {
                    chars.next();
                    if chars.next_if_eq(&'=').is_some() {
                        toks.push(Tok::OpEqual("//"));
                    } else {
                        toks.push(Tok::SlashSlash);
                    }
                } else if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::OpEqual("/"));
                } else {
                    toks.push(Tok::Slash);
                }
            }
            '%' => {
                chars.next();
                if chars.next_if_eq(&'=').is_some() {
                    toks.push(Tok::OpEqual("%"));
                } else {
                    toks.push(Tok::Percent);
                }
            }
            '^' => {
                chars.next();
                if chars.next_if_eq(&'=').is_some() {
                    toks.push(Tok::OpEqual("^"));
                } else {
                    toks.push(Tok::Caret);
                }
            }
            '=' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::EqEq);
                } else {
                    toks.push(Tok::Equal);
                }
            }
            '!' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::BangEq);
                } else {
                    toks.push(Tok::Bang);
                }
            }
            '&' | '|' => {
                chars.next();
                let doubled = chars.next_if_eq(&ch).is_some();
                toks.push(match (ch, doubled) {
                    ('&', false) if chars.next_if_eq(&'=').is_some() => Tok::OpEqual("&"),
                    ('|', false) if chars.next_if_eq(&'=').is_some() => Tok::OpEqual("|"),
                    ('&', false) => Tok::Amp,
                    ('&', true) => Tok::AndAnd,
                    (_, false) => Tok::Pipe,
                    (_, true) => Tok::OrOr,
                });
            }
            '<' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::LtEq);
                } else if chars.next_if_eq(&'<').is_some() {
                    if chars.next_if_eq(&'=').is_some() {
                        toks.push(Tok::OpEqual("<<"));
                    } else {
                        toks.push(Tok::Shl);
                    }
                } else {
                    toks.push(Tok::Lt);
                }
            }
            '>' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    toks.push(Tok::GtEq);
                } else if chars.next_if_eq(&'>').is_some() {
                    if chars.next_if_eq(&'=').is_some() {
                        toks.push(Tok::OpEqual(">>"));
                    } else {
                        toks.push(Tok::Shr);
                    }
                } else {
                    toks.push(Tok::Gt);
                }
            }
            '(' => {
                chars.next();
                toks.push(Tok::LParen);
            }
            ')' => {
                chars.next();
                toks.push(Tok::RParen);
            }
            '{' => {
                chars.next();
                toks.push(Tok::LBrace);
            }
            '}' => {
                chars.next();
                toks.push(Tok::RBrace);
            }
            '[' => {
                chars.next();
                toks.push(Tok::LBracket);
            }
            ']' => {
                chars.next();
                toks.push(Tok::RBracket);
            }
            ',' => {
                chars.next();
                toks.push(Tok::Comma);
            }
            ';' => {
                chars.next();
                toks.push(Tok::Semicolon);
            }
            '~' => {
                chars.next();
                toks.push(match chars.next_if_eq(&'=') {
                    Some(_) => Tok::OpEqual("~"),
                    None => Tok::Tilde,
                });
            }
            '\\' if !matches!(chars.clone().nth(1), Some('\n' | '\r')) => {
                chars.next();
                toks.push(match chars.next_if_eq(&'=') {
                    Some(_) => Tok::OpEqual("\\"),
                    None => Tok::Backslash,
                });
            }
            '$' => {
                chars.next();
                toks.push(Tok::Dollar);
            }
            '`' => {
                chars.next();
                toks.push(Tok::Backtick);
            }
            '?' => {
                chars.next();
                toks.push(Tok::Question);
            }
            ':' => {
                chars.next();
                toks.push(Tok::Colon);
            }
            '"' | '\'' => {
                chars.next();
                let mut s = String::new();
                while let Some(c) = chars.next_if(|&c| c != ch) {
                    if c == '\\' {
                        lex_escape(&mut chars, &mut s);
                    } else {
                        s.push(c);
                    }
                }
                if chars.peek() == Some(&ch) {
                    chars.next();
                } else {
                    return Err("unterminated string".to_string());
                }
                // As in calc, adjacent strings are one string.
                let begins = begins_line(&toks, &lines);
                match toks.last_mut().filter(|_| !begins) {
                    Some(Tok::String(before)) => before.push_str(&s),
                    _ => toks.push(Tok::String(s)),
                }
            }
            _ if ch.is_ascii_digit()
                || (ch == '.' && chars.clone().nth(1).is_some_and(|c| c.is_ascii_digit())) =>
            {
                let mut number = lex_number(&mut chars)?;
                // A trailing `i` makes an imaginary literal, as in `3+4i`.
                let mut rest = chars.clone();
                if rest.next() == Some('i')
                    && !rest
                        .peek()
                        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
                {
                    chars.next();
                    if let Tok::Number(text) = &mut number {
                        text.push('i');
                    }
                }
                toks.push(number);
            }
            '.' => {
                chars.next();
                let after_value = match toks.last() {
                    Some(Tok::Ident(name)) => name != ".",
                    Some(Tok::RBracket | Tok::RParen) => true,
                    _ => false,
                };
                let before_name = chars
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '_');
                // `. .one` is a member of the last value.
                let of_dot = matches!(toks.last(), Some(Tok::Ident(name)) if name == ".");
                if (attached && after_value || of_dot) && before_name {
                    toks.push(Tok::Dot);
                } else {
                    toks.push(Tok::Ident(".".to_string()));
                }
            }
            _ if ch.is_ascii_alphabetic() || ch == '_' => {
                let tok = lex_ident(&mut chars);
                toks.push(tok);
            }
            _ => {
                return Err(format!("unexpected character: {}", ch));
            }
        }
    }

    Ok((toks, lines))
}

/// Whether a doubled `+`/`-` is an increment or decrement: it must be attached
/// to a variable. Otherwise it is two ordinary signs, so `2--3` stays `5`.
fn is_step(toks: &[Tok], mut rest: std::iter::Peekable<std::str::Chars>) -> bool {
    rest.next(); // the second sign
                 // What is on a later line does not follow the operator.
    let new_line = rest
        .clone()
        .take_while(|c| c.is_whitespace())
        .any(|c| c == '\n');
    let after = rest.find(|c| !c.is_whitespace());
    let names = |c: char| c.is_ascii_alphabetic() || c == '_' || c == '.';
    // Postfix steps may repeat, so look past the ones already read.
    let operand = toks
        .iter()
        .rev()
        .find(|t| !matches!(t, Tok::PlusPlus | Tok::MinusMinus));
    // `for (..) ++x`, `do ++x` and `else ++x` start a statement, and
    // `return ++x` an expression.
    let starts = match toks.last() {
        Some(Tok::RParen) => closes_header(toks),
        Some(Tok::Ident(word)) => matches!(word.as_str(), "do" | "else" | "return" | "case"),
        _ => false,
    };
    match toks.last().filter(|_| !starts) {
        // `x++`, `(x)++`, `x----`, `(x)----`.
        _ if !starts
            && matches!(operand, Some(Tok::Ident(_) | Tok::RBracket | Tok::RParen))
            && (new_line
                || !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '(')) =>
        {
            true
        }
        Some(Tok::Ident(_) | Tok::RBracket | Tok::Number(_) | Tok::RParen) => false,
        // A prefix step applies to a name, a parenthesis or another step.
        _ => {
            let second = rest.next();
            after.is_some_and(|c| {
                names(c) || matches!(c, '(' | '*') || (matches!(c, '+' | '-') && second == Some(c))
            })
        }
    }
}

/// Whether the `)` ending `toks` closes a group that starts with `*`.
/// Whether the `)` ending `toks` closes the condition of `if`, `for` or `while`.
fn closes_header(toks: &[Tok]) -> bool {
    let mut depth = 0usize;
    for (at, tok) in toks.iter().enumerate().rev() {
        match tok {
            Tok::RParen => depth += 1,
            Tok::LParen => {
                depth -= 1;
                if depth == 0 {
                    let head = at.checked_sub(1).map(|i| &toks[i]);
                    return matches!(head, Some(Tok::If | Tok::For | Tok::While));
                }
            }
            _ => {}
        }
    }
    false
}

/// Whether the next token starts a new line outside all brackets.
fn begins_line(toks: &[Tok], lines: &[usize]) -> bool {
    lines.last() == Some(&toks.len())
        && toks.iter().fold(0usize, |depth, tok| match tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth + 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth.saturating_sub(1),
            _ => depth,
        }) == 0
}

/// Append the character named by the escape that follows a backslash.
fn lex_escape(chars: &mut std::iter::Peekable<std::str::Chars>, out: &mut String) {
    let Some(c) = chars.next() else { return };
    let mut code = |radix: u32, first: Option<u32>, more: usize| {
        let mut value = first.unwrap_or(0);
        for _ in 0..more {
            let Some(digit) = chars.peek().and_then(|c| c.to_digit(radix)) else {
                break;
            };
            chars.next();
            value = value * radix + digit;
        }
        char::from_u32(value)
    };
    let decoded = match c {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        'f' => Some('\x0c'),
        'v' => Some('\x0b'),
        'b' => Some('\x08'),
        'a' => Some('\x07'),
        'e' => Some('\x1b'),
        '0'..='7' => code(8, c.to_digit(8), 2),
        'x' => code(16, None, 2),
        // A backslash at the end of a line joins the lines.
        '\n' => None,
        other => Some(other),
    };
    out.extend(decoded);
}

fn lex_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<Tok, String> {
    let mut num = String::new();

    // handle hex/binary prefixes
    if chars.peek() == Some(&'0') {
        num.push(chars.next().unwrap());
        if chars.peek() == Some(&'x') || chars.peek() == Some(&'X') {
            num.push(chars.next().unwrap());
            while chars.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                num.push(chars.next().unwrap());
            }
            return Ok(Tok::Number(num));
        } else if chars.peek() == Some(&'b') || chars.peek() == Some(&'B') {
            num.push(chars.next().unwrap());
            while chars.peek() == Some(&'0') || chars.peek() == Some(&'1') {
                num.push(chars.next().unwrap());
            }
            return Ok(Tok::Number(num));
        }
    }

    // decimal integer part
    while chars.peek().is_some_and(|c| c.is_ascii_digit()) {
        num.push(chars.next().unwrap());
    }

    // fractional part
    if chars.peek() == Some(&'.') {
        num.push(chars.next().unwrap());
        while chars.peek().is_some_and(|c| c.is_ascii_digit()) {
            num.push(chars.next().unwrap());
        }
    }

    // exponent
    if chars.peek() == Some(&'e') || chars.peek() == Some(&'E') {
        num.push(chars.next().unwrap());
        if chars.peek() == Some(&'+') || chars.peek() == Some(&'-') {
            num.push(chars.next().unwrap());
        }
        while chars.peek().is_some_and(|c| c.is_ascii_digit()) {
            num.push(chars.next().unwrap());
        }
    }

    Ok(Tok::Number(num))
}

fn lex_ident(chars: &mut std::iter::Peekable<std::str::Chars>) -> Tok {
    let mut ident = String::new();
    while chars
        .peek()
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
    {
        ident.push(chars.next().unwrap());
    }
    match ident.as_str() {
        "define" => Tok::Define,
        "if" => Tok::If,
        "for" => Tok::For,
        "while" => Tok::While,
        "print" => Tok::Print,
        _ => Tok::Ident(ident),
    }
}

/// Whether `src` stops in the middle of something that a next line can end: an
/// open bracket, string or comment, or a function without its body.
pub fn unfinished(src: &str) -> bool {
    let toks = match lex(src) {
        Ok(toks) => toks,
        Err(e) => return e.contains("unterminated"),
    };
    let mut depth = 0i64;
    for tok in &toks {
        match tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
            _ => {}
        }
    }
    let joined = src.trim_end_matches(['\n', '\r']).ends_with('\\');
    let header = matches!(
        &toks[..],
        [Tok::Define] | [Tok::Define, Tok::Ident(_)] | [Tok::Define, .., Tok::RParen]
    );
    depth > 0 || joined || header
}
