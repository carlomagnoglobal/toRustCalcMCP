//! The `show` command, which lists what a session holds.

use crate::builtins;
use crate::config::{Config, Mode};
use crate::eval::Interp;
use crate::number::Num;
use crate::value::Value;

/// What can be shown. Four letters are enough to name a kind, as in calc.
const KINDS: [&str; 19] = [
    "blocks",
    "builtin",
    "config",
    "constants",
    "custom",
    "errors",
    "files",
    "functions",
    "globaltypes",
    "objfunctions",
    "objtypes",
    "opcodes",
    "sizes",
    "realglobals",
    "statics",
    "numbers",
    "redcdata",
    "strings",
    "literals",
];

/// The functions an object type `xx` may define, and their arguments.
const OBJECT_FUNCTIONS: [(&str, u8); 43] = [
    ("print", 1),
    ("one", 1),
    ("test", 1),
    ("add", 2),
    ("sub", 2),
    ("neg", 1),
    ("mul", 2),
    ("div", 2),
    ("inv", 1),
    ("abs", 2),
    ("norm", 1),
    ("conj", 1),
    ("pow", 2),
    ("sgn", 1),
    ("cmp", 2),
    ("rel", 2),
    ("quo", 3),
    ("mod", 3),
    ("int", 1),
    ("frac", 1),
    ("inc", 1),
    ("dec", 1),
    ("square", 1),
    ("scale", 2),
    ("shift", 2),
    ("round", 3),
    ("bround", 3),
    ("root", 3),
    ("sqrt", 3),
    ("or", 2),
    ("and", 2),
    ("not", 1),
    ("fact", 1),
    ("min", 1),
    ("max", 1),
    ("sum", 1),
    ("assign", 2),
    ("xor", 2),
    ("comp", 1),
    ("content", 1),
    ("hashop", 2),
    ("backslash", 1),
    ("setminus", 2),
];

/// A number after how many digits it has, shortened if it is long.
fn number(x: &Num, shorten: bool) -> String {
    let fraction = Config {
        mode: Mode::Frac,
        ..Default::default()
    };
    let digits = |text: String| text.trim_start_matches('-').len();
    let count = match x.is_integer() {
        true => format!("({})", digits(x.numer().to_string())),
        false => format!(
            "({}/{})",
            digits(x.numer().to_string()),
            digits(x.denom().to_string())
        ),
    };
    let mut text = Value::Number(x.clone()).render(&fraction);
    if shorten && text.len() > 30 {
        text = format!("{}...{}", &text[..14], &text[text.len() - 14..]);
    }
    format!("{count:<17}{text}")
}

fn kind_of(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Number(x) => format!("real = {}", number(x, true)),
        Value::Complex(re, im) => {
            format!("complex = {}+{}i", number(re, true), number(im, true))
        }
        Value::Str(s) => format!("string = \"{s}\""),
        Value::List(_) => "list".to_string(),
        Value::Matrix(_) => "matrix".to_string(),
        Value::Hash(_) => "association".to_string(),
        Value::Object(o) => format!("{} object", o.kind.name),
        Value::Block(b) if b.named.is_some() => "named block".to_string(),
        Value::Block(_) => "octet block".to_string(),
        Value::File(fd) => format!("file id {fd}"),
        other => other.render(&Config::default()),
    }
}

/// What `show` alone says.
pub const HINT: &str = "\
SHOW command to be followed by at least four letters of one of:
\tblocks, builtin, config, constants, custom, errors, files, functions,
\tglobaltypes, objfunctions, objtypes, opcodes, sizes, realglobals,
\tstatics, numbers, redcdata, strings, literals
";

/// Whether this names something to show.
pub fn knows(what: &str) -> bool {
    let Some(start) = what.get(..4) else {
        return false;
    };
    KINDS.iter().any(|kind| kind.starts_with(start))
}

/// The text of `show WHAT`.
pub fn show(it: &Interp, what: &str) -> Result<String, String> {
    if what.is_empty() {
        return Ok(HINT.to_string());
    }
    let kind = KINDS
        .iter()
        .find(|kind| what.len() >= 4 && kind.starts_with(&what[..what.len().min(4)]))
        .ok_or_else(|| format!("show takes at least four letters of: {}", KINDS.join(", ")))?;
    let mut out = Vec::new();
    match *kind {
        "builtin" => {
            out.push("\nName\tArguments and description\n".to_string());
            let rows = builtins::catalog().iter();
            out.extend(rows.map(|(name, usage, about)| format!("{name:<14} {usage:<28} {about}")));
            out.push(String::new());
        }
        "config" => {
            let mut fresh = Interp::new();
            fresh.cfg = it.cfg.clone();
            fresh.debug_levels = it.debug_levels.clone();
            fresh.config_strings = it.config_strings.clone();
            let all = fresh.eval_str("config(\"all\")")?;
            out.push(all.render(&it.cfg));
        }
        "functions" => {
            let functions: Vec<_> = it.functions().collect();
            out.push("Name\tArguments\n----\t---------".to_string());
            for (name, arguments) in &functions {
                out.push(format!("{name:<12}\t{arguments:<2}"));
            }
            match functions.len() {
                0 => out.push("No user functions defined".to_string()),
                n => out.push(format!("\nNumber: {n}")),
            }
        }
        "globaltypes" => {
            out.push("\nName    Level    Type\n----    -----    -----".to_string());
            let variables: Vec<_> = it.variables().collect();
            for (name, value) in &variables {
                // A `static` of a file is kept under its name and a number.
                let (name, level) = match name.split_once('\0') {
                    Some((name, _)) => (name, 1),
                    None => (name.as_str(), 0),
                };
                out.push(format!("{name:<11}{level}     {}", kind_of(value)));
            }
            out.push(format!("\nNumber: {}", variables.len()));
        }
        "realglobals" => {
            out.push(
                "\nName    Digits           Value\n----    ------           -----".to_string(),
            );
            for (name, value) in it.variables() {
                if let Value::Number(x) = value {
                    let (name, mark) = match name.split_once('\0') {
                        Some((name, _)) => (name, " (s)"),
                        None => (name.as_str(), ""),
                    };
                    out.push(format!("{name:<8}{mark}{}", number(x, false)));
                }
            }
            out.push(String::new());
        }
        "statics" => {
            let statics: Vec<_> = it.static_variables().collect();
            if statics.is_empty() {
                return Ok("No un-scoped static variables\n".to_string());
            }
            out.push("\nName    Type\n----    -----".to_string());
            for (name, value) in &statics {
                out.push(format!("{name:<8}{}", kind_of(value)));
            }
            out.push(format!("\nNumber: {}", statics.len()));
        }
        "objtypes" => {
            let mut types: Vec<_> = it.obj_types.values().collect();
            types.sort_by_key(|kind| kind.index);
            for kind in &types {
                out.push(format!("\t{}\t{{{}}}", kind.name, kind.fields.join(",")));
            }
            if types.is_empty() {
                out.push("No object types defined".to_string());
            }
        }
        "objfunctions" => {
            out.push("\nThese may be defined for an object type xx.\n\nName    Args".to_string());
            for (name, arguments) in OBJECT_FUNCTIONS {
                out.push(format!("{:<11} {arguments}", format!("xx_{name}")));
            }
            out.push(String::new());
        }
        "errors" => {
            let mut errors: Vec<_> = it.error_messages.iter().collect();
            errors.sort();
            for (code, message) in &errors {
                out.push(format!("{code}: {message}"));
            }
            if errors.is_empty() {
                out.push("No new error-values created".to_string());
            }
        }
        "blocks" => {
            out.push(" id   name\n----  -----".to_string());
            for (id, block) in it.named_blocks.iter().enumerate() {
                let name = block.named.as_ref().map_or("", |(_, name)| name);
                out.push(format!("{id:>3}   {name}"));
            }
            out.push(String::new());
        }
        "files" => {
            for (id, name, mode) in [(0, "stdin", 'r'), (1, "stdout", 'w'), (2, "stderr", 'w')] {
                out.push(format!("\tFILE {id} \"({name})\" ({mode})"));
            }
            let open = (0..it.open_files.len()).filter(|&at| !it.open_files[at].0.is_empty());
            let open: Vec<usize> = open.collect();
            for at in &open {
                out.push(format!("\t{}", it.file_details(*at as i64 + 3)?));
            }
            out.push(format!("\tNumber open = {}", open.len() + 3));
        }
        "custom" if !it.allow_custom => {
            return Err("show custom: start with -C to allow custom functions".to_string());
        }
        "custom" => {
            for (name, _, _, about) in crate::custom::FUNCTIONS {
                out.push(format!("{name:<10} {about}"));
            }
        }
        // These list how calc itself works inside.
        internal => return Err(format!("show {internal}: this port has none")),
    }
    Ok(out.join("\n") + "\n")
}
