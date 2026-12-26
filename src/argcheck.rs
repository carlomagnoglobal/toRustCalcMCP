//! Which of calc's numbered errors a builtin's arguments earn.
//!
//! calc looks at arguments in a fixed order, not always from the left, and the
//! number in `E_NAME_n` tells which test failed first. These are its tests for
//! the builtins whose order matters. Calls that the port accepts and calc does
//! not, such as `matsum` of a list, are left out.

use crate::value::Value;
use num_bigint::BigInt;
use num_traits::{One, Signed, Zero};

fn is_number(v: &Value) -> bool {
    matches!(v, Value::Number(_))
}

fn is_integer(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_integer())
}

fn is_text(v: &Value) -> bool {
    matches!(v, Value::Str(_))
}

/// A whole number that fits calc's 31 bits, not negative.
fn is_count(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_integer() && !n.is_negative()
        && n.numer() < &BigInt::from(1_i64 << 31))
}

fn is_epsilon(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_positive() && n.numer() < n.denom())
}

fn is_positive(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_positive())
}

fn is_zero(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_zero())
}

fn is_vector(v: &Value) -> bool {
    matches!(v, Value::Matrix(m) if m.dims.len() == 1)
}

/// The functions of one real or complex number and an error bound.
fn takes_epsilon(name: &str) -> bool {
    matches!(
        name,
        "exp"
            | "ln"
            | "log"
            | "log2"
            | "d2r"
            | "r2d"
            | "g2r"
            | "r2g"
            | "sin"
            | "cos"
            | "tan"
            | "cot"
            | "sec"
            | "csc"
            | "sinh"
            | "cosh"
            | "tanh"
            | "coth"
            | "sech"
            | "csch"
            | "asin"
            | "acos"
            | "atan"
            | "acot"
            | "asec"
            | "acsc"
            | "asinh"
            | "acosh"
            | "atanh"
            | "acoth"
            | "asech"
            | "acsch"
            | "gd"
            | "agd"
            | "versin"
            | "aversin"
            | "coversin"
            | "acoversin"
            | "vercos"
            | "avercos"
            | "covercos"
            | "acovercos"
            | "haversin"
            | "ahaversin"
            | "hacoversin"
            | "ahacoversin"
            | "havercos"
            | "ahavercos"
            | "hacovercos"
            | "ahacovercos"
            | "exsec"
            | "aexsec"
            | "excsc"
            | "aexcsc"
            | "crd"
            | "acrd"
            | "cas"
            | "cis"
    )
}

fn elementary(name: &str, a: &[Value]) -> Option<String> {
    let upper = name.to_uppercase();
    if name != "agd" && a.get(1).is_some_and(|eps| !is_epsilon(eps)) {
        // calc names `sech` here.
        let upper = if name == "asech" { "SECH" } else { &upper };
        return Some(format!("E_{upper}_1"));
    }
    if !matches!(a[0], Value::Number(_) | Value::Complex(..)) {
        return Some(format!("E_{upper}_2"));
    }
    let unit_imaginary =
        matches!(&a[0], Value::Complex(re, im) if re.is_zero() && im.abs().is_one());
    let minus_one = matches!(&a[0], Value::Number(n) if (-n).is_one());
    let one = matches!(&a[0], Value::Number(n) if n.is_one());
    let pole = match name {
        "csc" | "cot" if is_zero(&a[0]) => format!("E_{upper}_5"),
        "csch" | "coth" if is_zero(&a[0]) => "E_DIVBYZERO".to_string(),
        "log" if is_zero(&a[0]) => format!("E_{upper}_5"),
        "log2" if is_zero(&a[0]) => format!("E_{upper}_4"),
        "atan" | "acot" if unit_imaginary => format!("E_{upper}_3"),
        "excsc" | "acsc" | "asec" | "acsch" | "asech" | "ln" if is_zero(&a[0]) => {
            format!("E_{upper}_3")
        }
        "acoth" | "atanh" if one || minus_one => format!("E_{upper}_3"),
        "aexcsc" | "aexsec" if minus_one => format!("E_{upper}_3"),
        _ => return None,
    };
    Some(pole)
}

/// The first test that fails, in the order given.
fn first_failure(tests: &[(bool, &str)]) -> Option<String> {
    let failed = tests.iter().find(|(passes, _)| !passes)?;
    Some(failed.1.to_string())
}

/// The error calc gives for calling `name` with `a`, if its first look at the
/// arguments finds one.
pub fn check(name: &str, a: &[Value]) -> Option<String> {
    if a.is_empty() || a.iter().any(|v| matches!(v, Value::Object(_))) {
        return None;
    }
    if takes_epsilon(name) && a.len() <= 2 {
        return elementary(name, a);
    }
    // Whether the argument at `at` is absent or passes.
    let ok = |at: usize, test: fn(&Value) -> bool| a.get(at).is_none_or(test);
    let null_or =
        |at: usize, test: fn(&Value) -> bool| ok(at, |v| matches!(v, Value::Null)) || ok(at, test);
    let searched = matches!(
        a[0],
        Value::Matrix(_) | Value::List(_) | Value::Hash(_) | Value::Str(_) | Value::File(_)
    );
    let holds_text = matches!(a[0], Value::File(_) | Value::Str(_));
    let sequence = matches!(a[0], Value::List(_) | Value::Str(_));
    let complex = matches!(a[0], Value::Number(_) | Value::Complex(..));
    let base = |v: &Value| matches!(v, Value::Number(n) if n.is_integer() && !n.is_zero() && !n.numer().abs().is_one());
    match (name, a.len()) {
        ("arg", 1 | 2) => first_failure(&[
            (
                a.get(1).is_none_or(|v| is_number(v) && !is_zero(v)),
                "E_ARG_1",
            ),
            (complex, "E_ARG_2"),
        ]),
        ("bit", 2) => first_failure(&[
            (is_integer(&a[1]), "E_BIT_1"),
            (!matches!(a[0], Value::Complex(..)), "E_BIT_1"),
            (is_number(&a[0]) || is_text(&a[0]), "E_BIT_2"),
        ]),
        ("comb", 2) => first_failure(&[(is_integer(&a[1]), "E_COMB_1")]),
        ("copy", 2..=5) => first_failure(&[
            (
                null_or(4, |v| is_integer(v) && !is_negative(v)),
                "E_COPY_06",
            ),
            (null_or(4, is_count), "E_COPY_07"),
            (
                null_or(3, |v| is_integer(v) && !is_negative(v)),
                "E_COPY_01",
            ),
            (null_or(3, is_count), "E_COPY_02"),
            (
                null_or(2, |v| is_integer(v) && !is_negative(v)),
                "E_COPY_04",
            ),
            (null_or(2, is_count), "E_COPY_05"),
        ]),
        ("cp" | "dp", 2)
            if !a
                .iter()
                .any(|v| matches!(v, Value::List(_) | Value::Str(_))) =>
        {
            let matrix = |v: &Value| matches!(v, Value::Matrix(_));
            let upper = name.to_uppercase();
            let sizes = a.iter().map(|v| match v {
                Value::Matrix(m) => m.data.len(),
                _ => 0,
            });
            let sizes: Vec<usize> = sizes.collect();
            let fits = sizes[0] == sizes[1] && (name == "dp" || sizes[0] == 3);
            first_failure(&[
                (a.iter().all(matrix), &format!("E_{upper}_1")),
                (a.iter().all(is_vector), &format!("E_{upper}_2")),
                (fits, &format!("E_{upper}_3")),
            ])
        }
        ("digit", 2 | 3) => first_failure(&[
            (is_number(&a[0]), "E_DGT_1"),
            (is_integer(&a[1]), "E_DGT_2"),
            (a.get(2).is_none_or(base), "E_DGT_3"),
        ]),
        ("digits", 1 | 2) => first_failure(&[
            (is_number(&a[0]), "E_DGTS_1"),
            (a.get(1).is_none_or(base), "E_DGTS_2"),
        ]),
        ("dm2d" | "gm2g" | "hm2h", 2 | 3) | ("dms2d" | "gms2g" | "hms2h", 3 | 4) => {
            let parts = if name.contains('s') { 3 } else { 2 };
            // calc's `hm2h` uses the names of `h2hm`.
            let upper = match name {
                "hm2h" => "H2HM".to_string(),
                _ => name.to_uppercase(),
            };
            first_failure(&[
                (ok(parts, is_count), &format!("E_{upper}_2")),
                (a[..parts].iter().all(is_number), &format!("E_{upper}_1")),
            ])
        }
        ("errsym", 1) if matches!(&a[0], Value::Str(s) if crate::errors::code(s).is_none()) => {
            Some("E_ERRSYM_3".to_string())
        }
        ("errsym", 1) => first_failure(&[(!is_number(&a[0]) || is_integer(&a[0]), "E_ERRSYM_4")]),
        ("eval", 1) => first_failure(&[(is_text(&a[0]), "E_EVAL_2")]),
        ("fpathopen", 2 | 3) => first_failure(&[(a.iter().all(is_text), "E_FPATHOPEN_1")]),
        ("fseek", 2 | 3) => first_failure(&[
            (matches!(a[0], Value::File(_)), "E_FSEEK_1"),
            (is_integer(&a[1]), "E_FSEEK_2"),
            (ok(2, is_count), "E_FSEEK_2"),
        ]),
        ("fscan", _) => first_failure(&[(matches!(a[0], Value::File(_)), "E_FSCAN_1")]),
        ("fscanf", 2..) => first_failure(&[
            (matches!(a[0], Value::File(_)), "E_FSCANF_1"),
            (is_text(&a[1]), "E_FSCANF_2"),
        ]),
        ("head", 2) => first_failure(&[(is_integer(&a[1]), "E_HEAD_2"), (sequence, "E_HEAD_1")]),
        ("tail", 2) => first_failure(&[(is_integer(&a[1]) && sequence, "E_TAIL_1")]),
        ("highbit" | "lowbit", 1) => {
            let upper = name.to_uppercase();
            first_failure(&[
                (is_number(&a[0]) || is_text(&a[0]), &format!("E_{upper}_1")),
                (is_integer(&a[0]) || is_text(&a[0]), &format!("E_{upper}_2")),
            ])
        }
        ("ilog" | "ilogn", 2) => first_failure(&[(base(&a[1]), "E_ILOGB"), (complex, "E_ILOG")]),
        ("ilog2" | "ilog10", 1) if is_zero(&a[0]) => Some("E_LOGINF".to_string()),
        ("ilog2", 1) => first_failure(&[(complex, "E_IBASE2_LOG")]),
        ("ilog10", 1) => first_failure(&[(complex, "E_IBASE10_LOG")]),
        ("indices", 2) => first_failure(&[
            (is_number(&a[1]), "E_INDICES_2"),
            (
                matches!(a[0], Value::Hash(_) | Value::Matrix(_)),
                "E_INDICES_1",
            ),
        ]),
        ("logn", 2 | 3) => first_failure(&[
            (ok(2, is_epsilon), "E_LOGN_1"),
            (complex, "E_LOGN_2"),
            (!is_zero(&a[0]), "E_LOGN_6"),
            (
                matches!(a[1], Value::Number(_) | Value::Complex(..)),
                "E_LOGN_5",
            ),
            (
                !is_zero(&a[1]) && !matches!(&a[1], Value::Number(n) if n.is_one()),
                "E_LOGN_4",
            ),
        ]),
        ("matfill", 2 | 3) => first_failure(&[(false, "E_MATFILL_1")]),
        ("matmax" | "matmin", 2) => {
            let upper = name.to_uppercase();
            let dims = match &a[0] {
                Value::Matrix(m) => m.dims.len(),
                _ => 0,
            };
            let within = matches!(&a[1], Value::Number(n) if n.numer() <= &BigInt::from(dims));
            first_failure(&[
                (dims > 0, &format!("E_{upper}_1")),
                (
                    is_integer(&a[1]) && is_positive(&a[1]),
                    &format!("E_{upper}_2"),
                ),
                (within, &format!("E_{upper}_3")),
            ])
        }
        ("places", 1 | 2) => first_failure(&[
            (is_number(&a[0]), "E_PLCS_1"),
            (a.get(1).is_none_or(base), "E_PLCS_2"),
        ]),
        ("polar", 2 | 3) => first_failure(&[
            (ok(2, is_positive), "E_POLAR_2"),
            (is_number(&a[0]) && is_number(&a[1]), "E_POLAR_1"),
        ]),
        ("power", 3) => first_failure(&[(is_positive(&a[2]), "E_POWER_3")]),
        ("round" | "bround", 1..=3) => {
            let upper = name.to_uppercase();
            first_failure(&[
                (null_or(1, is_integer), &format!("E_{upper}_2")),
                (null_or(2, is_integer), &format!("E_{upper}_3")),
                (!is_text(&a[0]), &format!("E_{upper}_1")),
            ])
        }
        ("int" | "frac", 1) if matches!(a[0], Value::List(_)) => {
            Some(format!("E_{}", name.to_uppercase()))
        }
        ("root", 2 | 3) => first_failure(&[
            (
                a.get(2).is_none_or(|v| is_number(v) && !is_zero(v)),
                "E_ROOT_3",
            ),
            (is_integer(&a[1]) && is_positive(&a[1]), "E_ROOT_2"),
        ]),
        ("search" | "rsearch", 2..=4) => {
            let upper = name.to_uppercase();
            let last = match (name, a.get(3)) {
                // As calc has it for a fraction.
                ("rsearch", Some(Value::Number(_))) => 3,
                _ => 4,
            };
            first_failure(&[
                (!holds_text || is_text(&a[1]), &format!("E_{upper}_2")),
                (null_or(2, is_integer), &format!("E_{upper}_3")),
                (null_or(3, is_integer), &format!("E_{upper}_{last}")),
                (searched, &format!("E_{upper}_1")),
            ])
        }
        ("segment", 2 | 3) => first_failure(&[
            (is_integer(&a[1]), "E_SEG_2"),
            (ok(2, is_integer), "E_SEG_3"),
            (sequence, "E_SEG_1"),
        ]),
        ("setbit", 2 | 3) => first_failure(&[
            (is_integer(&a[1]), "E_SETBIT_1"),
            (is_text(&a[0]), "E_SETBIT_3"),
            (is_count(&a[1]), "E_SETBIT_2"),
        ]),
        ("strprintf", _) => first_failure(&[(is_text(&a[0]), "E_STRPRINTF_1")]),
        ("printf", 1..) => first_failure(&[(is_text(&a[0]), "E_PRINTF_1")]),
        ("strcpy", 2) => first_failure(&[(a.iter().all(is_text), "E_STRCPY")]),
        ("strncpy", 3) => first_failure(&[(
            is_text(&a[0]) && is_text(&a[1]) && is_count(&a[2]),
            "E_STRNCPY",
        )]),
        ("shift" | "scale", 2) => {
            let upper = name.to_uppercase();
            first_failure(&[(is_integer(&a[1]), &format!("E_{upper}_2"))])
        }
        ("strscan", _) => first_failure(&[(is_text(&a[0]), "E_STRSCAN")]),
        ("strscanf", 2..) => first_failure(&[
            (is_text(&a[0]), "E_STRSCANF_1"),
            (is_text(&a[1]), "E_STRSCANF_2"),
        ]),
        ("substr", 3) => first_failure(&[
            (is_text(&a[0]), "E_SUBSTR_1"),
            (is_integer(&a[1]) && !is_negative(&a[1]), "E_SUBSTR_2"),
            (is_integer(&a[2]) && !is_negative(&a[2]), "E_SUBSTR_2"),
        ]),
        ("xor", _) => {
            let same = |v: &Value| std::mem::discriminant(v) == std::mem::discriminant(&a[0]);
            first_failure(&[
                (a.iter().all(same), "E_XOR_1"),
                (is_number(&a[0]) || is_text(&a[0]), "E_XOR_2"),
            ])
        }
        ("insert", 2..) => first_failure(&[(
            matches!(a[0], Value::List(_) | Value::Hash(_)),
            "E_INSERT_1",
        )]),
        ("delete", 2) => first_failure(&[(
            matches!(a[0], Value::List(_) | Value::Hash(_)),
            "E_DELETE_1",
        )]),
        _ => None,
    }
}

fn is_negative(v: &Value) -> bool {
    matches!(v, Value::Number(n) if n.is_negative())
}

/// How many arguments calc's builtins take, from the least to the most, as in
/// the table of builtins in calc's `func.c`. Without a most, any number.
const ARITY: &[(usize, Option<usize>, &[&str])] = &[
    (
        0,
        Some(1),
        &[
            "argv",
            "base",
            "base2",
            "blocks",
            "display",
            "epsilon",
            "errcount",
            "errmax",
            "errno",
            "error",
            "files",
            "newerror",
            "pi",
            "randbit",
            "randombit",
            "sleep",
            "srand",
            "stoponerror",
            "strerror",
        ],
    ),
    (0, Some(2), &["rand", "random"]),
    (0, Some(3), &["blk"]),
    (0, Some(4), &["srandom"]),
    (
        0,
        Some(0),
        &[
            "assoc",
            "calclevel",
            "calcpath",
            "calc_tty",
            "cmdbuf",
            "freebernoulli",
            "freeeuler",
            "freeglobals",
            "freeredc",
            "freestatics",
            "inputlevel",
            "runtime",
            "seed",
            "systime",
            "time",
            "usertime",
            "version",
        ],
    ),
    (
        0,
        None,
        &[
            "avg", "custom", "fclose", "fflush", "free", "hmean", "list", "max", "min", "null",
            "rewind", "sha1", "sum",
        ],
    ),
    (
        1,
        Some(1),
        &[
            "bernoulli",
            "blkfree",
            "catalan",
            "ceil",
            "char",
            "conj",
            "den",
            "det",
            "errsym",
            "estr",
            "euler",
            "eval",
            "fact",
            "feof",
            "ferror",
            "fgetc",
            "fgetfield",
            "fgetfile",
            "fgetline",
            "fgets",
            "fgetstr",
            "fib",
            "floor",
            "frac",
            "fsize",
            "ftell",
            "getenv",
            "highbit",
            "ilog10",
            "ilog2",
            "im",
            "int",
            "inverse",
            "isalnum",
            "isalpha",
            "isassoc",
            "isatty",
            "isblk",
            "iscntrl",
            "isconfig",
            "isdefined",
            "isdigit",
            "iserror",
            "iseven",
            "isfile",
            "isgraph",
            "ishash",
            "isident",
            "isint",
            "islist",
            "islower",
            "ismat",
            "isnull",
            "isnum",
            "isobj",
            "isobjtype",
            "isoctet",
            "isodd",
            "isprint",
            "isptr",
            "ispunct",
            "isqrt",
            "isrand",
            "israndom",
            "isreal",
            "issimple",
            "isspace",
            "issq",
            "isstr",
            "isupper",
            "isxdigit",
            "lcmfact",
            "links",
            "lowbit",
            "makelist",
            "matdim",
            "matsum",
            "mattrace",
            "mattrans",
            "memsize",
            "name",
            "norm",
            "num",
            "ord",
            "param",
            "pfact",
            "pop",
            "prompt",
            "randperm",
            "re",
            "remove",
            "reverse",
            "saveval",
            "sgn",
            "size",
            "sizeof",
            "sort",
            "str",
            "strlen",
            "strtolower",
            "strtoupper",
            "system",
            "test",
        ],
    ),
    (
        1,
        Some(2),
        &[
            "abs",
            "access",
            "acos",
            "acosh",
            "acot",
            "acoth",
            "acovercos",
            "acoversin",
            "acrd",
            "acsc",
            "acsch",
            "aexcsc",
            "aexsec",
            "agd",
            "ahacovercos",
            "ahacoversin",
            "ahavercos",
            "ahaversin",
            "arg",
            "asec",
            "asech",
            "asin",
            "asinh",
            "atan",
            "atanh",
            "avercos",
            "aversin",
            "btrunc",
            "cas",
            "cfsim",
            "cis",
            "config",
            "cos",
            "cosh",
            "cot",
            "coth",
            "covercos",
            "coversin",
            "crd",
            "csc",
            "csch",
            "d2g",
            "d2r",
            "digits",
            "excsc",
            "exp",
            "exsec",
            "g2d",
            "g2r",
            "gd",
            "hacovercos",
            "hacoversin",
            "havercos",
            "haversin",
            "isprime",
            "ln",
            "log",
            "log2",
            "ltol",
            "nextprime",
            "pix",
            "places",
            "popcnt",
            "prevprime",
            "putenv",
            "r2d",
            "r2g",
            "sec",
            "sech",
            "sin",
            "sinh",
            "tan",
            "tanh",
            "trunc",
            "vercos",
            "versin",
        ],
    ),
    (
        1,
        Some(3),
        &[
            "appr", "bround", "cfappr", "factor", "protect", "ptest", "round", "sqrt",
        ],
    ),
    (1, Some(5), &["nextcand", "prevcand"]),
    (
        1,
        None,
        &[
            "append",
            "gcd",
            "hash",
            "join",
            "lcm",
            "poly",
            "printf",
            "push",
            "rm",
            "scan",
            "ssq",
            "strcat",
            "strprintf",
            "xor",
        ],
    ),
    (
        2,
        Some(2),
        &[
            "bit",
            "cmp",
            "comb",
            "count",
            "cp",
            "delete",
            "dp",
            "fcnt",
            "fopen",
            "forall",
            "fputc",
            "frem",
            "gcdrem",
            "head",
            "ilog",
            "ilogn",
            "indices",
            "iroot",
            "ismult",
            "isrel",
            "istype",
            "jacobi",
            "lfactor",
            "matmax",
            "matmin",
            "minv",
            "mmin",
            "modify",
            "perm",
            "rcin",
            "rcout",
            "rcsq",
            "scale",
            "select",
            "strcasecmp",
            "strcmp",
            "strcpy",
            "strpos",
            "swap",
            "tail",
            "ungetc",
        ],
    ),
    (
        2,
        Some(3),
        &[
            "atan2",
            "digit",
            "dm2d",
            "fpathopen",
            "freopen",
            "fseek",
            "gm2g",
            "hm2h",
            "hypot",
            "logn",
            "matfill",
            "mod",
            "near",
            "polar",
            "power",
            "quo",
            "root",
            "segment",
            "setbit",
        ],
    ),
    (2, Some(4), &["rsearch", "search"]),
    (2, Some(5), &["blkcpy", "copy"]),
    (
        2,
        None,
        &[
            "fprintf", "fputs", "fputstr", "fscan", "fscanf", "insert", "scanf", "strscan",
            "strscanf",
        ],
    ),
    (
        3,
        Some(3),
        &[
            "meq",
            "mne",
            "pmod",
            "rcmul",
            "rcpow",
            "strncasecmp",
            "strncmp",
            "strncpy",
            "substr",
        ],
    ),
    (
        3,
        Some(4),
        &["d2dm", "dms2d", "g2gm", "gms2g", "h2hm", "hms2h"],
    ),
    (4, Some(4), &["hnrmod"]),
    (4, Some(5), &["d2dms", "g2gms", "h2hms", "quomod"]),
];

/// calc's complaint about the number of arguments, if there is one.
pub fn wrong_count(name: &str, count: usize) -> Option<String> {
    let has_name = |row: &&(usize, Option<usize>, &[&str])| row.2.contains(&name);
    let (least, most, _) = ARITY.iter().find(has_name)?;
    let wanted = match most {
        Some(most) if most == least => least.to_string(),
        Some(most) => format!("{least}-{most}"),
        None => format!("at least {least}"),
    };
    let right = *least <= count && most.is_none_or(|most| count <= most);
    let s = if wanted == "1" { "" } else { "s" };
    (!right).then(|| format!("{name}() expects {wanted} argument{s}, got {count}"))
}
