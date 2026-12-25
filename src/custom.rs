//! `custom()`, calc's way to call functions linked into the program, with the
//! ones calc itself brings. As in calc, the `-C` option turns them on.

use crate::eval::Interp;
use crate::number::Num;
use crate::value::Value;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

/// Name, fewest and most arguments (`None` for any number), and what it does.
type Entry = (&'static str, usize, Option<usize>, &'static str);

pub const FUNCTIONS: [Entry; 7] = [
    ("argv", 0, None, "describe the arguments and count them"),
    ("devnull", 0, None, "do nothing"),
    ("help", 1, Some(1), "describe a custom function"),
    (
        "sysinfo",
        0,
        Some(1),
        "a built-in limit or default, by name",
    ),
    (
        "pzasusb8",
        1,
        Some(1),
        "print a numerator's octets, 32 bits to a line",
    ),
    ("pmodm127", 1, Some(1), "2^(2^127-1) mod the argument"),
    ("register", 1, Some(2), "read or set one of 32 registers"),
];

/// The limits and defaults of calc's that the port has too.
const LIMITS: [(&str, i64, &str); 8] = [
    ("BASEB", 32, "bits in a digit of a number"),
    ("BLK_CHUNKSIZE", 256, "octets a block grows by"),
    ("DISPLAY_DEFAULT", 20, "digits shown at first"),
    ("EPSILONPREC_DEFAULT", 67, "bits in the first epsilon"),
    ("INIT_J", 36, "first index into the table of rand()"),
    ("INIT_K", 99, "second index into the table of rand()"),
    ("MAXPRINT_DEFAULT", 16, "elements printed at first"),
    ("REGNUM_MAX", 31, "last register"),
];

pub fn call(it: &mut Interp, a: &[Value]) -> Result<Value, String> {
    if !it.allow_custom {
        eprintln!("custom: functions are off; start with -C to use them");
        return Err("E_NO_C_ARG".to_string());
    }
    let Some((name, args)) = a.split_first() else {
        it.emit("\nName\tArgs\tDescription\n\n");
        for (name, least, most, about) in FUNCTIONS {
            let count = match most {
                None => format!("{least}+"),
                Some(most) if most == least => least.to_string(),
                Some(most) => format!("{least}-{most}"),
            };
            it.emit(&format!("{name:<9} {count:<6}{about}\n"));
        }
        it.emit("\n");
        return Ok(Value::Null);
    };
    let Value::Str(name) = name else {
        return Err("custom: the first argument must be a name".to_string());
    };
    let entry = FUNCTIONS.iter().find(|f| *f.0 == ***name);
    let &(_, least, most, _) = entry.ok_or("E_UNK_CUSTOM")?;
    if args.len() < least || most.is_some_and(|most| args.len() > most) {
        return Err(format!("custom: wrong number of arguments for {name}"));
    }
    let whole = |v: &Value| match v {
        Value::Number(n) if n.is_integer() => Ok(n.to_integer()),
        _ => Err(format!("custom: {name} needs an integer")),
    };
    let integer = |n: BigInt| Value::Number(Num::from_integer(n));
    Ok(match name.as_str() {
        "argv" => {
            for (at, arg) in args.iter().enumerate() {
                let mut measure = |name: &str| {
                    let size = it.builtins[name](it, std::slice::from_ref(arg));
                    size.map_or_else(|_| "0".to_string(), |v| v.render(&it.cfg))
                };
                let (size, octets) = (measure("size"), measure("sizeof"));
                let size = match arg {
                    Value::File(_) => size,
                    _ => format!("size={size}"),
                };
                let kind = kind(arg);
                it.emit(&format!(
                    "\targ[{at}]\t{kind:<16}\t{size}\tsizeof={octets}\n"
                ));
            }
            integer(args.len().into())
        }
        "help" => {
            let about = FUNCTIONS
                .iter()
                .find(|f| matches!(&args[0], Value::Str(name) if **name == f.0));
            let about = about.ok_or("custom: no help on that")?;
            it.emit(&format!("{}: {}\n", about.0, about.3));
            Value::Null
        }
        "sysinfo" => match args.first() {
            Some(Value::Str(name)) => {
                let name = name.to_ascii_uppercase();
                match LIMITS.iter().find(|l| l.0 == name) {
                    Some(limit) => integer(limit.1.into()),
                    None => Value::Null,
                }
            }
            _ => {
                let part = args.first().map_or(Ok(0.into()), whole)?;
                for (name, value, about) in LIMITS {
                    it.emit(&match part.to_i64() {
                        Some(0) => format!("\t{name:<23}\t{about}\n"),
                        Some(1) => format!("\t{name:<23}\t{value}\n"),
                        Some(2) => format!("\t{about:<23}\t{value}\n"),
                        _ => return Err("custom: sysinfo needs a name, 0, 1 or 2".to_string()),
                    });
                }
                Value::Null
            }
        },
        "pzasusb8" => {
            let Value::Number(n) = &args[0] else {
                return Err("custom: pzasusb8 needs a real number".to_string());
            };
            for (at, digit) in n.numer().magnitude().iter_u32_digits().enumerate() {
                let octets = digit.to_le_bytes().map(|o| format!("{o:02x}")).concat();
                it.emit(&format!("{at}:\t{octets}\n"));
            }
            Value::Null
        }
        "pmodm127" => {
            let modulus = whole(&args[0])?;
            if !modulus.is_positive() {
                return Err("custom: pmodm127 needs a positive integer".to_string());
            }
            let exponent = (BigInt::from(1) << 127) - 1;
            integer(BigInt::from(2).modpow(&exponent, &modulus))
        }
        "register" => {
            let at = whole(&args[0])?.to_usize();
            let slot = at.and_then(|at| it.custom_registers.get_mut(at));
            let slot = slot.ok_or("custom: no such register")?;
            let old = slot.clone();
            if let Some(new) = args.get(1) {
                *slot = new.clone();
            }
            old
        }
        _ => Value::Null,
    })
}

/// The name calc's `argv` function has for the type of a value.
fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Number(_) => "rational_value",
        Value::Complex(..) => "complex_value",
        Value::Pointer(_) | Value::Literal(_) => "address",
        Value::Str(_) => "string",
        Value::Matrix(_) => "matrix",
        Value::List(_) => "list",
        Value::Hash(_) => "assoc",
        Value::Object(_) => "object",
        Value::File(_) => "file",
        Value::Rand(_) => "rand_state",
        Value::Random(_) => "random_state",
        Value::Settings(_) => "config_state",
        Value::Sha1(_) => "hash_state",
        Value::Block(_) => "octet_block",
        _ => "unknown",
    }
}
