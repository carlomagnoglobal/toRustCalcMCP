//! What `hash()` and `sha1()` take of a saved configuration, in which order.
//!
//! Translated from `config_hash` in `quickhash.c` and `hash_value` in `hash.c`
//! of calc (<https://github.com/lcn2/calc>) in December 2026 and changed to use
//! this port's settings.
//!
//! Copyright (C) 1999-2007,2021-2023,2026  Landon Curt Noll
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

use crate::assoc::Assoc;
use crate::number::Num;
use crate::value::{Atom, Value};
use num_traits::{One, Signed, ToPrimitive};

/// calc's numbers for the words that settings take.
const WORDS: [(&str, i64); 21] = [
    ("fraction", 1),
    ("integer", 2),
    ("real", 3),
    ("scientific", 4),
    ("hexadecimal", 5),
    ("octal", 6),
    ("binary", 7),
    ("float-auto", 8),
    ("engineering", 9),
    ("off", 10),
    ("blkbase hexadecimal", 0),
    ("blkbase octal", 1),
    ("blkbase character", 2),
    ("blkbase binary", 3),
    ("blkbase raw", 4),
    ("lines", 1),
    ("strings", 2),
    ("od_style", 3),
    ("never_eof", 1),
    ("empty_eof", 2),
    ("frac", 1),
];

/// One setting as calc's hashes take it.
pub enum Item {
    Word(i64),
    Text(String),
    Number(Num),
}

fn setting(all: &Assoc, name: &str) -> Item {
    let key = match name {
        "bits" => "epsilon",
        _ => name,
    };
    match (all.get(&[Atom::Str(key.to_string())]), name) {
        (Some(Value::Number(n)), "epsilon") => Item::Number(n.clone()),
        // How many bits epsilon asks for.
        (Some(Value::Number(n)), "bits") => Item::Word((-crate::fixed::log2_floor(n)).max(0)),
        (Some(Value::Number(n)), _) => Item::Word(n.to_integer().to_i64().unwrap_or(0)),
        (Some(Value::Str(s)), "prompt" | "more" | "program" | "basename" | "version") => {
            Item::Text(s.to_string())
        }
        (Some(Value::Str(s)), _) => {
            let full = format!("{name} {s}", s = s.as_str());
            let word = WORDS.iter().find(|(w, _)| *w == full);
            let word = word.or_else(|| WORDS.iter().find(|(w, _)| *w == s.as_str()));
            Item::Word(word.map_or(0, |(_, number)| *number))
        }
        _ => Item::Word(0),
    }
}

/// Where the two prompts are in what `for_digest` gives.
pub const PROMPTS: [usize; 2] = [27, 28];

/// The settings in the order of `sha1`.
pub fn for_digest(all: &Assoc) -> Vec<Item> {
    let names = "mode mode2 display epsilon bits trace maxprint mul2 sq2 pow2 redc2 tilde \
        tilde_space tab quomod quo mod sqrt appr cfappr cfsim outround round triground leadzero \
        fullzero maxscan prompt more blkmaxprint blkverbose blkbase blkfmt resource_debug \
        calc_debug user_debug verbose_quit ctrl_d program basename windows cygwin compile_custom \
        allow_custom version baseb redecl_warn dupvar_warn fraction_space";
    names.split_whitespace().map(|n| setting(all, n)).collect()
}

/// The settings that `hash` mixes into one word, and what it takes after it.
pub fn for_hash(all: &Assoc) -> (u32, Vec<Item>) {
    let names = "mode mode mode2 display bits trace maxprint mul2 sq2 pow2 redc2 tilde \
        tilde_space tab quomod quo mod sqrt appr cfappr cfsim outround round triground leadzero \
        fullzero maxscan blkmaxprint blkverbose blkbase blkfmt calc_debug resource_debug \
        user_debug verbose_quit ctrl_d windows cygwin compile_custom allow_custom";
    let mixed = names.split_whitespace().fold(0u32, |mixed, name| {
        let word = match setting(all, name) {
            Item::Word(word) => word as u32,
            _ => 0,
        };
        mixed.rotate_right(5) ^ word
    });
    let rest = [
        "prompt", "more", "program", "basename", "version", "epsilon",
    ];
    (mixed, rest.map(|n| setting(all, n)).into())
}

/// Why `config(name, value)`, or a setting's own function, is refused.
pub fn refused(name: &str, value: &Value) -> Option<String> {
    let text = matches!(value, Value::Str(_));
    let word = match value {
        Value::Str(s) => s.to_string(),
        _ => String::new(),
    };
    let real = matches!(value, Value::Number(_));
    Some(match name {
        "all" if text => "CONFIG alias not oldstd or newstd".to_string(),
        "all" => "non-CONFIG for all".to_string(),
        "trace" if !real => "Non-numeric for trace".to_string(),
        "trace" => "Bad trace value".to_string(),
        "mode" | "mode2" if !text => "Non-string for mode".to_string(),
        "mode" | "mode2" => format!("Unknown mode \"{word}\""),
        "epsilon" if !real => "Non-numeric for epsilon".to_string(),
        "epsilon" => "Invalid value for epsilon: must be: 0 < epsilon < 1".to_string(),
        "display" | "maxprint" | "mul2" | "sq2" | "pow2" | "redc2" => {
            format!("Bad value for {name}")
        }
        "tilde" | "tilde_space" | "fraction_space" | "complex_space" | "tab" | "leadzero"
        | "fullzero" | "blkverbose" | "verbose_quit" | "redecl_warn" | "dupvar_warn" => {
            format!("Illegal truth value for {name}")
        }
        "quomod" | "quo" | "mod" | "sqrt" | "appr" | "cfappr" | "cfsim" | "outround" | "round"
        | "triground" => format!("Illegal value for {name}"),
        "maxscan" | "maxerr" if !real => "Non-numeric for maxscancount".to_string(),
        "maxscan" | "maxerr" => "Maxscan value is out of range".to_string(),
        "more" => "Non-string for more prompt".to_string(),
        "prompt" => "Non-string for prompt".to_string(),
        "blkmaxprint" if !real => "Non-numeric for blkmaxprint".to_string(),
        "blkmaxprint" => "Blkmaxprint value is out of range".to_string(),
        "blkbase" | "blkfmt" | "ctrl_d" if !text => format!("Non-string for {name}"),
        "blkbase" | "blkfmt" | "ctrl_d" => format!("Unknown mode \"{word}\" for {name}"),
        "calc_debug" | "resource_debug" | "user_debug" if !real => {
            format!("Non numeric for {name}")
        }
        "calc_debug" | "resource_debug" | "user_debug" => {
            format!("Illegal {name} parameter value")
        }
        "compile_custom" => "The custom config parameter is read-only".to_string(),
        "hz" => "The clock tick rate config parameter is read-only".to_string(),
        "program" | "basename" | "windows" | "cygwin" | "allow_custom" | "version" | "baseb" => {
            format!("The {name} config parameter is read-only")
        }
        // The port's own.
        "ibase" | "obase" => return None,
        _ => format!("Unknown config name \"{name}\""),
    })
}

/// Whether calc keeps to a narrower range for this setting than the port.
pub fn beyond(name: &str, value: &Value) -> bool {
    const TRACE_MAX: i64 = 0xf;
    let Value::Number(n) = value else {
        return false;
    };
    match name {
        "epsilon" => !n.is_positive() || n.numer() >= n.denom(),
        "trace" => !n.is_integer() || n.is_negative() || n.numer() > &TRACE_MAX.into(),
        "maxprint" | "display" | "quomod" | "quo" | "mod" | "sqrt" | "appr" | "cfappr"
        | "cfsim" | "outround" | "round" | "triground" | "maxscan" | "maxerr" | "blkmaxprint"
        | "mul2" | "sq2" | "pow2" | "redc2" => {
            let small = !matches!(name, "mul2" | "sq2" | "pow2" | "redc2") || !n.is_one();
            !n.is_integer() || n.is_negative() || n.numer().bits() > 31 || !small
        }
        _ => false,
    }
}
