//! Session configuration: precision, display mode, number of digits.

use crate::number::{self, Num};
use num_traits::{Signed, Zero};

/// How numbers are written, calc's `config("mode")`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Real,
    Frac,
    Int,
    Hex,
    Oct,
    Bin,
    Sci,
    Eng,
}

/// Each mode with its short name and calc's name.
const MODES: [(Mode, &str, &str); 8] = [
    (Mode::Real, "real", "real"),
    (Mode::Frac, "frac", "fraction"),
    (Mode::Int, "int", "integer"),
    (Mode::Hex, "hex", "hexadecimal"),
    (Mode::Oct, "oct", "octal"),
    (Mode::Bin, "bin", "binary"),
    (Mode::Sci, "sci", "scientific"),
    (Mode::Eng, "eng", "engineering"),
];

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "float" | "default" => Some(Mode::Real),
            "exp" => Some(Mode::Sci),
            _ => MODES
                .iter()
                .find(|(_, short, long)| *short == s || *long == s)
                .map(|m| m.0),
        }
    }

    pub fn as_str(&self) -> &'static str {
        MODES.iter().find(|m| m.0 == *self).map_or("real", |m| m.1)
    }

    pub fn calc_name(&self) -> &'static str {
        MODES.iter().find(|m| m.0 == *self).map_or("real", |m| m.2)
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub epsilon: Num,
    pub display: usize,
    pub mode: Mode,
    /// calc's secondary display mode, shown in a comment.
    pub mode2: Option<Mode>,
    pub ibase: u32, // input base (2-36, default 10)
    pub obase: u32, // output base (2-36, default 10)
}

impl Default for Config {
    fn default() -> Self {
        Config {
            // Exact 1/10^20 (not Num::from_float, which yields a messy binary
            // rational p/2^k and makes round_to_epsilon snap clean values like
            // cos(0)=1 to nearby non-clean multiples, printing "~-0" etc.).
            epsilon: number::parse_number("1e-20").expect("valid default epsilon"),
            display: 20,
            mode: Mode::Real,
            mode2: None,
            ibase: 10,
            obase: 10,
        }
    }
}

impl Config {
    pub fn set_epsilon_from_str(&mut self, s: &str) -> Result<(), String> {
        let n = number::parse_number(s).ok_or("invalid epsilon")?;
        if n.is_negative() || n.is_zero() {
            return Err("epsilon must be positive".to_string());
        }
        self.epsilon = n;
        Ok(())
    }
}
