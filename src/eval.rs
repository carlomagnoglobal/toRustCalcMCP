//! Tree-walking evaluator.

use crate::block;
use crate::builtins;
use crate::calc;
use crate::calc::arguments::{self, Shape, NO_ELEMENTS};
use crate::config::Config;
use crate::errors;
use crate::input::{Octet, Source};
use crate::matrix::{self, is_true, Matrix, ObjType, Object};
use crate::number::{self, Num};
use crate::parser::{is_place, BinOp, Expr, Scope, UnOp};
use crate::place::{Access, Place, Root};
use crate::ratio;
use crate::scan::{self, Scanned};
use crate::value::{guard, Atom, Itself, Text, Value};
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

/// Deepest allowed nesting of `read`.
const MAX_READ_DEPTH: usize = 32;

/// Where `read` looks when `CALCPATH` is not set, after the current directory.
const DEFAULT_CALCPATH: &str =
    ".:./cal:~/.cal:/usr/local/share/calc:/usr/share/calc:/usr/share/calc/custom";

/// What reading an association gives for indices it does not have.
const NO_ELEMENT: &str = "no such element";

/// Reading an association element that is not there gives null.
fn absent_is_null(found: Result<Value, String>) -> Result<Value, String> {
    match found {
        Err(e) if e == NO_ELEMENT => Ok(Value::Null),
        other => other,
    }
}

/// The child of `value` that `step` selects, and how many of its indices are
/// used if the next level takes the rest: calc lets `a[i][j]` be written `a[i,j]`.
fn child<'a>(
    value: &'a mut Value,
    step: &Access,
    used: usize,
    create: bool,
) -> Result<(&'a mut Value, usize), String> {
    let shape = Shape::of(value.bare_ref());
    find_child(value, step, used, create).map_err(|message| match step {
        Access::Member(..) => message,
        _ if message == NO_ELEMENT => message,
        Access::Flat(at) => shape.no_position(*at),
        Access::Index(all) => shape.no_element(all, used),
    })
}

/// `child`, whose failures have no words of their own.
fn find_child<'a>(
    value: &'a mut Value,
    step: &Access,
    used: usize,
    create: bool,
) -> Result<(&'a mut Value, usize), String> {
    let out_of_bounds = String::new;
    // A negative list index counts from the end.
    let from_end = |i: i64, len: usize| -> Result<usize, String> {
        let at = if i < 0 { i + len as i64 } else { i };
        usize::try_from(at)
            .ok()
            .filter(|&at| at < len)
            .ok_or_else(out_of_bounds)
    };
    match (value.bare_mut(), step) {
        (Value::Matrix(m), Access::Index(all)) => {
            let indices = &all[used..];
            let take = m.dims.len().min(indices.len());
            let positions = indices[..take]
                .iter()
                .map(Atom::position)
                .collect::<Result<Vec<_>, _>>()?;
            let at = m.offset(&positions)?;
            let used = used + take;
            Ok((
                &mut Rc::make_mut(m).data[at],
                if used == all.len() { 0 } else { used },
            ))
        }
        (Value::Matrix(m), Access::Flat(i)) => {
            let at = usize::try_from(*i).map_err(|_| out_of_bounds())?;
            Ok((
                Rc::make_mut(m).data.get_mut(at).ok_or_else(out_of_bounds)?,
                0,
            ))
        }
        (Value::List(_), Access::Index(all)) if all.is_empty() => {
            Err("list has only one dimension".to_string())
        }
        (Value::List(items), Access::Index(all)) => {
            let at = from_end(all[used].position()?, items.len())?;
            let used = used + 1;
            Ok((&mut items[at], if used == all.len() { 0 } else { used }))
        }
        (Value::Hash(map), Access::Index(all)) => {
            let key = all[used..].to_vec();
            if create {
                Ok((map.element(key), 0))
            } else {
                Ok((map.get_mut(&key).ok_or(NO_ELEMENT)?, 0))
            }
        }
        (Value::Hash(map), Access::Flat(i)) => {
            let at = usize::try_from(*i).map_err(|_| out_of_bounds())?;
            Ok((map.values_mut().nth(at).ok_or_else(out_of_bounds)?, 0))
        }
        (Value::List(items), Access::Flat(i)) => {
            let at = from_end(*i, items.len())?;
            Ok((&mut items[at], 0))
        }
        (Value::Object(o), Access::Flat(i)) => {
            let at = usize::try_from(*i).map_err(|_| out_of_bounds())?;
            Ok((o.values.get_mut(at).ok_or_else(out_of_bounds)?, 0))
        }
        (Value::Object(o), Access::Member(name, _)) => {
            let at = o.kind.fields.iter().position(|f| f == name);
            let at = at.ok_or_else(|| format!("obj {} has no member {name}", o.kind.name))?;
            Ok((&mut o.values[at], 0))
        }
        // As in calc, a name leads to the element that has its number.
        (Value::Matrix(m), Access::Member(_, number)) => {
            let element = Rc::make_mut(m).data.get_mut(*number);
            Ok((element.ok_or("Non-existent element for matrix")?, 0))
        }
        (Value::List(items), Access::Member(_, number)) => {
            let element = items.get_mut(*number);
            Ok((element.ok_or("Index out of bounds for list")?, 0))
        }
        (_, Access::Member(..)) => Err(NO_ELEMENTS.to_string()),
        _ => Err(String::new()),
    }
}

fn walk<'a>(
    mut value: &'a mut Value,
    path: &[Access],
    create: bool,
) -> Result<&'a mut Value, String> {
    for step in path {
        let mut used = 0;
        loop {
            (value, used) = child(value, step, used, create)?;
            if used == 0 {
                break;
            }
        }
    }
    Ok(value)
}

/// `#x`: the bits set in an integer, a string or a block.
fn content(value: &Value) -> Result<Value, String> {
    let octets = |bytes: &[u8]| bytes.iter().map(|b| u64::from(b.count_ones())).sum();
    let count: u64 = match value {
        Value::Number(n) => n.numer().magnitude().count_ones(),
        Value::Str(s) => octets(&crate::octets::bytes(s)),
        Value::Block(b) => octets(&b.bytes()),
        _ => return Err("# cannot count that".to_string()),
    };
    Ok(Value::Number(Num::from_integer(count.into())))
}

/// The local for each of `count` arguments: the parameter names, then hidden
/// ones, and any parameter without an argument.
fn argument_names(params: &[String], count: usize) -> Vec<String> {
    (0..count.max(params.len()))
        .map(|i| match params.get(i) {
            Some(name) => name.clone(),
            None => format!("\0{}", i + 1),
        })
        .collect()
}

/// Whether `name` with this many arguments changes a list: `push(x, v..)`,
/// `pop(x)`, `append(x, v..)`, `remove(x)`, `insert(x, i, v..)`, `delete(x, i)`.
fn list_change(name: &str, count: usize) -> bool {
    match name {
        "push" | "append" => count >= 2,
        "pop" | "remove" => count == 1,
        "insert" => count >= 3,
        "delete" => count == 2,
        _ => false,
    }
}

/// The failure to find the place that `*x` names.
const NOT_A_POINTER: &str = "not a pointer";

/// Whether an argument names something a builtin can store into.
fn writable(e: &Expr) -> bool {
    match e {
        Expr::Var(_) | Expr::Assign(..) => true,
        Expr::Store(place, _, _) => is_place(place),
        e => is_place(e),
    }
}

/// The conversion letter of each argument a `printf` format takes.
fn conversions(format: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            let letter = chars.find(|c| !c.is_ascii_digit() && !"-.l".contains(*c));
            // Any other letter stands for itself and takes no argument.
            out.extend(letter.filter(|c| "dfsgercxobn".contains(*c)));
        }
    }
    out
}

/// The place of an octet in something of `size` octets.
fn octet_index(step: &Access, shape: Shape, size: usize) -> Result<usize, String> {
    let (at, wrong) = match step {
        // calc has no such index; here it counts the octets too.
        Access::Flat(i) => (Ok(*i), shape.no_element(&[], 0)),
        Access::Index(all) if all.len() == 1 => (all[0].position(), shape.no_element(all, 0)),
        Access::Member(..) => return Err(NO_ELEMENTS.to_string()),
        _ => return Err("only one index leads to an octet".to_string()),
    };
    let at = at.ok().and_then(|at| usize::try_from(at).ok());
    at.filter(|&at| at < size).ok_or(wrong)
}

/// A copy of what `path` leads to from `value`, which may be an octet.
fn load(value: &mut Value, path: &[Access], create: bool) -> Result<Value, String> {
    let Some((last, rest)) = path.split_last() else {
        return Ok(value.clone());
    };
    let container = walk(value, rest, create)?.bare_mut();
    if let Value::Block(b) = container {
        let octet = b.get(octet_index(last, Shape::Block, b.capacity())?)?;
        return Ok(Value::Number(Num::from_integer(octet.into())));
    }
    if let Value::Str(s) = container {
        let octets = crate::octets::bytes(s);
        let octet = octets[octet_index(last, Shape::Text, octets.len())?];
        return Ok(Value::Number(Num::from_integer(octet.into())));
    }
    walk(container, std::slice::from_ref(last), create).map(|v| v.clone())
}

/// Arithmetic and comparison with pointers, which count elements. `octets`
/// tells that the left one points into a block or string.
fn pointer_op(op: BinOp, lv: &Value, rv: &Value, octets: bool) -> Result<Value, String> {
    let number = |n: i64| Value::Number(Num::from_integer(n.into()));
    let whole = |n: &Num| {
        let n = n.is_integer().then(|| n.numer().to_i64()).flatten();
        n.ok_or("a pointer moves by whole elements".to_string())
    };
    match (op, lv, rv) {
        (BinOp::Eq, a, b) => Ok(Value::boolean(a == b)),
        (BinOp::Ne, a, b) => Ok(Value::boolean(a != b)),
        // Later versions than calc 2.15.1 only let pointers to octets move.
        (BinOp::Add | BinOp::Sub, Value::Pointer(_), Value::Number(_)) if !octets => {
            Err("E_INVALID_ADDR_OP".to_string())
        }
        (BinOp::Add, Value::Pointer(p), Value::Number(n)) => {
            Ok(Value::Pointer(Box::new(p.offset(whole(n)?)?)))
        }
        (BinOp::Sub, Value::Pointer(p), Value::Number(n)) => {
            Ok(Value::Pointer(Box::new(p.offset(-whole(n)?)?)))
        }
        (_, Value::Pointer(a), Value::Pointer(b)) if a.same_base(b) => {
            let by = a.position().unwrap_or_default() - b.position().unwrap_or_default();
            match op {
                BinOp::Sub => Ok(number(by)),
                BinOp::Lt => Ok(Value::boolean(by < 0)),
                BinOp::Le => Ok(Value::boolean(by <= 0)),
                BinOp::Gt => Ok(Value::boolean(by > 0)),
                BinOp::Ge => Ok(Value::boolean(by >= 0)),
                BinOp::Add => Err("E_INVALID_ADDR_OP".to_string()),
                _ => Err("pointers do not take this operator".to_string()),
            }
        }
        (BinOp::Add, Value::Pointer(_), Value::Pointer(_)) => Err("E_INVALID_ADDR_OP".to_string()),
        _ => Err("pointers do not take this operator".to_string()),
    }
}

/// What an `fopen` mode allows.
#[derive(Clone, Copy, Debug)]
pub struct FileMode {
    pub read: bool,
    pub write: bool,
    pub append: bool,
}

pub type BuiltinFn = fn(&mut Interp, &[Value]) -> Result<Value, String>;

/// What a `static` variable belongs to: the function body declaring it.
type StaticKey = (usize, String);

/// A running function call.
pub(crate) struct Frame {
    body: Rc<Expr>,
    /// The local holding each argument, for `param`.
    pub(crate) args: Vec<String>,
    /// Where each argument passed by reference came from, for `&a`.
    referred: HashMap<String, Place>,
    /// Names this call has declared `static`.
    statics: std::collections::HashSet<String>,
    /// Whether this is an `eval`, which makes global variables.
    apart: bool,
}

/// Pending non-local exit from a block or loop.
pub enum Flow {
    Return(Value),
    Break,
    Continue,
    Goto(String),
}

/// Deepest allowed nesting of user function calls, to avoid stack overflow.
const MAX_CALL_DEPTH: usize = 512;

/// Most lines kept from `print` inside blocks, so a runaway loop stays bounded.
const MAX_OUTPUT_LINES: usize = 100_000;

/// The state the port's random number generator starts in.
pub(crate) const FIRST_SEED: u64 = 1;

/// How far a `quit` reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Halt {
    /// In a function, it drops the rest of the line being run.
    Line,
    /// Elsewhere, it ends the file or input being read.
    Input,
    /// `abort` ends the program.
    Everything,
    /// An error that has been shown already.
    Reported,
}

/// What calc's `-m` option lets a session do.
#[derive(Clone, Copy, Debug)]
pub struct Permissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

pub struct Interp {
    pub cfg: Config,
    pub global_vars: HashMap<String, Value>,
    /// The user's functions, whose names are apart from those of variables.
    pub functions: HashMap<String, Value>,
    pub scope_stack: Vec<HashMap<String, Value>>, // Stack of local scopes
    pub(crate) frames: Vec<Frame>,                // One for each local scope
    statics: HashMap<StaticKey, Value>,           // Kept between calls
    pub(crate) static_names: crate::parser::StaticNames, // Of the file being run
    /// What is being run on the command line, innermost last.
    pub(crate) sources: Vec<crate::input::Source>,
    /// Standard input that was read but not used yet.
    pub(crate) typed: Vec<u8>,
    /// What the check before running remembers.
    pub(crate) compiled: crate::calc::syntax::Memory,
    pub builtins: HashMap<String, BuiltinFn>,
    /// The generator of `rand()`, once it is used.
    pub calc_rand: Option<crate::rand::Generator>,
    /// The generator of `random()`.
    pub blum: crate::blum::Blum,
    pub rng_seed: u64,                        // Seed for RNG (LCG-style)
    pub error_count: i64,                     // Number of errors occurred
    pub error_max: i64,                       // Error values allowed; -1 for any number
    pub last_errno: i64,                      // Last error code
    pub error_messages: HashMap<i64, String>, // Error code to message mapping
    pub open_files: Vec<(String, u64)>,       // File path and current position for each fd
    /// What `ungetc` put back into a file, and the position it starts at.
    pub pushed: HashMap<usize, (u64, Vec<u8>)>,
    pub file_modes: Vec<FileMode>, // How each of `open_files` was opened
    pub next_fd: i64,              // Next available file descriptor
    pub named_blocks: Vec<block::Block>, // calc's named blocks, by number
    pub eval_stack: Vec<Value>,    // Evaluation stack for push/pop
    pub argv_vec: Vec<String>,     // Command-line arguments
    pub current_cmd: String,       // Current command buffer
    pub flow: Option<Flow>,        // Pending return/break/continue
    pub output: Vec<String>,       // Text printed inside blocks
    pub obj_types: HashMap<String, Rc<ObjType>>,
    /// Levels set by `config("resource_debug", n)` and the like.
    pub debug_levels: HashMap<String, i64>,
    /// Text settings changed with `config()`.
    pub config_strings: HashMap<String, String>,
    /// Whether output goes straight to the terminal, which can also be read.
    pub console: bool,
    /// Set by `quit` and `abort`, whose failure then is not an error.
    pub halted: Option<Halt>,
    pub allowed: Permissions,
    /// calc's `stoponerror`: above zero an error ends the program, below zero
    /// it does not, and at zero the `-c` option decides.
    pub stop_on_error: i64,
    /// Whether `custom()` may be used, as `-C` says.
    pub allow_custom: bool,
    /// The constants met so far, by how they are written and by value.
    literals: HashMap<String, Value>,
    numbers: HashSet<Num>,
    texts: HashSet<Text>,
    /// Go on after an error, as `-c` asks.
    pub keep_going: bool,
    pub custom_registers: Vec<Value>,
    /// Whether `protect` has been used, so that values may have a status.
    pub(crate) protecting: bool,
    block_guards: HashMap<usize, u16>, // Statuses of named blocks
    capturing: u32,                    // Depth of places that collect what is printed
    catching: u32,                     // Depth of places where a failure becomes an error value
    line_open: bool,                   // Whether the last output line is unfinished
    read_done: HashSet<PathBuf>,       // Files already read, for `read -once`
    read_stack: Vec<PathBuf>,          // Directories of the files being read
    /// Whether values become `.`, which `saveval` sets.
    pub(crate) saving: bool,
    /// How many `eval` calls are running.
    pub(crate) evaluating: usize,
}

impl Default for Interp {
    fn default() -> Self {
        let mut it = Interp {
            cfg: Config::default(),
            global_vars: HashMap::new(),
            functions: HashMap::new(),
            scope_stack: Vec::new(),
            frames: Vec::new(),
            statics: HashMap::new(),
            static_names: Default::default(),
            sources: Vec::new(),
            typed: Vec::new(),
            compiled: Default::default(),
            builtins: HashMap::new(),
            calc_rand: None,
            blum: Default::default(),
            rng_seed: FIRST_SEED,
            error_count: 0,
            error_max: -1,
            last_errno: 0,
            error_messages: HashMap::new(),
            open_files: Vec::new(),
            pushed: HashMap::new(),
            file_modes: Vec::new(),
            next_fd: 3, // 0=stdin, 1=stdout, 2=stderr
            named_blocks: Vec::new(),
            eval_stack: Vec::new(),
            argv_vec: Vec::new(),
            current_cmd: String::new(),
            flow: None,
            output: Vec::new(),
            obj_types: HashMap::new(),
            debug_levels: HashMap::new(),
            config_strings: HashMap::new(),
            console: false,
            halted: None,
            allowed: Permissions {
                read: true,
                write: true,
                execute: true,
            },
            stop_on_error: 0,
            allow_custom: false,
            literals: HashMap::new(),
            numbers: HashSet::new(),
            texts: HashSet::new(),
            keep_going: false,
            custom_registers: vec![Value::Number(Num::zero()); 32],
            protecting: false,
            block_guards: HashMap::new(),
            capturing: 0,
            catching: 0,
            line_open: false,
            read_done: HashSet::new(),
            read_stack: Vec::new(),
            saving: true,
            evaluating: 0,
        };
        builtins::register(&mut it.builtins);
        it
    }
}

/// The elements a `{..}` initialiser fills.
/// Store the item `at` of `{..}` in `value`, or name calc's error.
fn set_item(value: &mut Value, at: usize, new: Value) -> Result<(), String> {
    if value.status() & guard::NO_COPY_TO != 0 {
        return Err("E_INIT_02".to_string());
    }
    let outside = || "E_INIT_03".to_string();
    match value.bare_mut() {
        Value::Error(_) => return Err("E_INIT_01".to_string()),
        Value::Str(text) => {
            let mut octets = crate::octets::bytes(text);
            let slot = octets.get_mut(at).ok_or_else(outside)?;
            *slot = match new.bare_ref() {
                Value::Str(v) => crate::octets::bytes(v).first().copied().unwrap_or(0),
                other => block::octet(other)?,
            };
            *text = crate::octets::string(&octets).into();
            return Ok(());
        }
        Value::Block(b) => {
            let octet = block::octet(new.bare_ref())?;
            return b.write(at, &[octet]).map_err(|_| outside());
        }
        _ => {}
    }
    let all = slots(value).ok_or("E_INIT_05")?;
    let slot = all.get_mut(at).ok_or_else(outside)?;
    let source = new.status();
    let new = slot.replaced_by(new).map_err(|forbidden| {
        let number = match forbidden {
            guard::NO_ASSIGN_TO => 6,
            guard::NO_NEW_VALUE => 7,
            guard::NO_NEW_TYPE => 8,
            _ => 9,
        };
        format!("E_INIT_0{number}")
    })?;
    if source & (guard::NO_ASSIGN_FROM | guard::NO_COPY_FROM) != 0 {
        return Err("E_INIT_10".to_string());
    }
    *slot = new;
    Ok(())
}

/// calc's error for an assignment that a status forbids.
fn assign_error(forbidden: u16) -> String {
    let number = match forbidden {
        guard::NO_ASSIGN_TO => 5,
        guard::NO_NEW_VALUE => 7,
        guard::NO_NEW_TYPE => 8,
        _ => 9,
    };
    format!("E_ASSIGN_{number}")
}

/// Its error for `x++` and the like, `number` telling what `x` is.
fn step_error(delta: i8, prefix: bool, number: u8) -> String {
    let when = if prefix { "PRE" } else { "POST" };
    let step = if delta > 0 { "INC" } else { "DEC" };
    format!("E_{when}{step}_{number}")
}

fn slots(value: &mut Value) -> Option<&mut Vec<Value>> {
    match value.bare_mut() {
        Value::Matrix(m) => Some(&mut Rc::make_mut(m).data),
        Value::Object(o) => Some(&mut o.values),
        Value::List(list) => Some(list),
        _ => None,
    }
}

/// Where a scanning function reads from.
enum ScanSource {
    Text(Vec<u8>),
    /// The index of an open file.
    File(usize),
    Terminal,
}

/// Whether this is calc's form of a scanning function. The port's own form,
/// with only a format, gives the values as a list.
fn scans_into_variables(name: &str, args: &[Expr]) -> bool {
    match name {
        "scan" => !args.is_empty(),
        "scanf" => args.len() > 1,
        "strscan" | "fscan" => {
            args.len() > 2 || matches!(args, [_, a] if !matches!(a, Expr::Str(_)))
        }
        "strscanf" | "fscanf" => args.len() > 2,
        _ => false,
    }
}

/// Whether a statement is `local ..`.
fn declares_local(statement: &Expr) -> bool {
    matches!(statement, Expr::Local(_) | Expr::Decl(Scope::Local, _))
}

/// Whether a statement only assigns. As in calc, such a statement prints
/// nothing and its value does not become `.`.
fn is_assignment(expr: &Expr) -> bool {
    match expr {
        Expr::Assign(..)
        | Expr::Step(..)
        | Expr::Store(..)
        | Expr::PlaceStep(..)
        | Expr::Init(..)
        | Expr::MatNew(..)
        | Expr::Decl(..)
        | Expr::ObjDef(..)
        // Nor does a loop.
        | Expr::While(..)
        | Expr::For(..)
        | Expr::CFor(..)
        | Expr::DoWhile(..) => true,
        Expr::Block(items) => items.last().is_some_and(is_assignment),
        Expr::If(_, then, other) => {
            is_assignment(then) && other.as_deref().is_none_or(is_assignment)
        }
        _ => false,
    }
}

impl Interp {
    pub fn new() -> Self {
        Self::default()
    }

    // Get a variable from the current scope or parent scopes
    fn get_var(&self, name: &str) -> Option<Value> {
        self.raw_var(name).map(Value::bare)
    }

    /// The variable with its status.
    fn raw_var(&self, name: &str) -> Option<Value> {
        // Only the current function's locals are visible, not the caller's.
        if let Some(v) = self.scope_stack.last().and_then(|s| s.get(name)) {
            return Some(v.clone());
        }
        if let Some(key) = self.static_key(name) {
            // A `static` not yet initialised is zero.
            let zero = || Value::Number(Num::zero());
            return Some(self.statics.get(&key).cloned().unwrap_or_else(zero));
        }
        // Check global scope; `.` is null until a line leaves a value.
        self.global_vars
            .get(name)
            .cloned()
            .or_else(|| (name == ".").then_some(Value::Null))
            // The port's own: a function's name stands for the function.
            .or_else(|| self.functions.get(name).cloned())
    }

    // Set a variable in the current scope
    fn set_var(&mut self, name: String, value: Value) {
        let local = self
            .scope_stack
            .last()
            .is_some_and(|s| s.contains_key(&name));
        if !local {
            if let Some(key) = self.static_key(&name) {
                self.statics.insert(key, value);
                return;
            }
        }
        let is_global = self.global_vars.contains_key(&name);
        let in_function = self.frames.last().is_some_and(|frame| !frame.apart);
        if let Some(scope) = self
            .scope_stack
            .last_mut()
            .filter(|s| (in_function && !is_global) || s.contains_key(&name))
        {
            scope.insert(name, value);
        } else {
            self.global_vars.insert(name, value);
        }
    }

    /// Assign to a variable as far as its status allows.
    fn assign_var(&mut self, name: &str, value: Value) -> Result<(), String> {
        let old = self.protecting.then(|| self.raw_var(name)).flatten();
        let value = match old {
            Some(old) => old.replaced_by(value).map_err(assign_error)?,
            None => value,
        };
        self.set_var(name.to_string(), value);
        Ok(())
    }

    /// The `static` variable that `name` means in the running call.
    fn static_key(&self, name: &str) -> Option<StaticKey> {
        let frame = self.frames.last()?;
        frame
            .statics
            .contains(name)
            .then(|| (Rc::as_ptr(&frame.body) as usize, name.to_string()))
    }

    /// `static a, b = 1`: in a function the values last between calls and
    /// are initialised once; outside one they hide the globals.
    /// Make what a command with errors declares all the same.
    pub(crate) fn declare_failed(
        &mut self,
        command: crate::calc::syntax::Command,
        names: &mut crate::parser::StaticNames,
    ) {
        for name in command.ended {
            names.reveal(&name);
        }
        for name in command.statics {
            let hidden = names.hide(&name);
            self.global_vars.insert(hidden, Value::Number(Num::zero()));
        }
        for (name, fields) in command.objects {
            // One that is known already stays as it is.
            let _ = self.eval(&Expr::ObjDef(name, fields));
        }
    }

    fn declare_static(&mut self, names: &[(String, Option<Expr>)]) -> Result<(), String> {
        for (name, init) in names {
            let in_function = self.frames.last_mut().map(|frame| {
                frame.statics.insert(name.clone());
            });
            let key = in_function.and_then(|()| self.static_key(name));
            if key.as_ref().is_some_and(|k| self.statics.contains_key(k)) {
                continue;
            }
            let value = match init {
                Some(e) => self.eval(e)?,
                None => Value::Number(Num::zero()),
            };
            match key {
                Some(key) => self.statics.insert(key, value),
                None => self.global_vars.insert(name.clone(), value),
            };
        }
        Ok(())
    }

    /// Remove the named user functions, or all of them when `names` is empty.
    pub(crate) fn undefine_functions(&mut self, names: &[String]) {
        self.functions
            .retain(|name, _| !names.is_empty() && !names.contains(name));
    }

    /// The number of global variables, not counting `.`.
    pub fn variable_count(&self) -> usize {
        self.global_vars
            .keys()
            .filter(|k| *k != "." && !k.contains('\0'))
            .count()
    }

    pub fn eval_str(&mut self, src: &str) -> Result<Value, String> {
        Ok(self.eval_all(src)?.pop().unwrap_or(Value::Null))
    }

    pub fn eval_all(&mut self, src: &str) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        self.run(src, |_, _, value| out.push(value))?;
        Ok(out)
    }

    /// Evaluate each statement, noting whether its value is to be shown.
    fn run(
        &mut self,
        src: &str,
        mut each: impl FnMut(&mut Self, &Expr, Value),
    ) -> Result<(), String> {
        let lines = crate::parser::parse_within(src, &mut self.static_names)?;
        for line in lines {
            // As in calc, `.` changes once a whole line has run.
            if let Some(value) = self.run_statements(&line, &mut each)? {
                self.global_vars.insert(".".to_string(), value);
            }
        }
        Ok(())
    }

    /// Run statements, returning the last value that was shown.
    fn run_statements(
        &mut self,
        stmts: &[Expr],
        mut each: impl FnMut(&mut Self, &Expr, Value),
    ) -> Result<Option<Value>, String> {
        let mut last = None;
        let mut at = 0;
        while let Some(s) = stmts.get(at) {
            // As in calc, a `return` outside a function ends the line.
            if self.run_shown(s, &mut each, &mut last)? {
                break;
            }
            at = self.goto_target(stmts).unwrap_or(at + 1);
        }
        Ok(last)
    }

    /// Run statements as calc's `eval` does, as a function of their own that
    /// sees no locals of its caller. Gives the last value that is not null.
    pub(crate) fn run_apart(&mut self, stmts: Vec<Expr>) -> Result<Value, String> {
        if self.scope_stack.len() >= MAX_CALL_DEPTH {
            return Err("recursion too deep".to_string());
        }
        let stmts = [Expr::Braces(stmts)];
        self.scope_stack.push(HashMap::new());
        self.frames.push(Frame {
            body: Rc::new(Expr::Block(Vec::new())),
            args: Vec::new(),
            referred: HashMap::new(),
            statics: Default::default(),
            apart: true,
        });
        let catching = std::mem::take(&mut self.catching);
        let mut last = None;
        let result = self.run_braces(&stmts, &mut |_, _, _| (), &mut last);
        self.catching = catching;
        self.frames.pop();
        self.scope_stack.pop();
        self.flow = None;
        result.map(|_| last.unwrap_or(Value::Null))
    }

    /// Run a statement whose value is shown, as are those of the statements in
    /// its braces. True if a `return` ended it.
    fn run_shown(
        &mut self,
        s: &Expr,
        each: &mut dyn FnMut(&mut Self, &Expr, Value),
        last: &mut Option<Value>,
    ) -> Result<bool, String> {
        match s {
            Expr::If(condition, then, other) => {
                return match (self.truthy(condition)?, other) {
                    (true, _) => self.run_shown(then, each, last),
                    (false, Some(other)) => self.run_shown(other, each, last),
                    (false, None) => Ok(false),
                };
            }
            Expr::Braces(stmts) => {
                let own = self.scope_stack.is_empty() && stmts.iter().any(declares_local);
                if own {
                    self.scope_stack.push(HashMap::new());
                }
                let result = self.run_braces(stmts, each, last);
                if own {
                    self.scope_stack.pop();
                }
                return result;
            }
            _ => {}
        }
        let value = self.eval(s);
        let (value, ended) = match self.flow.take() {
            Some(Flow::Return(v)) => (value.map(|_| v)?, true),
            flow => {
                self.flow = flow;
                (value?, false)
            }
        };
        // As in calc, `.` is also the matrix or object just made.
        if let (true, Expr::Decl(Scope::Current, vars)) = (self.saving, s) {
            if let Some((name, _)) = vars.last() {
                *last = self.raw_var(name);
            }
        }
        // As in calc, `.` follows assignments too, but not `print`.
        // A call that gives null takes the place of the line's earlier values.
        if self.saving && matches!(value, Value::Null) && matches!(s, Expr::Call(..)) {
            *last = None;
        } else if self.saving && !matches!(value, Value::Null) {
            *last = Some(value.clone());
        }
        // On the command line, what is returned is only kept as `.`.
        if !(ended && self.console) {
            each(self, s, value);
        }
        Ok(ended)
    }

    fn run_braces(
        &mut self,
        stmts: &[Expr],
        each: &mut dyn FnMut(&mut Self, &Expr, Value),
        last: &mut Option<Value>,
    ) -> Result<bool, String> {
        let mut at = 0;
        while let Some(stmt) = stmts.get(at) {
            if self.run_shown(stmt, each, last)? {
                return Ok(true);
            }
            at += 1;
            if self.flow.is_some() {
                let Some(target) = self.goto_target(stmts) else {
                    break;
                };
                at = target;
            }
        }
        Ok(false)
    }

    /// Where a `goto` carries on, if these statements have its label.
    fn goto_target(&mut self, stmts: &[Expr]) -> Option<usize> {
        let Some(Flow::Goto(wanted)) = &self.flow else {
            return None;
        };
        let labelled = |e: &Expr| matches!(e, Expr::Label(l, _) if l == wanted);
        let target = stmts.iter().position(labelled)?;
        self.flow = None;
        Some(target)
    }

    pub fn eval_render(&mut self, src: &str) -> Result<String, String> {
        let src = &crate::octets::source(src);
        self.output.clear();
        self.line_open = false;
        if let Some(text) = self.help_asked(src) {
            return text.map(|text| crate::octets::display(text.trim_end()));
        }
        let mut failed = None;
        self.run(src, |it, stmt, value| {
            if let Err(e) = it.echo(stmt, &value) {
                failed = failed.take().or(Some(e));
            }
        })?;
        if let Some(e) = failed {
            return Err(e);
        }
        let lines: Vec<String> = std::mem::take(&mut self.output)
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        Ok(crate::octets::display(&lines.join("\n")))
    }

    /// Say on the command line that a function changed, as `resource_debug`
    /// asks: its lowest bit for what is typed and the next for files.
    pub(crate) fn announce(&mut self, change: &str) {
        let level = self.debug_levels.get("resource_debug").copied();
        let bit = if self.read_stack.is_empty() { 1 } else { 2 };
        if self.console && level.unwrap_or(3) & bit != 0 {
            self.emit(&format!("{change}\n"));
        }
    }

    /// Add text to the output; a line stays open until a newline.
    pub fn emit(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        for piece in text.split_inclusive('\n') {
            let room = self.output.len() < MAX_OUTPUT_LINES;
            let (body, ends) = match piece.strip_suffix('\n') {
                Some(body) => (body, true),
                None => (piece, false),
            };
            match self.output.last_mut() {
                Some(line) if self.line_open => line.push_str(body),
                _ if room => self.output.push(body.to_string()),
                _ => {}
            }
            self.line_open = !ends;
        }
        if self.console && self.capturing == 0 {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            let mut text = self.output.join("\n");
            self.output.clear();
            if !self.line_open {
                text.push('\n');
            }
            // Nobody is left to tell when the output is closed.
            let _ = out.write_all(&crate::octets::bytes(&text));
            let _ = out.flush();
        }
    }

    /// Run `src` with its output going straight to the terminal.
    pub fn eval_console(&mut self, src: &str) -> Result<(), String> {
        let text = crate::octets::source(src).to_string();
        self.run_source(Source::whole(text, None)).1.map(|_| ())
    }

    /// A line typed at the terminal, without its newline; `None` at the end of
    /// input. Only a session on a terminal has input of its own.
    pub fn read_terminal(&mut self, name: &str, prompt: &str) -> Result<Option<String>, String> {
        if !self.console {
            return Err(format!("{name}: this session has no terminal to read from"));
        }
        self.emit(prompt);
        let line = self.input_line();
        self.line_open = false;
        let line = line.map_err(|e| format!("{name}: read error: {e}"))?;
        Ok(line.map(|line| {
            let line = String::from_utf8_lossy(&line);
            line.trim_end_matches(['\n', '\r']).to_string()
        }))
    }

    /// Write the value of a top-level statement, as calc shows it: a string in
    /// quotes, and nothing for an assignment or null.
    fn echo(&mut self, stmt: &Expr, value: &Value) -> Result<(), String> {
        if is_assignment(stmt) || matches!(value, Value::Null) {
            return Ok(());
        }
        let text = match (stmt, value) {
            // As in calc, writing stops at a NUL.
            (_, Value::Str(text)) => {
                format!("\"{}\"", text.split('\0').next().unwrap_or_default())
            }
            (_, Value::Number(_)) => self.show_from(stmt, value)?,
            (_, Value::File(fd)) => self.file_details(*fd)?,
            _ => self.show(value)?,
        };
        if self.console && builtins::config_number(self, "tab") != 0 {
            self.emit("\t");
        }
        self.emit(&(text + "\n"));
        Ok(())
    }

    /// The global variables, by name.
    pub fn variables(&self) -> impl Iterator<Item = (&String, &Value)> {
        let mut all: Vec<_> = self.global_vars.iter().collect();
        all.retain(|(name, value)| *name != "." && !matches!(value, Value::Function(..)));
        all.sort_by_key(|(name, _)| *name);
        all.into_iter()
            .map(|(name, value)| (name, value.bare_ref()))
    }

    /// The `static` variables of functions, by name.
    pub fn static_variables(&self) -> impl Iterator<Item = (&String, &Value)> {
        let mut all: Vec<_> = self.statics.iter().collect();
        all.sort_by_key(|((_, name), _)| name);
        all.into_iter()
            .map(|((_, name), value)| (name, value.bare_ref()))
    }

    /// The user's functions, by name, and how many arguments they take.
    pub fn functions(&self) -> impl Iterator<Item = (&String, usize)> {
        let mut all: Vec<_> = self
            .functions
            .iter()
            .filter_map(|(name, value)| match value {
                Value::Function(params, _) => Some((name, params.len())),
                _ => None,
            })
            .collect();
        all.sort();
        all.into_iter()
    }

    /// An open file as a statement of its own shows it.
    pub fn file_details(&self, fd: i64) -> Result<String, String> {
        let name = self.file_name(fd);
        let at = usize::try_from(fd - 3).ok();
        let file = at.and_then(|at| Some((self.open_files.get(at)?, self.file_modes.get(at)?)));
        Ok(match (fd, file) {
            (0..=2, _) => {
                let mode = if fd == 0 { "r" } else { "w" };
                match self.stream_position(fd) {
                    Some(at) => format!("FILE {fd} {name} ({mode}, pos {at}) fileno: {fd} "),
                    // As in calc, what has no position has no number either.
                    None => format!("FILE {fd} {name} ({mode})"),
                }
            }
            (_, Some(((path, position), mode))) if !path.is_empty() => {
                let mode = match (mode.append, mode.read, mode.write) {
                    (true, false, _) => "a",
                    (true, true, _) => "a+",
                    (_, true, true) => "r+",
                    (_, true, false) => "r",
                    _ => "w",
                };
                format!("FILE {fd} {name} ({mode}, pos {position}) fileno: {fd}")
            }
            _ => format!("FILE {fd} closed"),
        })
    }

    /// The user function of this name, if one is defined.
    pub fn function(&self, name: &str) -> Option<Value> {
        let is_function = |v: &Value| matches!(v, Value::Function(..));
        // As in calc, a variable does not hide a function of its name.
        self.get_var(name)
            .filter(is_function)
            .or_else(|| self.functions.get(name).cloned())
    }

    /// The text of a value; an object with a `type_print` function prints itself.
    pub fn show(&mut self, value: &Value) -> Result<String, String> {
        if self.protecting {
            let bare = value.clone().stripped();
            return self.show_bare(&bare);
        }
        self.show_bare(value)
    }

    /// The script's own function that prints values of this type: calc looks
    /// for `list_print`, `mat_print` and so on.
    pub(crate) fn printer(&self, value: &Value) -> Option<Value> {
        let name = match value {
            Value::Error(_) => "error_print",
            Value::List(_) => "list_print",
            Value::Matrix(_) => "mat_print",
            Value::File(_) => "file_print",
            Value::Block(b) if b.named.is_none() => "blk_print",
            Value::Block(_) => "nblk_print",
            _ => return None,
        };
        self.function(name)
    }

    /// Whether functions of the script may have a part in printing this.
    pub(crate) fn prints(&self, value: &Value) -> bool {
        let own = |v: &Value| matches!(v, Value::Object(_)) || self.printer(v).is_some();
        own(value)
            || match value {
                Value::List(items) => items.iter().any(own),
                Value::Matrix(m) => m.data.iter().any(own),
                Value::Hash(map) => map.values().any(own),
                _ => false,
            }
    }

    fn show_bare(&mut self, value: &Value) -> Result<String, String> {
        if let Some(text) = self.printed_by_script(value) {
            return text;
        }
        // calc prints the name of a file, or nothing once it is closed.
        if let Value::File(fd) = value {
            return Ok(self.file_name(*fd));
        }
        let mut printed = HashMap::new();
        self.print_elements(value, &mut printed)?;
        if printed.is_empty() {
            return Ok(value.render(&self.cfg));
        }
        let cfg = Config {
            printed,
            ..self.cfg.clone()
        };
        Ok(value.render(&cfg))
    }

    /// The text of the value of `from`, which `octet_print` prints if it is an
    /// octet of a block or a string.
    fn show_from(&mut self, from: &Expr, value: &Value) -> Result<String, String> {
        if let Some(printer) = self.function("octet_print") {
            if self.octet_at(from).is_some() {
                let text = self.printed_by(value, |it| {
                    Some(it.call_value(&printer, std::slice::from_ref(value)))
                });
                return text.unwrap_or_else(|| Ok(String::new()));
            }
        }
        self.show(value)
    }

    /// The text of a value that a function of the script prints, if one does.
    fn printed_by_script(&mut self, value: &Value) -> Option<Result<String, String>> {
        let printer = self.printer(value);
        if printer.is_none() && !matches!(value, Value::Object(_)) {
            return None;
        }
        self.printed_by(value, |it| {
            let given = std::slice::from_ref(value);
            match &printer {
                Some(printer) => Some(it.call_value(printer, given)),
                None => matrix::user_op(it, "print", given),
            }
        })
    }

    /// What `print` writes to the output, as text.
    fn printed_by(
        &mut self,
        value: &Value,
        print: impl FnOnce(&mut Self) -> Option<Result<Value, String>>,
    ) -> Option<Result<String, String>> {
        let before = std::mem::take(&mut self.output);
        let open = std::mem::take(&mut self.line_open);
        self.capturing += 1;
        let result = print(self);
        self.capturing -= 1;
        let printed = std::mem::replace(&mut self.output, before);
        let unfinished = std::mem::replace(&mut self.line_open, open);
        Some(result?.map(|result| match (result, value) {
            // Here an object's function may also return its text.
            (Value::Str(text), Value::Object(_)) if printed.is_empty() => text.into_string(),
            _ if printed.is_empty() || unfinished => printed.join("\n"),
            _ => printed.join("\n") + "\n",
        }))
    }

    /// Have the script print the elements of `value` that it has functions for.
    fn print_elements(
        &mut self,
        value: &Value,
        printed: &mut HashMap<*const Value, String>,
    ) -> Result<(), String> {
        let most = self.cfg.maxprint;
        let elements: Vec<&Value> = match value {
            Value::List(items) => items.iter().take(most).collect(),
            Value::Matrix(m) => m.data.iter().take(most).collect(),
            Value::Hash(map) => map.iter().take(most).map(|(_, value)| value).collect(),
            Value::Object(o) => o.values.iter().collect(),
            _ => return Ok(()),
        };
        for element in elements {
            if let Some(text) = self.printed_by_script(element) {
                printed.insert(element, text?);
            } else if let Value::Object(_) = element {
                self.print_elements(element, printed)?;
            }
        }
        Ok(())
    }

    /// The name of an open file in quotes.
    fn file_name(&self, fd: i64) -> String {
        let name = match fd {
            0 => "(stdin)",
            1 => "(stdout)",
            2 => "(stderr)",
            _ => usize::try_from(fd - 3)
                .ok()
                .and_then(|at| self.open_files.get(at))
                .map_or("", |file| &file.0),
        };
        format!("\"{name}\"")
    }

    /// Call a function value (user-defined) with the given arguments.
    /// Used by builtins like select/forall/modify that take a function argument.
    pub fn call_value(&mut self, func: &Value, args: &[Value]) -> Result<Value, String> {
        match func {
            Value::Function(params, body) => self.apply(params, body, args),
            // As in calc, its name.
            Value::Str(name) => match self.function(name) {
                Some(Value::Function(params, body)) => self.apply(&params, &body, args),
                _ => Err(format!("Function \"{name}\" is undefined")),
            },
            _ => Err("not a function".to_string()),
        }
    }

    /// Call a function, copying back the parameters passed as `` `name ``.
    fn apply_with_references(
        &mut self,
        params: &[String],
        body: &Rc<Expr>,
        given: &[Expr],
        args: &[Value],
    ) -> Result<Value, String> {
        let mut references = Vec::new();
        let names = argument_names(params, given.len());
        for (param, arg) in names.iter().zip(given) {
            // As in calc, so is an octet of a block.
            if matches!(self.octet_at(arg), Some((Value::Block(_), _))) {
                references.push((param.clone(), self.resolve(arg)?, None));
            } else if let Expr::Ref(target) = arg {
                // As in calc, the sign means nothing before another value.
                if !writable(target) {
                    continue;
                }
                references.push((param.clone(), self.resolve(target)?, None));
            }
        }
        let result = self.apply_keeping(params, body, args, &mut references)?;
        for (_, place, value) in references {
            if let Some(value) = value {
                self.put(&place, value)?;
            }
        }
        Ok(result)
    }

    fn apply(
        &mut self,
        params: &[String],
        body: &Rc<Expr>,
        args: &[Value],
    ) -> Result<Value, String> {
        self.apply_keeping(params, body, args, &mut [])
    }

    /// Run a function body in a new scope. As in calc, parameters without an
    /// argument are null, and further arguments are left to `param`.
    fn apply_keeping(
        &mut self,
        params: &[String],
        body: &Rc<Expr>,
        args: &[Value],
        references: &mut [(String, Place, Option<Value>)],
    ) -> Result<Value, String> {
        if self.scope_stack.len() >= MAX_CALL_DEPTH {
            return Err("recursion too deep".to_string());
        }
        let mut referred = HashMap::new();
        for (param, place, _) in references.iter() {
            let mut fixed = place.clone();
            self.fix_root(&mut fixed);
            referred.insert(param.clone(), fixed);
        }
        let names = argument_names(params, args.len());
        let passed = args.iter().cloned().chain(std::iter::repeat(Value::Null));
        let local_scope = names.iter().cloned().zip(passed).collect();
        self.scope_stack.push(local_scope);
        self.frames.push(Frame {
            body: body.clone(),
            args: names[..args.len()].to_vec(),
            referred,
            statics: Default::default(),
            apart: false,
        });
        // A failure inside the function is reported, not captured.
        let catching = std::mem::take(&mut self.catching);
        let result = self.eval_raw(body);
        self.catching = catching;
        if let Some(mut locals) = self.scope_stack.pop() {
            for (param, _, value) in references {
                *value = locals.remove(param.as_str());
            }
        }
        self.frames.pop();
        match self.flow.take() {
            Some(Flow::Return(v)) => result.map(|_| v),
            Some(Flow::Goto(label)) => result.and(Err(format!("goto: no label {label}"))),
            _ => result,
        }
    }

    /// The `scanf` family with variables, as in `fscanf(file, format, a, b)`:
    /// how many were assigned, or null at the end of the input.
    fn scanf_into(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let (source, args) = self.scan_source(name, args)?;
        let [format, targets @ ..] = args else {
            return Err(format!("{name}: missing format"));
        };
        let Value::Str(format) = self.eval(format)? else {
            return Err(match name {
                "scanf" => "E_SCANF".to_string(),
                _ => format!("E_{}_2", name.to_uppercase()),
            });
        };
        let (input, position) = match &source {
            ScanSource::Text(text) => (text.clone(), 0),
            ScanSource::File(slot) => self.rest_of_file(name, *slot)?,
            ScanSource::Terminal => {
                let found = self.scan_typed(name, |input| {
                    let (found, at) = scan::scan(input, 0, format.as_bytes(), targets.len());
                    let content = found.len() == targets.len();
                    (found, at, content)
                })?;
                return match found {
                    None => Ok(Value::Null),
                    Some(found) => self.store_all_scanned(targets, found),
                };
            }
        };
        if position >= input.len() {
            // As in calc, an empty text is not the end of a file.
            return Ok(match source {
                ScanSource::Text(_) => Value::Number(Num::zero()),
                _ => Value::Null,
            });
        }
        let (found, reached) = scan::scan(&input, position, format.as_bytes(), targets.len());
        if let ScanSource::File(slot) = source {
            self.open_files[slot].1 = reached as u64;
        }
        self.store_all_scanned(targets, found)
    }

    /// Store what was scanned and count it.
    fn store_all_scanned(
        &mut self,
        targets: &[Expr],
        found: Vec<Scanned>,
    ) -> Result<Value, String> {
        let count = found.len();
        for (target, value) in targets.iter().zip(found) {
            let value = match value {
                Scanned::Text(bytes) => {
                    Value::Str(String::from_utf8_lossy(&bytes).into_owned().into())
                }
                Scanned::Position(at) => Value::Number(Num::from_integer(at.into())),
                // A failure, such as `1/0`, is stored as an error value.
                Scanned::Number(sum) => self.catching(|it| it.eval_copy(&sum))?,
            };
            self.store_scanned(target, value)?;
        }
        Ok(Value::Number(Num::from_integer(count.into())))
    }

    /// The `scan` family, as in `strscan(text, a, b)`: evaluate fields between
    /// white space, giving their values to the variables, and count them.
    fn scan_into(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let (source, targets) = self.scan_source(name, args)?;
        let (mut input, mut at) = match &source {
            ScanSource::Text(text) => (text.clone(), 0),
            ScanSource::File(slot) => self.rest_of_file(name, *slot)?,
            // As in calc, `scan` reads what is being run, and just one line.
            ScanSource::Terminal if name == "scan" => match self.next_line(name)? {
                Some(line) => (line.into_bytes(), 0),
                None => return Ok(Value::Null),
            },
            ScanSource::Terminal => (Vec::new(), 0),
        };
        let mut count = 0;
        for target in targets {
            let blank = |c: &u8| c.is_ascii_whitespace();
            if matches!(source, ScanSource::Terminal) && name != "scan" {
                let mut begun = false;
                input = self.take_typed(name, |c| match blank(&c) {
                    true if begun => Octet::Before,
                    true => Octet::More,
                    false => {
                        begun = true;
                        Octet::More
                    }
                })?;
                at = 0;
            }
            while input.get(at).is_some_and(blank) {
                at += 1;
            }
            let start = at.min(input.len());
            while at < input.len() && !blank(&input[at]) {
                at += 1;
            }
            if start == at.min(input.len()) {
                break;
            }
            // Before evaluating, as the field may itself use the file.
            if let ScanSource::File(slot) = source {
                self.open_files[slot].1 = at as u64;
            }
            let field = String::from_utf8_lossy(&input[start..at]).into_owned();
            let eval = *self.builtins.get("eval").ok_or("missing builtin")?;
            let value = builtins::call(self, "eval", eval, &[Value::Str(field.into())])
                .or_else(|message| self.raise_or("E_EVAL", &message))?;
            self.store_scanned(target, value)?;
            count += 1;
        }
        Ok(Value::Number(Num::from_integer(count.into())))
    }

    /// What a scanning function reads, and its arguments after that.
    fn scan_source<'a>(
        &mut self,
        name: &str,
        args: &'a [Expr],
    ) -> Result<(ScanSource, &'a [Expr]), String> {
        if name.starts_with("scan") {
            return Ok((ScanSource::Terminal, args));
        }
        let [from, rest @ ..] = args else {
            return Err(format!("{name}: nothing to scan"));
        };
        let site = name.to_uppercase();
        let source = match self.eval(from)? {
            Value::Str(text) if name.starts_with("str") => ScanSource::Text(text.into_bytes()),
            _ if name == "strscan" => return Err("E_STRSCAN".to_string()),
            Value::File(0) if name.starts_with('f') => ScanSource::Terminal,
            Value::File(fd) if name.starts_with('f') => {
                let readable = |&i: &usize| i < self.open_files.len() && self.file_modes[i].read;
                let slot = usize::try_from(fd - 3).ok().filter(readable);
                let missing = if name == "fscan" { 2 } else { 3 };
                ScanSource::File(slot.ok_or_else(|| format!("E_{site}_{missing}"))?)
            }
            _ => return Err(format!("E_{site}_1")),
        };
        Ok((source, rest))
    }

    /// The contents of an open file and the position in it.
    fn rest_of_file(&self, name: &str, slot: usize) -> Result<(Vec<u8>, usize), String> {
        let (path, position) = &self.open_files[slot];
        let mut input = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
        let at = usize::try_from(*position).unwrap_or(usize::MAX);
        let back = self.pushed_back(slot);
        if !back.is_empty() {
            let end = (at + back.len()).min(input.len());
            input.splice(at.min(end)..end, back.iter().copied());
        }
        Ok((input, at))
    }

    /// The octets put back at the place where the file is read next.
    pub fn pushed_back(&self, slot: usize) -> &[u8] {
        match self.pushed.get(&slot) {
            Some((at, back)) if *at == self.open_files[slot].1 => back,
            _ => &[],
        }
    }

    /// Move on in a file by the octets read.
    pub fn advance(&mut self, slot: usize, by: usize) {
        let left = self.pushed_back(slot).get(by..).unwrap_or(&[]).to_vec();
        self.open_files[slot].1 += by as u64;
        self.pushed.remove(&slot);
        if !left.is_empty() {
            self.pushed.insert(slot, (self.open_files[slot].1, left));
        }
    }

    /// Give a scanned value to its argument, if that is a variable.
    fn store_scanned(&mut self, target: &Expr, value: Value) -> Result<(), String> {
        if writable(target) {
            let place = self.resolve(target)?;
            self.store(&place, value)?;
        }
        Ok(())
    }

    /// `quomod(x, y, q, r[, rnd])`: store the quotient and remainder in the
    /// variables `q` and `r`; 1 if the remainder is nonzero.
    fn quomod_into(&mut self, args: &[Expr]) -> Result<Value, String> {
        let [x, y, q, r, rest @ ..] = args else {
            return Err("quomod: expected (x, y, q, r[, rnd])".to_string());
        };
        let (x, y) = (self.eval(x)?, self.eval(y)?);
        let places = match writable(q) && writable(r) {
            true => Some((self.resolve(q)?, self.resolve(r)?)),
            false => None,
        };
        let Some((q, r)) = places.filter(|(q, r)| q != r) else {
            return self.raise_or("E_QUOMOD_1", "quomod: needs two variables");
        };
        let mode = match rest {
            [] => Some(builtins::config_mode(self, "quomod")),
            [rnd] => match self.eval(rnd)? {
                Value::Number(n) if n.is_integer() && !n.is_negative() => {
                    (n.to_integer() & num_bigint::BigInt::from(31)).to_u8()
                }
                _ => None,
            },
            _ => return Err("quomod: too many arguments".to_string()),
        };
        // A variable not set yet counts as null.
        let mut takes = |place: &Place| {
            let old = self.load(place, true).unwrap_or(Value::Null);
            matches!(old, Value::Number(_) | Value::Null)
        };
        let fits = takes(&q) && takes(&r);
        let (Value::Number(x), Value::Number(y), Some(mode), true) = (x, y, mode, fits) else {
            return self.raise_or("E_QUOMOD_2", "quomod: needs numbers");
        };
        if (self.status_at(&q) | self.status_at(&r)) & guard::NO_ASSIGN_TO != 0 {
            return self.raise_or("E_QUOMOD_3", "quomod: a variable is protected");
        }
        // calc rounds the quotient by the same rules as `appr`.
        let (quotient, remainder) = if y.is_zero() {
            (Num::zero(), x)
        } else {
            let quotient = number::appr(&x, &y, mode) / &y;
            let remainder = x - &quotient * &y;
            (quotient, remainder)
        };
        let inexact = !remainder.is_zero();
        self.store(&q, Value::Number(quotient))?;
        self.store(&r, Value::Number(remainder))?;
        Ok(Value::boolean(inexact))
    }

    /// Evaluate a statement inside a block or loop, keeping what it prints.
    fn exec(&mut self, stmt: &Expr) -> Result<Value, String> {
        self.eval_raw(stmt)
    }

    /// Handle `break`/`continue` after a loop body; true means leave the loop.
    fn loop_exit(&mut self) -> bool {
        match self.flow {
            Some(Flow::Continue) => {
                self.flow = None;
                false
            }
            Some(Flow::Break) => {
                self.flow = None;
                true
            }
            Some(Flow::Return(_) | Flow::Goto(_)) => true,
            None => false,
        }
    }

    /// Run from the matching `case`, falling through until a `break`.
    fn switch(&mut self, value: &Expr, cases: &[(Option<Expr>, Vec<Expr>)]) -> Result<(), String> {
        let value = self.eval(value)?;
        let mut start = None;
        for (at, (label, _)) in cases.iter().enumerate() {
            let Some(label) = label else { continue };
            let label = self.eval(label)?;
            let equal = self.binary_values(BinOp::Eq, value.clone(), label)?;
            if is_true(&equal) {
                start = Some(at);
                break;
            }
        }
        let start = start.or_else(|| cases.iter().position(|(label, _)| label.is_none()));
        let Some(start) = start else { return Ok(()) };
        for (_, body) in &cases[start..] {
            for stmt in body {
                self.exec(stmt)?;
                if matches!(self.flow, Some(Flow::Break)) {
                    self.flow = None;
                    return Ok(());
                }
                if self.flow.is_some() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn truthy(&mut self, cond: &Expr) -> Result<bool, String> {
        let value = self.eval(cond)?;
        self.test_value(&value)
    }

    /// Truth of a value, asking `type_test` about an object.
    pub(crate) fn test_value(&mut self, value: &Value) -> Result<bool, String> {
        match value {
            Value::Object(_) => match matrix::user_op(self, "test", std::slice::from_ref(value)) {
                Some(result) => Ok(is_true(&result?)),
                None => Ok(is_true(value)),
            },
            _ => Ok(is_true(value)),
        }
    }

    /// Variable holding `name`, for changing it in place.
    fn var_mut(&mut self, name: &str) -> Option<&mut Value> {
        let local = self
            .scope_stack
            .last()
            .is_some_and(|s| s.contains_key(name));
        if local {
            return self.scope_stack.last_mut()?.get_mut(name);
        }
        if let Some(key) = self.static_key(name) {
            return self.statics.get_mut(&key);
        }
        self.global_vars.get_mut(name)
    }

    fn index_value(&mut self, e: &Expr) -> Result<i64, String> {
        let value = self.eval(e)?;
        match value.as_number() {
            Ok(n) if n.is_integer() => (n.numer().to_i64())
                .ok_or_else(|| "Index out of range for fast indexing".to_string()),
            _ => Err("Fast indexing by non-integer".to_string()),
        }
    }

    /// Split a place into its variable and the steps from there, evaluating the
    /// indices once.
    /// The value of the `at`th argument of the running function, from 1.
    pub(crate) fn argument(&self, at: usize) -> Result<Value, String> {
        let name = self.argument_name(at)?;
        let value = self.scope_stack.last().and_then(|s| s.get(&name));
        value
            .cloned()
            .ok_or_else(|| "param: no such argument".to_string())
    }

    fn argument_name(&self, at: usize) -> Result<String, String> {
        let frame = self.frames.last().ok_or("param: not inside a function")?;
        let name = at.checked_sub(1).and_then(|i| frame.args.get(i));
        name.cloned()
            .ok_or_else(|| "param: no such argument".to_string())
    }

    pub(crate) fn resolve(&mut self, e: &Expr) -> Result<Place, String> {
        let (base, step) = match e {
            // `param(n) = v` stores into that argument.
            Expr::Call(name, args) if name == "param" && args.len() == 1 => {
                let at = self.eval(&args[0])?;
                let at = at.as_number()?.to_integer().to_usize();
                return Ok(Place {
                    root: Root::Current,
                    name: self.argument_name(at.unwrap_or(0))?,
                    path: Vec::new(),
                });
            }
            Expr::Var(name) => {
                return Ok(Place {
                    root: Root::Current,
                    name: name.clone(),
                    path: Vec::new(),
                })
            }
            Expr::Deref(inner) => {
                return match self.eval(inner)? {
                    Value::Pointer(place) => Ok(*place),
                    _ => Err(NOT_A_POINTER.to_string()),
                }
            }
            Expr::Index(base, indices) => {
                let mut values = Vec::new();
                for i in indices {
                    let index = self.eval(i)?;
                    values.push(Atom::from_value(&index)?);
                }
                (base, Access::Index(values))
            }
            Expr::Flat(base, index) => (base, Access::Flat(self.index_value(index)?)),
            Expr::Member(base, name) => {
                let number = self.compiled.number(name);
                (base, Access::Member(name.clone(), number))
            }
            // `x = v` and `a[i] = v` stay assignable.
            Expr::Assign(name, _) => {
                self.eval(e)?;
                return self.resolve(&Expr::Var(name.clone()));
            }
            Expr::Store(place, _, _) => {
                self.eval(e)?;
                return self.resolve(place);
            }
            _ => return Err("not something that can be assigned to".to_string()),
        };
        let mut place = self.resolve(base)?;
        place.path.push(step);
        Ok(place)
    }

    /// Name the variable `place` means here, wherever it is then used.
    fn fix_root(&self, place: &mut Place) {
        if place.root == Root::Current {
            let depth = self.scope_stack.len().checked_sub(1);
            let local = depth.filter(|&d| self.scope_stack[d].contains_key(&place.name));
            place.root = match local {
                Some(d) => Root::Frame(d),
                None => Root::Global,
            };
        }
    }

    /// Whether a place is an octet of a block or string.
    pub(crate) fn is_octet(&mut self, place: &Place) -> bool {
        let mut holder = place.clone();
        holder.path.pop().is_some()
            && matches!(
                self.load(&holder, false),
                Ok(Value::Block(_) | Value::Str(_))
            )
    }

    /// `&x`: the place of `x`, fixed to the variable it names now.
    fn address(&mut self, e: &Expr) -> Result<Value, String> {
        // What is not a variable or in one can be a number or string.
        let itself = match e {
            Expr::Deref(inner) => match self.eval(inner)? {
                Value::Pointer(place) => return Ok(Value::Pointer(place)),
                Value::Literal(address) => return Ok(Value::Literal(address)),
                other => Some(other),
            },
            e if writable(e) => None,
            other => Some(self.eval(other)?),
        };
        if let Some(value) = itself {
            let address = Itself::of(&value).map(Value::Literal);
            return address.ok_or_else(|| "this has no address".to_string());
        }
        let mut place = self.resolve(e)?;
        let referred = self.frames.last().and_then(|f| f.referred.get(&place.name));
        if let Some(target) = referred.filter(|_| place.root == Root::Current) {
            let mut target = target.clone();
            target.path.extend(place.path);
            place = target;
        }
        self.fix_root(&mut place);
        Ok(Value::Pointer(Box::new(place)))
    }

    /// The variable at the start of a place.
    fn root_mut(&mut self, place: &Place) -> Result<&mut Value, String> {
        let name = &place.name;
        let found = match place.root {
            Root::Current => self.var_mut(name),
            Root::Global => self.global_vars.get_mut(name),
            Root::Frame(d) => self.scope_stack.get_mut(d).and_then(|s| s.get_mut(name)),
        };
        found.ok_or_else(|| format!("\"{name}\" is undefined"))
    }

    /// The element or member at a place, for changing it in place. An octet
    /// of a block is not a value; `load` and `store` handle those.
    pub(crate) fn at(&mut self, place: &Place, create: bool) -> Result<&mut Value, String> {
        walk(self.root_mut(place)?, &place.path, create).map(Value::bare_mut)
    }

    /// The value at a place.
    pub(crate) fn load(&mut self, place: &Place, create: bool) -> Result<Value, String> {
        self.load_raw(place, create).map(Value::bare)
    }

    /// The value at a place with its status.
    fn load_raw(&mut self, place: &Place, create: bool) -> Result<Value, String> {
        load(self.root_mut(place)?, &place.path, create)
    }

    /// The status that decides what may be stored at a place: an octet has
    /// that of what it is in.
    fn status_at(&mut self, place: &Place) -> u16 {
        if !self.protecting {
            return 0;
        }
        let mut holder = place.clone();
        if self.is_octet(place) {
            holder.path.pop();
        }
        self.load_raw(&holder, false).map_or(0, |v| v.status())
    }

    /// Assign to a place as far as its status allows.
    pub(crate) fn store(&mut self, place: &Place, value: Value) -> Result<(), String> {
        if !self.protecting {
            return self.put(place, value);
        }
        if self.is_octet(place) {
            let status = self.status_at(place);
            if status & guard::NO_COPY_TO != 0 {
                return Err("E_ASSIGN_1".to_string());
            }
            if value.status() & guard::NO_COPY_FROM != 0 {
                return Err("E_ASSIGN_2".to_string());
            }
            if status & guard::NO_NEW_VALUE != 0 {
                let old = self.load(place, false)?;
                let new = match value.bare_ref() {
                    Value::Str(v) => crate::octets::bytes(v).first().copied().unwrap_or(0),
                    other => block::octet(other)?,
                };
                if old != Value::Number(Num::from_integer(new.into())) {
                    return Err("E_ASSIGN_3".to_string());
                }
            }
            return self.put(place, value);
        }
        // A new element of an association has no status yet.
        let old = self.load_raw(place, false).unwrap_or(Value::Null);
        let value = match old.status() {
            0 => value,
            _ => old.replaced_by(value).map_err(assign_error)?,
        };
        self.put(place, value)
    }

    /// Replace what is at a place, status and all.
    fn put(&mut self, place: &Place, value: Value) -> Result<(), String> {
        if let Some((last, path)) = place.path.split_last() {
            let container = walk(self.root_mut(place)?, path, true)?.bare_mut();
            let value = match container {
                Value::Block(_) | Value::Str(_) => value.bare(),
                _ => value,
            };
            if let Value::Block(b) = container {
                return b.write(
                    octet_index(last, Shape::Block, b.capacity())?,
                    &[block::octet(&value)?],
                );
            }
            if let Value::Str(s) = container {
                // A string stores its first octet; a number its low one.
                let octet = match &value {
                    Value::Str(v) => crate::octets::bytes(v).first().copied().unwrap_or(0),
                    other => block::octet(other)?,
                };
                let mut out = crate::octets::bytes(s);
                let at = octet_index(last, Shape::Text, out.len())?;
                out[at] = octet;
                *s = crate::octets::string(&out).into();
                return Ok(());
            }
            *walk(container, std::slice::from_ref(last), true)? = value;
        } else {
            match place.root {
                Root::Current => self.set_var(place.name.clone(), value),
                _ => *self.root_mut(place)? = value,
            }
        }
        Ok(())
    }

    /// Read `a[i]`, `a[[n]]` or `p.x`.
    fn element(&mut self, e: &Expr) -> Result<Value, String> {
        if is_place(e) {
            match self.resolve(e) {
                Ok(place) => return absent_is_null(self.load_raw(&place, false)),
                // `(*A).x` where `A` is the object itself.
                Err(message) if message == NOT_A_POINTER => {}
                Err(message) => return Err(message),
            }
        }
        // An element of a temporary value, as in `f()[0]`.
        let (base, rest): (&Expr, Expr) = match e {
            Expr::Index(base, i) => (
                base,
                Expr::Index(Box::new(Expr::Var(String::new())), i.clone()),
            ),
            Expr::Flat(base, i) => (
                base,
                Expr::Flat(Box::new(Expr::Var(String::new())), i.clone()),
            ),
            Expr::Member(base, m) => (
                base,
                Expr::Member(Box::new(Expr::Var(String::new())), m.clone()),
            ),
            _ => return Err("not an element".to_string()),
        };
        let mut value = self.eval(base)?;
        let path = self.resolve(&rest)?.path;
        absent_is_null(load(&mut value, &path, false))
    }

    /// `value` with successive elements replaced by the initialiser's items.
    /// `{..}` over `value`. As in calc, the elements are stored one at a time,
    /// so a later one can read what an earlier one set in `into`.
    fn initialise(
        &mut self,
        mut value: Value,
        items: &[Option<Expr>],
        into: Option<&Place>,
    ) -> Result<Value, String> {
        // Constants cannot see the variable, so need no storing on the way.
        let constant = |item: &Option<Expr>| matches!(item, None | Some(Expr::Number(_)));
        let into = into.filter(|_| !items.iter().all(constant));
        let fixed = value.status() & guard::NO_COPY_TO != 0;
        for (at, item) in items.iter().enumerate() {
            let Some(item) = item else { continue };
            // As in calc, every item is worked out, and one that cannot be
            // stored only counts as an error.
            let new = match item {
                Expr::InitList(inner) => {
                    match slots(&mut value).and_then(|all| all.get_mut(at)) {
                        Some(slot) if !fixed => {
                            let old = std::mem::replace(slot, Value::Null);
                            let new = self.initialise(old, inner, None)?;
                            if let Some(slot) = slots(&mut value).and_then(|a| a.get_mut(at)) {
                                *slot = new;
                            }
                        }
                        _ => self.note("E_INIT_03")?,
                    }
                    continue;
                }
                other => self.eval_copy(other)?,
            };
            if let Err(error) = set_item(&mut value, at, new) {
                self.note(&error)?;
                continue;
            }
            if let Some(place) = into {
                self.put(place, value.clone())?;
            }
        }
        Ok(value)
    }

    /// A new matrix from `mat[..][..]`, every number in it zero.
    fn new_matrix(&mut self, levels: &[Vec<(Expr, Option<Expr>)>]) -> Result<Value, String> {
        let mut shapes = Vec::new();
        let mut total = 1usize;
        for ranges in levels {
            if ranges.len() > matrix::MAX_DIMENSIONS {
                return Err("too many matrix dimensions".to_string());
            }
            let mut dims = Vec::new();
            for (low, high) in ranges {
                let low = self.index_value(low)?;
                let (low, high) = match high {
                    Some(high) => {
                        let high = self.index_value(high)?;
                        (low.min(high), low.max(high))
                    }
                    // As in calc, the bounds are 0 and n - 1 in order, so
                    // that `mat a[0]` has the elements -1 and 0.
                    None => (0.min(low.saturating_sub(1)), 0.max(low.saturating_sub(1))),
                };
                let size = high
                    .checked_sub(low)
                    .and_then(|s| usize::try_from(s).ok())
                    .and_then(|s| s.checked_add(1));
                total = size
                    .and_then(|s| total.checked_mul(s))
                    .filter(|&t| t <= matrix::MAX_ELEMENTS)
                    .ok_or("matrix too large")?;
                dims.push((low, high));
            }
            shapes.push(dims);
        }
        let mut value = Value::Number(Num::zero());
        for dims in shapes.into_iter().rev() {
            let size = dims.iter().map(|&(l, h)| (h - l + 1) as usize).product();
            value = Value::Matrix(Rc::new(Matrix {
                dims,
                data: vec![value; size],
            }));
        }
        Ok(value)
    }

    fn new_object(&mut self, kind: &str) -> Result<Value, String> {
        let kind = self
            .obj_types
            .get(kind)
            .cloned()
            .ok_or_else(|| format!("undefined object type: {kind}"))?;
        let values = vec![Value::Number(Num::zero()); kind.fields.len()];
        Ok(Value::Object(Box::new(Object { kind, values })))
    }

    /// Find the file `read name` means: as given or with `.cal`, beside the
    /// file being read, in the current directory, then along `CALCPATH`.
    /// The directories `read` searches.
    pub(crate) fn calcpath() -> String {
        std::env::var("CALCPATH").unwrap_or_else(|_| DEFAULT_CALCPATH.to_string())
    }

    /// Take what is evaluated from here on as read from a file, for
    /// `inputlevel`.
    pub fn begin_file(&mut self) {
        self.read_stack.push(PathBuf::new());
    }

    /// How many files and `eval` strings are being read.
    pub(crate) fn input_level(&self) -> usize {
        self.read_stack.len() + self.evaluating
    }

    /// What `begin_file` began has ended.
    pub fn end_file(&mut self) {
        self.read_stack.pop();
    }

    /// The file that `name` means, and how calc would write its path.
    pub(crate) fn find_file(&self, name: &str) -> Option<(PathBuf, String)> {
        let path_of = |text: &str| match text.strip_prefix("~/") {
            Some(rest) => PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(rest),
            None => PathBuf::from(text),
        };
        let direct = matches!(name, "." | "..")
            || ["/", "~", "./", "../"].iter().any(|s| name.starts_with(s));
        let calcpath = Self::calcpath();
        let mut dirs: Vec<String> = match direct {
            true => vec![String::new()],
            false => calcpath.split(':').map(String::from).collect(),
        };
        if !direct {
            // The port's own: beside the file being read, and right here.
            let beside = self.read_stack.last().map(|dir| dir.display().to_string());
            dirs.extend(beside.filter(|dir| !dir.is_empty()));
            dirs.push(".".to_string());
        }
        for dir in dirs {
            let slash = if dir.is_empty() { "" } else { "/" };
            for ending in ["", ".cal"] {
                let shown = format!("{dir}{slash}{name}{ending}");
                let path = path_of(&shown);
                if path.is_file() {
                    return path.canonicalize().ok().map(|path| (path, shown));
                }
            }
        }
        None
    }

    pub(crate) fn read_file(&mut self, name: &str, once: bool) -> Result<(), String> {
        if !self.allowed.read {
            return Err(self.placed("read command disallowed by -m mode\n"));
        }
        let (path, shown) = self
            .find_file(name)
            .ok_or_else(|| self.placed(&format!("Cannot open \"{name}\"")))?;
        if !self.read_done.insert(path.clone()) && once {
            return Ok(());
        }
        if self.read_stack.len() >= MAX_READ_DEPTH {
            return Err(self.placed("Maximum input depth reached"));
        }
        let fail = |e: String| format!("read {name}: {e}");
        let source = std::fs::read(&path).map_err(|e| fail(e.to_string()))?;
        let source = crate::octets::string(&source);
        self.read_stack
            .push(path.parent().map(PathBuf::from).unwrap_or_default());
        let result = match self.console {
            true => self.run_named(source.to_string(), shown),
            false => self.run_lines(&source).map_err(|e| match self.halted {
                Some(_) => e,
                None => fail(e),
            }),
        };
        self.read_stack.pop();
        // `quit` ends the file it is in, and no more.
        if result.is_err() && self.halted == Some(Halt::Input) {
            self.halted = None;
            return Ok(());
        }
        result
    }

    /// Run a file outside the command line. It runs up to what is wrong in it,
    /// and past that if errors do not end the program.
    fn run_lines(&mut self, source: &str) -> Result<(), String> {
        // The file's `static` names are its own.
        let mut names = Default::default();
        if !self.goes_on() {
            if let Ok(lines) = crate::parser::parse_within(source, &mut names) {
                return self.run_file_lines(&lines);
            }
            names = Default::default();
        }
        let mut pending = String::new();
        let mut rest = source.split_inclusive('\n').peekable();
        while let Some(line) = rest.next() {
            pending.push_str(line);
            if rest.peek().is_some() && crate::lexer::unfinished(&pending) {
                continue;
            }
            let result = crate::parser::parse_within(&pending, &mut names)
                .and_then(|lines| self.run_file_lines(&lines));
            pending.clear();
            match result {
                Err(_) if self.halted.is_none() && self.goes_on() => {}
                other => other?,
            }
        }
        Ok(())
    }

    /// Run statements of a file, line by line.
    pub(crate) fn run_file_lines(&mut self, lines: &[Vec<Expr>]) -> Result<(), String> {
        for line in lines {
            let mut failed = None;
            let ran = self.run_statements(line, |it, stmt, value| {
                if let Err(e) = it.echo(stmt, &value) {
                    failed = failed.take().or(Some(e));
                }
            });
            match ran {
                // As in calc, `.` changes with each line of a file too.
                Ok(Some(value)) => {
                    self.global_vars.insert(".".to_string(), value);
                }
                Ok(None) => {}
                // `quit` in a function ends the line that called it.
                Err(_) if self.halted == Some(Halt::Line) => self.halted = None,
                Err(e) => return Err(e),
            }
            if let Some(e) = failed {
                return Err(e);
            }
        }
        Ok(())
    }

    /// The one number or string that stands for all constants of this value.
    fn constant(&mut self, value: Value) -> Value {
        // Scripts that make up code as they run must not fill the memory.
        if self.literals.len() + self.numbers.len() + self.texts.len() > 100_000 {
            self.literals.clear();
            self.numbers.clear();
            self.texts.clear();
        }
        match value {
            Value::Number(n) if n.is_zero() => Value::Number(Num::zero()),
            Value::Number(n) if n.is_one() => Value::Number(Num::one()),
            Value::Number(n) => Value::Number(match self.numbers.get(&n) {
                Some(known) => known.clone(),
                None => {
                    self.numbers.insert(n.clone());
                    n
                }
            }),
            Value::Str(text) => Value::Str(match self.texts.get(&text) {
                Some(known) => known.clone(),
                None => {
                    self.texts.insert(text.clone());
                    text
                }
            }),
            other => other,
        }
    }

    /// Make every `static` variable of functions null.
    pub fn free_statics(&mut self) {
        self.statics.values_mut().for_each(|v| *v = Value::Null);
        // Those declared outside functions are globals under a hidden name.
        for (name, value) in &mut self.global_vars {
            if name.contains('\0') {
                *value = Value::Null;
            }
        }
    }

    /// `x = v` of an object whose type has a `_assign` function calls that,
    /// which stores what it will into `x`.
    fn assign_object(&mut self, name: &str, value: &Value) -> Option<Result<Value, String>> {
        let Some(Value::Object(object)) = self.get_var(name) else {
            return None;
        };
        let function = self.function(&format!("{}_assign", object.kind.name))?;
        let Value::Function(params, body) = function else {
            return None;
        };
        let target = Expr::Ref(Box::new(Expr::Var(name.to_string())));
        let given = [target, Expr::Number("0".to_string())];
        let args = [Value::Object(object), value.clone()];
        let result = self.apply_with_references(&params, &body, &given, &args);
        Some(result.map(|_| self.get_var(name).unwrap_or(Value::Null)))
    }

    /// The list in `x = {..}`, which reads and fills `x` itself.
    fn own_initialiser<'a>(&self, name: &str, rhs: &'a Expr) -> Option<&'a [Option<Expr>]> {
        match rhs {
            Expr::Init(base, items) if matches!(&**base, Expr::Var(n) if n == name) => {
                match &**items {
                    Expr::InitList(items) => Some(items),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        self.eval_raw(e).map(Value::bare)
    }

    /// The value as a variable or argument gets it, status and all.
    fn eval_copy(&mut self, e: &Expr) -> Result<Value, String> {
        let value = self.eval_raw(e)?;
        Ok(match value.bare_ref() {
            Value::Hash(_) if writable(e) => {
                let status = value.status();
                match value.bare() {
                    Value::Hash(map) => Value::Hash(map.copied()).guarded(status),
                    other => other,
                }
            }
            _ => value,
        })
    }

    /// The value with the status it is stored with, for where it is copied.
    fn eval_raw(&mut self, e: &Expr) -> Result<Value, String> {
        match e {
            Expr::Number(s) => {
                if let Some(known) = self.literals.get(s) {
                    return Ok(known.clone());
                }
                let value = self.constant(literal_value(s)?);
                self.literals.insert(s.clone(), value.clone());
                Ok(value)
            }
            Expr::Str(s) => {
                if let Some(known) = self.texts.get(s.as_str()) {
                    return Ok(Value::Str(known.clone()));
                }
                Ok(self.constant(Value::text(s.as_str())))
            }
            Expr::Var(name) => self
                .raw_var(name)
                .ok_or_else(|| format!("\"{name}\" is undefined")),
            Expr::Assign(name, rhs) => {
                if let Some(items) = self.own_initialiser(name, rhs) {
                    // `x = {..}` fills `x` as it goes.
                    let place = self.resolve(&Expr::Var(name.clone()))?;
                    let old = self.load_raw(&place, true)?;
                    let new = self.catching(|it| it.initialise(old, items, Some(&place)))?;
                    self.set_var(name.clone(), new.clone());
                    return Ok(new);
                }
                let v = self.catching(|it| it.eval_copy(rhs))?;
                if let Some(result) = self.assign_object(name, v.bare_ref()) {
                    return result;
                }
                if v.status() & guard::NO_ASSIGN_FROM != 0 && writable(rhs) {
                    if self.raw_var(name).is_none() {
                        // calc makes the variable before it assigns.
                        self.set_var(name.clone(), Value::Number(Num::zero()));
                    }
                    return self.raise_or("E_ASSIGN_6", "the value is protected");
                }
                if !self.protecting {
                    self.set_var(name.clone(), v.clone());
                    return Ok(v);
                }
                match self.assign_var(name, v) {
                    Ok(()) => Ok(self.raw_var(name).unwrap_or(Value::Null)),
                    Err(error) => self.raise_or(&error, "the variable is protected"),
                }
            }
            // `~B[i]` is the character with those bits.
            Expr::Unary(UnOp::BitNot, inner) if self.octet_at(inner).is_some() => {
                let byte = block::octet(&self.eval(inner)?)?;
                Ok(Value::Str(crate::octets::string(&[!byte]).into()))
            }
            Expr::Unary(op, inner) => {
                let v = self.eval(inner)?;
                let value = self.unary_value(*op, v)?;
                Ok(match is_constant(e) {
                    true => self.constant(value),
                    false => value,
                })
            }
            Expr::Index(..) | Expr::Flat(..) | Expr::Member(..) => self.element(e),
            Expr::Store(place, op, rhs) => {
                // As in calc, `*m = {..}` of what is not a pointer fills a copy.
                if let (Expr::Deref(inner), Expr::InitList(items)) = (&**place, &**rhs) {
                    let value = self.eval(inner)?;
                    if !matches!(value, Value::Pointer(_)) {
                        return self.initialise(value, items, None);
                    }
                }
                let place = match self.resolve(place) {
                    Err(e) if e == NOT_A_POINTER => return self.raise_or("E_ASSIGN_4", &e),
                    found => found?,
                };
                // The right side is worked out before the old value is read.
                let mut new = match &**rhs {
                    Expr::InitList(items) => {
                        let old = self.load_raw(&place, true)?;
                        let new = self.initialise(old, items, Some(&place))?;
                        self.put(&place, new.clone())?;
                        return Ok(new);
                    }
                    other => self.eval_copy(other)?,
                };
                if new.status() & guard::NO_ASSIGN_FROM != 0 && writable(rhs) {
                    return self.raise_or("E_ASSIGN_6", "the value is protected");
                }
                let old = self.load(&place, true)?;
                if let Some(op) = op {
                    new = self.binary_values(*op, old, new)?;
                }
                if let Err(error) = self.store(&place, new.clone()) {
                    return match error.starts_with("E_") {
                        true => self.raise_or(&error, "the element is protected"),
                        false => Err(error),
                    };
                }
                Ok(new)
            }
            Expr::PlaceStep(place, delta, prefix) => {
                let place = match self.resolve(place) {
                    Err(e) if e == NOT_A_POINTER => {
                        let error = step_error(*delta, *prefix, 2);
                        return self.raise_or(&error, &e);
                    }
                    found => found?,
                };
                let status = self.status_at(&place);
                let octet = status != 0 && self.is_octet(&place);
                let also = if octet {
                    guard::NO_COPY_TO
                } else {
                    guard::NO_ASSIGN_TO
                };
                if status & (guard::NO_NEW_VALUE | also) != 0 {
                    let error = step_error(*delta, *prefix, if octet { 1 } else { 3 });
                    return self.raise_or(&error, "the element is protected");
                }
                let old = self.load(&place, true)?;
                let new = self.step_value(old.clone(), *delta)?;
                self.store(&place, new.clone())?;
                Ok(if *prefix { new } else { old })
            }
            Expr::InitList(_) => Err("{..} is only allowed after =".to_string()),
            Expr::Init(base, items) => {
                let Expr::InitList(items) = &**items else {
                    return Err("expected an initialiser".to_string());
                };
                // `mat[] = {..}` takes its size from the list.
                let value = match &**base {
                    Expr::MatNew(levels) if matches!(&levels[..], [ranges] if ranges.is_empty()) => {
                        let zero = Value::Number(Num::zero());
                        let data = vec![zero; items.len().max(1)];
                        Value::Matrix(Rc::new(Matrix::vector(data)))
                    }
                    other => self.eval(other)?,
                };
                self.initialise(value, items, None)
            }
            Expr::MatNew(levels) => self.new_matrix(levels),
            Expr::ObjNew(kind) => self.new_object(kind),
            Expr::ObjDef(name, fields) => {
                match self.obj_types.get(name) {
                    Some(old) if old.fields != *fields => {
                        return Err(format!("object type {name} is already defined"));
                    }
                    Some(_) => {}
                    None => {
                        let index = self.obj_types.get(name).map(|kind| kind.index);
                        let kind = ObjType {
                            index: index.unwrap_or(self.obj_types.len()),
                            name: name.clone(),
                            fields: fields.clone(),
                        };
                        self.obj_types.insert(name.clone(), Rc::new(kind));
                        for field in fields {
                            self.compiled.number(field);
                        }
                    }
                }
                Ok(Value::Null)
            }
            Expr::Decl(scope, vars) => {
                for (name, init) in vars {
                    let value = self.eval(init)?;
                    match (scope, self.scope_stack.last_mut()) {
                        (Scope::Current, _) => self.set_var(name.clone(), value),
                        (Scope::Local, Some(locals)) => {
                            locals.insert(name.clone(), value);
                        }
                        _ => {
                            self.global_vars.insert(name.clone(), value);
                        }
                    }
                }
                // `x = mat A[2]` has the use of `A`.
                Ok(match (scope, vars.last()) {
                    (Scope::Current, Some((name, _))) => self.get_var(name).unwrap_or(Value::Null),
                    _ => Value::Null,
                })
            }
            Expr::Read(file, once) => {
                let Value::Str(name) = self.eval(file)? else {
                    return Err("read: expected a file name".to_string());
                };
                self.read_file(&name, *once)?;
                Ok(Value::Null)
            }
            Expr::Binary(op, l, r) if matches!(op, BinOp::Eq | BinOp::Ne) => {
                self.catching(|it| it.eval_binary(*op, l, r))
            }
            Expr::Binary(op, l, r) => {
                let value = self.eval_binary(*op, l, r)?;
                Ok(match matches!(value, Value::Number(_)) && is_constant(e) {
                    true => self.constant(value),
                    false => value,
                })
            }
            Expr::Compound(op, l, r) => {
                let rv = self.eval(r)?;
                let lv = self.eval(l)?;
                self.combine(*op, (l, lv), (r, rv))
            }
            Expr::Call(name, args)
                if name == "quomod" && args.len() >= 4 && self.function(name).is_none() =>
            {
                self.quomod_into(args)
            }
            Expr::Call(name, args) if name == "protect" && (1..=3).contains(&args.len()) => {
                self.protect(args)
            }
            Expr::Call(name, args) if name == "modify" && args.len() == 2 => {
                match self.eval_raw(&args[1])? {
                    // The port's own: a function value gives a new list.
                    function @ Value::Function(..) => {
                        let list = self.eval(&args[0])?;
                        let modify = self.builtins["modify"];
                        builtins::call(self, name, modify, &[list, function])
                    }
                    other => self.modify(args, other.bare()),
                }
            }
            // `free(a, b)` frees the values of variables.
            Expr::Call(name, args)
                if name == "free" && !args.is_empty() && args.iter().all(writable) =>
            {
                for target in args {
                    let place = self.resolve(target)?;
                    self.put(&place, Value::Null)?;
                }
                Ok(Value::Null)
            }
            // An octet of a block or string is not hashed as a number.
            Expr::Call(name, args)
                if matches!(name.as_str(), "hash" | "sha1")
                    && args.iter().any(|a| matches!(a, Expr::Index(..)))
                    && self.function(name).is_none() =>
            {
                self.hash_places(name, args)
            }
            // `strcpy` and `strncpy` change the string they copy into.
            Expr::Call(name, args)
                if matches!(name.as_str(), "strcpy" | "strncpy")
                    && args.first().is_some_and(writable) =>
            {
                let values = args
                    .iter()
                    .map(|a| self.eval(a))
                    .collect::<Result<Vec<_>, _>>()?;
                let copy = *self
                    .builtins
                    .get(name)
                    .ok_or_else(|| format!("Function \"{name}\" is undefined"))?;
                let result = match builtins::call(self, name, copy, &values) {
                    Ok(result) => result,
                    Err(message) => {
                        return self.failure(&name.to_uppercase(), &values, message);
                    }
                };
                let place = self.resolve(&args[0])?;
                self.store(&place, result.clone())?;
                Ok(result)
            }
            Expr::Call(name, args)
                if scans_into_variables(name, args) && self.function(name).is_none() =>
            {
                let scanned = match name.ends_with('f') {
                    true => self.scanf_into(name, args),
                    false => self.scan_into(name, args),
                };
                scanned.or_else(|message| match errors::code(&message) {
                    Some(_) => self.raise_or(&message, &message),
                    None => Err(message),
                })
            }
            // `d2dms(x, d, m, s[, rnd])` and relatives store the parts.
            Expr::Call(name, args)
                if builtins::split_shape(name).is_some_and(|(_, parts)| {
                    args.len() > parts && self.function(name).is_none()
                }) =>
            {
                self.split_into(name, args)
            }
            // calc's list functions change the list variable they are given.
            Expr::Call(name, args)
                if list_change(name, args.len())
                    && args.first().is_some_and(writable)
                    && self.function(name).is_none()
                    && matches!(self.eval(&args[0])?, Value::List(_)) =>
            {
                self.change_list(name, args)
            }
            // `copy(src, dst, ...)` changes a `dst` that is a variable.
            Expr::Call(name, args)
                if name == "copy" && matches!(args.len(), 2..=5) && writable(&args[1]) =>
            {
                self.change_in_place(name, args, 1)
            }
            // `setbit(s, n[, v])` changes a string.
            Expr::Call(name, args)
                if name == "setbit"
                    && matches!(args.len(), 2 | 3)
                    && writable(&args[0])
                    && matches!(self.eval(&args[0])?, Value::Str(_)) =>
            {
                self.change_in_place(name, args, 0)
            }
            // So do `blkcpy(dst, src, ...)` and `poke(dst, ...)`.
            Expr::Call(name, args)
                if matches!(name.as_str(), "blkcpy" | "poke")
                    && args.len() >= 2
                    && writable(&args[0]) =>
            {
                self.change_in_place(name, args, 0)
            }
            Expr::Call(name, args)
                if name == "swap" && args.len() == 2 && args.iter().all(writable) =>
            {
                self.swap_places(args)
            }
            Expr::AddrOf(target) => self.address(target),
            Expr::Deref(inner) => match self.eval(inner)? {
                Value::Pointer(place) => self.load_raw(&place, false),
                Value::Literal(address) => Ok(address.value()),
                // As in calc since 2.15.1.1, only a variable stands for itself.
                Value::Number(_) if !is_place(inner) && !matches!(**inner, Expr::Var(_)) => {
                    Err("E_INVALID_DEREF".to_string())
                }
                other => Ok(other),
            },
            // `matfill(m, x[, diagonal])` changes the matrix it is given.
            Expr::Call(name, args)
                if name == "matfill"
                    && matches!(args.len(), 2 | 3)
                    && writable(&args[0])
                    && matches!(self.eval(&args[0])?, Value::Matrix(_)) =>
            {
                self.matfill_into(args)
            }
            Expr::Call(name, args) => {
                // These look at error values, so they capture them.
                let inspects = matches!(name.as_str(), "iserror" | "errsym" | "strerror" | "errno");
                // Only a function of the user's gets copies.
                let copies = name == "list" || self.function(name).is_some();
                let eval_args = |it: &mut Self| {
                    args.iter()
                        .map(|a| {
                            if copies {
                                it.eval_copy(a)
                            } else {
                                it.eval_raw(a)
                            }
                        })
                        .collect::<Result<Vec<Value>, String>>()
                };
                let argv = match inspects {
                    true => self.catching(eval_args)?,
                    false => eval_args(self)?,
                };
                let mut argv = argv;
                // Check if it's a user-defined function first
                if let Some(Value::Function(params, body)) = self.function(name) {
                    return self.apply_with_references(&params, &body, args, &argv);
                }
                // Otherwise look for builtin
                let Some(f) = self.builtins.get(name).copied() else {
                    return Err(format!("Function \"{name}\" is undefined"));
                };
                if let Some(value) = self.octet_call(name, args, &mut argv) {
                    return Ok(value);
                }
                builtins::call(self, name, f, &argv).or_else(|message| {
                    if self.wants_errors() && !message.starts_with("E_") {
                        let defined = |f: &str| self.function(f).is_some();
                        if let Some(text) = arguments::explain(name, &argv, defined) {
                            return Err(text);
                        }
                    }
                    // A variable that holds something else, not no variable.
                    if message == "E_MATFILL_1" && args.first().is_some_and(writable) {
                        return self.raise_or("E_MATFILL_2", &message);
                    }
                    self.failure(&name.to_uppercase(), &argv, message)
                })
            }
            Expr::Define(name, params, body) => {
                let func = Value::Function(params.clone(), std::rc::Rc::new((**body).clone()));
                let change = match self.function(name) {
                    Some(_) => "redefined",
                    None => "defined",
                };
                self.functions.insert(name.clone(), func);
                // As in calc, `global g` in the body makes `g` known at once.
                for global in crate::parser::globals_in(body) {
                    let zero = || Value::Number(Num::zero());
                    self.global_vars.entry(global).or_insert_with(zero);
                }
                self.announce(&format!("{name}({}) {change}", params.join(",")));
                Ok(Value::Null)
            }
            Expr::If(cond, then_b, else_b) => {
                if self.truthy(cond)? {
                    self.exec(then_b)
                } else if let Some(else_branch) = else_b {
                    self.exec(else_branch)
                } else {
                    Ok(Value::Null)
                }
            }
            Expr::While(cond, body) => {
                let mut result = Value::Null;
                while self.truthy(cond)? {
                    result = self.exec(body)?;
                    if self.loop_exit() {
                        break;
                    }
                }
                Ok(result)
            }
            Expr::DoWhile(body, cond) => {
                loop {
                    self.exec(body)?;
                    if self.loop_exit() || !self.truthy(cond)? {
                        break;
                    }
                }
                Ok(Value::Null)
            }
            Expr::Switch(value, cases) => {
                self.switch(value, cases)?;
                Ok(Value::Null)
            }
            Expr::Quit(message, abort) => {
                let text = match message {
                    Some(e) => match self.eval(e)? {
                        Value::Str(text) => text,
                        other => self.show(&other)?.into(),
                    },
                    None => String::new().into(),
                };
                self.halted = Some(match (abort, self.frames.is_empty()) {
                    (true, _) => Halt::Everything,
                    (false, true) => Halt::Input,
                    (false, false) => Halt::Line,
                });
                if self.console && !text.is_empty() {
                    self.line_open = false;
                    self.emit(&format!("{text}\n"));
                }
                Err(match text.is_empty() {
                    true => "quit".to_string(),
                    false => text.into_string(),
                })
            }
            Expr::For(var, start, end, body) => {
                let start_val = self.eval(start)?;
                let end_val = self.eval(end)?;
                let mut current = start_val.as_number()?.clone();
                let end_num = end_val.as_number()?.clone();

                let mut result = Value::Null;
                let one = Num::from_integer(num_bigint::BigInt::from(1));

                while current <= end_num {
                    self.set_var(var.clone(), Value::Number(current.clone()));
                    result = self.exec(body)?;
                    if self.loop_exit() {
                        break;
                    }
                    current = &current + &one;
                }
                Ok(result)
            }
            Expr::CFor(init, cond, step, body) => {
                self.eval(init)?;
                while self.truthy(cond)? {
                    self.exec(body)?;
                    if self.loop_exit() {
                        break;
                    }
                    self.eval(step)?;
                }
                Ok(Value::Null)
            }
            // `{ local i; .. }` outside functions has variables of its own.
            Expr::Block(stmts) | Expr::Braces(stmts)
                if self.scope_stack.is_empty() && stmts.iter().any(declares_local) =>
            {
                self.scope_stack.push(HashMap::new());
                let result = self.eval_raw(e);
                self.scope_stack.pop();
                result
            }
            Expr::Block(stmts) | Expr::Braces(stmts) => {
                let mut result = Value::Null;
                let mut at = 0;
                while let Some(stmt) = stmts.get(at) {
                    result = self.exec(stmt)?;
                    at += 1;
                    if self.flow.is_none() {
                        continue;
                    }
                    let Some(target) = self.goto_target(stmts) else {
                        break;
                    };
                    at = target;
                }
                Ok(result)
            }
            Expr::Goto(label) => {
                self.flow = Some(Flow::Goto(label.clone()));
                Ok(Value::Null)
            }
            Expr::Label(_, statement) => self.exec(statement),
            Expr::WriteGlobals(file) => {
                if !self.allowed.write {
                    return Err("write: not allowed by -m".to_string());
                }
                let mut text = String::new();
                for (name, value) in self.variables() {
                    let kept =
                        matches!(value, Value::Number(_) | Value::Complex(..) | Value::Str(_));
                    // Not a file's own `static`, whose name holds a NUL.
                    if kept && !name.contains('\0') {
                        let value = crate::value::source_text(value, &self.cfg);
                        text.push_str(&format!("{name} = {value};\n"));
                    }
                }
                std::fs::write(file, crate::octets::bytes(&text))
                    .map_err(|e| format!("write: {file}: {e}"))?;
                Ok(Value::Null)
            }
            Expr::ChangeDir(to) => {
                let home =
                    || std::env::var("HOME").map_err(|_| "cd: no home directory".to_string());
                let to = to.clone().map_or_else(home, Ok)?;
                match std::env::set_current_dir(&to) {
                    // calc only says so.
                    Err(e) if self.console => {
                        let e = e.to_string();
                        eprintln!("{to}: {}", e.split(" (os error").next().unwrap_or(&e));
                    }
                    Err(e) => return Err(format!("cd: {to}: {e}")),
                    Ok(()) => {}
                }
                Ok(Value::Null)
            }
            // A variable may have that name.
            Expr::OwnHelp(name) if name.is_empty() && self.global_vars.contains_key("rhelp") => {
                self.eval(&Expr::Var("rhelp".to_string()))
            }
            Expr::OwnHelp(name) => {
                let text = crate::help::own(name)?;
                self.show_help(&text);
                Ok(Value::Null)
            }
            Expr::Help(name) => {
                let text = crate::help::find(name)?;
                self.show_help(&text);
                Ok(Value::Null)
            }
            // A check has warned about it already, as calc does.
            Expr::Show(what) if self.console && !what.is_empty() && !crate::show::knows(what) => {
                Ok(Value::Null)
            }
            Expr::Show(what) => {
                let text = crate::show::show(self, what)?;
                self.emit(&text);
                Ok(Value::Null)
            }
            // Done already, when the command was checked.
            Expr::Undefine(_) if self.console => Ok(Value::Null),
            Expr::Undefine(names) => {
                // As in calc, naming something that is not a function is harmless.
                let known = |name: &&String| self.function(name).is_some();
                let gone: Vec<String> = names.iter().filter(known).cloned().collect();
                self.undefine_functions(names);
                for name in gone {
                    self.announce(&format!("{name}() undefined"));
                }
                Ok(Value::Null)
            }
            Expr::Ref(target) => self.eval(target),
            Expr::Statics(names) => {
                if let Some(frame) = self.frames.last_mut() {
                    frame.statics.extend(names.iter().cloned());
                }
                Ok(Value::Null)
            }
            Expr::Static(names) => {
                self.declare_static(names)?;
                Ok(Value::Null)
            }
            Expr::Local(names) | Expr::Global(names) => {
                for (name, init) in names {
                    let value = match init {
                        Some(e) => Some(self.eval(e)?),
                        None => None,
                    };
                    if matches!(e, Expr::Global(_)) {
                        // The name means the global again.
                        if let Some(frame) = self.frames.last_mut() {
                            frame.statics.remove(name);
                        }
                    }
                    let zero = Value::Number(Num::zero());
                    let scope = match self.scope_stack.last_mut() {
                        Some(scope) if matches!(e, Expr::Local(_)) => scope,
                        _ => &mut self.global_vars,
                    };
                    match value {
                        Some(v) => {
                            scope.insert(name.clone(), v);
                        }
                        // As in calc, an uninitialised variable is zero.
                        None => {
                            scope.entry(name.clone()).or_insert(zero);
                        }
                    }
                }
                Ok(Value::Null)
            }
            Expr::Return(value) => {
                let value = match value {
                    Some(e) => self.eval_copy(e)?,
                    None => Value::Null,
                };
                self.flow = Some(Flow::Return(value));
                Ok(Value::Null)
            }
            Expr::Break => {
                self.flow = Some(Flow::Break);
                Ok(Value::Null)
            }
            Expr::Continue => {
                self.flow = Some(Flow::Continue);
                Ok(Value::Null)
            }
            Expr::Step(name, delta, prefix) => {
                let old = self
                    .get_var(name)
                    .ok_or_else(|| format!("\"{name}\" is undefined"))?;
                let status = match self.protecting {
                    true => self.raw_var(name).map_or(0, |v| v.status()),
                    false => 0,
                };
                // calc lets `x++` past a status that forbids assigning.
                let lax = *delta > 0 && !prefix;
                let forbidden = guard::NO_NEW_VALUE | if lax { 0 } else { guard::NO_ASSIGN_TO };
                if status & forbidden != 0 {
                    let error = step_error(*delta, *prefix, 3);
                    return self.raise_or(&error, "the variable is protected");
                }
                // `x++--` adds nothing.
                if *delta == 0 {
                    return Ok(old);
                }
                let new = match self.step_value(old.clone(), *delta) {
                    Ok(new) => new,
                    Err(message) => {
                        let site = if *delta > 0 { "INCV" } else { "DECV" };
                        // As in calc, the variable takes the error value.
                        self.catching(|it| it.failure(site, std::slice::from_ref(&old), message))?
                    }
                };
                self.set_var(name.clone(), new.clone().guarded(status));
                Ok(if *prefix { new } else { old })
            }
            Expr::Print(args, open) => {
                // As in calc, each value is written before the next is worked
                // out, and a null prints as nothing but keeps its space.
                let mut output = String::new();
                for (from, spaced) in args {
                    if *spaced {
                        output.push(' ');
                    }
                    if !matches!(from, Expr::Number(_) | Expr::Str(_) | Expr::Var(_)) {
                        self.emit(&std::mem::take(&mut output));
                    }
                    let value = match self.eval(from) {
                        Ok(value) => value,
                        Err(e) => {
                            self.emit(&output);
                            return Err(e);
                        }
                    };
                    output.push_str(&self.show_from(from, &value)?);
                }
                output.push_str(match open {
                    Some(true) => " ",
                    Some(false) => "",
                    None => "\n",
                });
                self.emit(&output);
                Ok(Value::Null)
            }
        }
    }

    fn step_value(&mut self, old: Value, delta: i8) -> Result<Value, String> {
        let step = Value::Number(Num::from_integer(num_bigint::BigInt::from(delta)));
        if matches!(old, Value::Object(_)) {
            let op = if delta > 0 { "inc" } else { "dec" };
            if let Some(result) = matrix::user_op(self, op, std::slice::from_ref(&old)) {
                return result;
            }
        }
        match (&old, delta > 0) {
            // calc counts null up without a change, but not down.
            (Value::Error(_), _) | (Value::Null, true) => Ok(old),
            (Value::Number(_) | Value::Complex(..) | Value::Pointer(_) | Value::Object(_), _) => {
                self.binary_values(BinOp::Add, old, step)
            }
            (_, true) => Ok(Value::Error(
                crate::errors::code("E_INCV").unwrap_or_default(),
            )),
            (_, false) => Ok(Value::Error(
                crate::errors::code("E_DECV").unwrap_or_default(),
            )),
        }
    }

    fn change_list(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let mut values = Vec::new();
        for a in &args[1..] {
            values.push(self.eval_copy(a)?);
        }
        let place = self.resolve(&args[0])?;
        let fixed = self.status_at(&place) & guard::NO_RELOCATE != 0;
        let Value::List(items) = self.at(&place, false)? else {
            return Err(format!("{name}: not a list"));
        };
        if fixed {
            let number = match name {
                "insert" => 1,
                "delete" => 2,
                "push" => 3,
                "append" => 4,
                "pop" => 5,
                _ => 6,
            };
            let error = format!("E_LIST_{number}");
            return self.raise_or(&error, &format!("{name}: the list is protected"));
        }
        let index = |v: &Value, len: usize| {
            let v = v.bare_ref();
            let at = v.as_number()?.is_integer().then(|| v.as_number());
            let at = at.transpose()?.and_then(|n| n.numer().to_usize());
            at.filter(|&i| i <= len).ok_or_else(|| {
                let what = if name == "insert" {
                    "insertion"
                } else {
                    "deletion"
                };
                format!("Index out of bounds for list {what}")
            })
        };
        let taken = |v: Option<Value>| v.unwrap_or(Value::Null);
        Ok(match name {
            "push" => {
                for value in values {
                    items.insert(0, value);
                }
                Value::Null
            }
            "append" => {
                items.extend(values);
                Value::Null
            }
            "pop" => taken((!items.is_empty()).then(|| items.remove(0))),
            "remove" => taken(items.pop()),
            "insert" => {
                let at = index(&values[0], items.len())?;
                items.splice(at..at, values.into_iter().skip(1));
                Value::Null
            }
            _ => {
                let at = index(&values[0], items.len())?;
                if at == items.len() {
                    return Err("Index out of bounds for list deletion".to_string());
                }
                items.remove(at)
            }
        })
    }

    fn split_into(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let parts = builtins::split_shape(name).map_or(0, |(_, parts)| parts);
        if args.len() > parts + 2 || !args[1..=parts].iter().all(writable) {
            // calc looks at the rounding mode first.
            let mode = match args.get(parts + 1) {
                Some(rnd) => self.eval(rnd)?,
                None => Value::Number(Num::zero()),
            };
            let whole = matches!(mode, Value::Number(n) if n.is_integer() && n >= Num::zero());
            let number = if whole { 1 } else { 4 };
            let error = format!("E_{}_{number}", name.to_uppercase());
            return self.raise_or(&error, &format!("{name}: expected variables for the parts"));
        }
        let mut argv = vec![self.eval(&args[0])?];
        if let Some(rnd) = args.get(parts + 1) {
            argv.push(self.eval(rnd)?);
        }
        let mut places = Vec::with_capacity(parts);
        for a in &args[1..=parts] {
            places.push(self.resolve(a)?);
        }
        let (reduced, values) = builtins::split_angle(self, name, &argv)?;
        for place in &places {
            if self.status_at(place) & guard::NO_ASSIGN_TO != 0 {
                let error = format!("E_{}_3", name.to_uppercase());
                return self.raise_or(&error, &format!("{name}: a variable is protected"));
            }
        }
        for (place, value) in places.iter().zip(values) {
            self.store(place, Value::Number(value))?;
        }
        Ok(Value::Number(reduced))
    }

    /// `copy`, `blkcpy` and `poke` change the variable they write to.
    fn change_in_place(&mut self, name: &str, args: &[Expr], at: usize) -> Result<Value, String> {
        // `blkcpy(c = blk(), ...)` writes to `c`.
        let target = match &args[at] {
            Expr::Assign(var, _) => {
                self.eval(&args[at])?;
                Expr::Var(var.clone())
            }
            other => other.clone(),
        };
        let mut argv = Vec::new();
        for (i, a) in args.iter().enumerate() {
            argv.push(match i == at {
                true => Value::Null,
                false => self.eval(a)?,
            });
        }
        let place = self.resolve(&target)?;
        argv[at] = self.load(&place, false)?;
        if self.protecting && matches!(name, "copy" | "blkcpy") {
            let source = args.get(1 - at).filter(|a| writable(a));
            let source = source.map(|a| self.resolve(a)).transpose()?;
            let source = source.map_or(0, |a| self.status_at(&a));
            let blocked = [&argv[1 - at], &argv[at]].map(|v| self.block_status(v));
            let error = match (source, self.status_at(&place)) {
                (from, _) if from & guard::NO_COPY_FROM != 0 => "E_COPY_13",
                (_, to) if to & guard::NO_COPY_TO != 0 => "E_COPY_14",
                _ if blocked[0] & guard::NO_COPY_FROM != 0 => "E_COPY_15",
                _ if blocked[1] & guard::NO_COPY_TO != 0 => "E_COPY_16",
                _ => "",
            };
            if !error.is_empty() {
                return self.raise_or(error, "copy: protected");
            }
        }
        if self.wants_errors() && matches!(name, "copy" | "blkcpy") {
            let wrong = match crate::argcheck::check(name, &argv) {
                None => match arguments::second(name, &argv) {
                    Some(arguments::Verdict::Fails(error)) => Some(error),
                    _ => None,
                },
                error => error,
            };
            if let Some(error) = wrong {
                return self.failure("COPY", &argv, error);
            }
        }
        match builtins::write_into(self, name, &argv) {
            Ok(changed) => {
                let status = self.load_raw(&place, false)?.status();
                self.put(&place, changed.guarded(status))?;
                Ok(Value::Null)
            }
            Err(message) => self.failure("COPY", &argv, message),
        }
    }

    /// The status of a named block, which all its users share.
    fn block_status(&self, value: &Value) -> u16 {
        let number = match value.bare_ref() {
            Value::Block(b) => b.named.as_ref().map(|named| named.0),
            _ => None,
        };
        let status = number.and_then(|number| self.block_guards.get(&number));
        status.copied().unwrap_or(0)
    }

    /// `protect(x)` gives the status of what is stored at `x`;
    /// `protect(x, change, depth)` changes it.
    fn protect(&mut self, args: &[Expr]) -> Result<Value, String> {
        let held = match writable(&args[0]).then(|| self.resolve(&args[0])) {
            Some(Ok(place)) => {
                let value = self.load_raw(&place, false)?;
                Some((place, value))
            }
            // `*A` of a named block is the block.
            Some(Err(e)) if e != NOT_A_POINTER => return Err(e),
            _ => None,
        };
        let value = match &held {
            Some((_, value)) => value.clone(),
            None => self.eval(&args[0])?,
        };
        let named = match value.bare_ref() {
            Value::Block(b) => b.named.as_ref().map(|named| named.0),
            _ => None,
        };
        let status = match (&held, named) {
            // calc gives the variable's own status, though it changes the block's.
            (Some(_), _) => value.status(),
            (None, Some(_)) => self.block_status(&value),
            (None, None) => return self.raise_or("E_PROTECT_1", "protect: needs a variable"),
        };
        if args.len() == 1 {
            return Ok(Value::Number(Num::from_integer(status.into())));
        }
        let mut whole = |arg: &Expr| -> Result<Option<i64>, String> {
            Ok(match self.eval(arg)? {
                Value::Number(n) if n.is_integer() => n.numer().to_i64(),
                _ => None,
            })
        };
        let change = whole(&args[1])?.filter(|n| n.abs() < 1 << 16);
        let depth = match args.get(2) {
            Some(depth) => whole(depth)?.filter(|n| (0..1 << 31).contains(n)),
            None => Some(0),
        };
        let Some(change) = change else {
            return self.raise_or("E_PROTECT_2", "protect: bad status");
        };
        let Some(depth) = depth else {
            return self.raise_or("E_PROTECT_3", "protect: bad depth");
        };
        self.protecting = true;
        if let Some(number) = named {
            let mut block = Value::Null.guarded(self.block_status(&value));
            block.protect(change as i32, 0);
            self.block_guards.insert(number, block.status());
        } else if let Some((place, mut value)) = held {
            value.protect(change as i32, depth as usize);
            self.put(&place, value)?;
        }
        Ok(Value::Null)
    }

    /// `modify(x, "f")` puts `f` of each element of `x` in its place.
    fn modify(&mut self, args: &[Expr], function: Value) -> Result<Value, String> {
        if !writable(&args[0]) {
            return self.raise_or("E_MODIFY_1", "modify: needs a variable");
        }
        let Value::Str(name) = function else {
            return self.raise_or("E_MODIFY_2", "modify: needs the name of a function");
        };
        let place = self.resolve(&args[0])?;
        let mut value = self.load_raw(&place, false)?;
        if value.status() & guard::NO_NEW_VALUE != 0 {
            return self.raise_or("E_MODIFY_3", "modify: the variable is protected");
        }
        let Some(function) = self.function(&name) else {
            return self.raise_or("E_MODIFY_4", "modify: no such function");
        };
        let Some(count) = slots(&mut value).map(|all| all.len()) else {
            return self.raise_or("E_MODIFY_5", "modify: needs a list, matrix or object");
        };
        for at in 0..count {
            let old = slots(&mut value).map_or(Value::Null, |all| all[at].clone());
            let status = old.status();
            let new = self.call_value(&function, &[old])?;
            let status = status | new.status();
            if let Some(all) = slots(&mut value) {
                all[at] = new.guarded(status);
            }
        }
        self.put(&place, value)?;
        Ok(Value::Null)
    }

    /// `hash(..)` and `sha1(..)` where octets may be among the arguments.
    fn hash_places(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let mut values = Vec::new();
        for arg in args {
            let place = match matches!(arg, Expr::Index(..)) && is_place(arg) {
                true => self.resolve(arg)?,
                false => {
                    values.push((self.eval(arg)?, false));
                    continue;
                }
            };
            let octet = self.is_octet(&place);
            let value = absent_is_null(self.load_raw(&place, false))?;
            values.push((value.bare(), octet));
        }
        let octet = |v: &Value| match v {
            Value::Number(n) => n.numer().to_u8().unwrap_or(0),
            _ => 0,
        };
        if name == "hash" && values.iter().any(|(_, is_octet)| *is_octet) {
            let hash = values
                .iter()
                .fold(crate::assoc::BASIS, |h, (v, is_octet)| match is_octet {
                    true => crate::assoc::hash_octet(h, octet(v)),
                    false => crate::assoc::hash(h, v),
                });
            return Ok(Value::Number(Num::from_integer(hash.into())));
        }
        // To `sha1` it is a string of one.
        let values: Vec<Value> = values
            .into_iter()
            .map(|(v, is_octet)| match is_octet {
                true => Value::Str(crate::octets::string(&[octet(&v)]).into()),
                false => v,
            })
            .collect();
        let function = self.builtins[name];
        builtins::call(self, name, function, &values)
            .or_else(|message| self.failure(&name.to_uppercase(), &values, message))
    }

    /// `swap(a, b)` exchanges two places.
    fn swap_places(&mut self, args: &[Expr]) -> Result<Value, String> {
        let mut places = Vec::new();
        for arg in args.iter().take(2) {
            places.push(match self.resolve(arg) {
                Err(e) if e == NOT_A_POINTER => return self.raise_or("E_SWAP_3", &e),
                found => found?,
            });
        }
        let (b, a) = (places.pop(), places.pop());
        let (Some(a), Some(b)) = (a, b) else {
            return Err("swap() expects 2 arguments".to_string());
        };
        let status = self.status_at(&a) | self.status_at(&b);
        if status != 0 && a != b {
            let (error, forbidden) = match self.is_octet(&a) && self.is_octet(&b) {
                true => ("E_SWAP_1", guard::NO_COPY_TO | guard::NO_COPY_FROM),
                false => ("E_SWAP_2", guard::NO_ASSIGN_TO | guard::NO_ASSIGN_FROM),
            };
            if status & forbidden != 0 {
                return self.raise_or(error, "swap: protected");
            }
        }
        let first = self.load_raw(&a, false)?;
        let second = self.load_raw(&b, false)?;
        self.put(&a, second)?;
        self.put(&b, first)?;
        Ok(Value::Null)
    }

    fn matfill_into(&mut self, args: &[Expr]) -> Result<Value, String> {
        let mut fill = Vec::new();
        for a in &args[1..] {
            fill.push(self.eval(a)?);
        }
        // `matfill(B = A, x)` fills `B`.
        let target = match &args[0] {
            Expr::Assign(var, _) => Expr::Var(var.clone()),
            other => other.clone(),
        };
        let place = self.resolve(&target)?;
        let Value::Matrix(m) = self.at(&place, false)? else {
            return Err("matfill: not a matrix".to_string());
        };
        let side = match m.dims[..] {
            [(a, b), (c, d)] if b - a == d - c => Some((b - a + 1) as usize),
            _ => None,
        };
        for (at, slot) in Rc::make_mut(m).data.iter_mut().enumerate() {
            let diagonal = fill.len() == 2 && side.is_some_and(|s| at / s == at % s);
            *slot = fill[usize::from(diagonal)].clone();
        }
        Ok(Value::Null)
    }

    /// What `a[i]` or `*p` reads from, when that is an octet of a block or a
    /// string: calc's octet, which behaves unlike the number it holds. The
    /// index must be a constant or a variable, so that reading it twice does
    /// nothing. Gives the block or string and the position.
    fn octet_at(&mut self, e: &Expr) -> Option<(Value, usize)> {
        let (holder, at) = match e {
            Expr::Index(base, index) if index.len() == 1 => {
                let (Expr::Var(name), Expr::Number(_) | Expr::Var(_)) = (&**base, &index[0]) else {
                    return None;
                };
                let holder = self.get_var(name)?;
                let at = self.eval(&index[0]).ok()?.as_number().ok()?.to_integer();
                (holder, at.try_into().ok()?)
            }
            Expr::Deref(inner) => {
                let Expr::Var(name) = &**inner else {
                    return None;
                };
                let Value::Pointer(place) = self.get_var(name)? else {
                    return None;
                };
                let mut whole = (*place).clone();
                let last = whole.path.pop()?;
                {
                    let held = self.load(&whole, false).ok()?;
                    let at = octet_index(&last, Shape::of(&held), usize::MAX).ok()?;
                    (held, at)
                }
            }
            _ => return None,
        };
        matches!(holder, Value::Block(_) | Value::Str(_)).then_some((holder, at))
    }

    /// Answer a type test of an octet, or give `printf` the text that starts
    /// there, as calc does.
    fn octet_call(&mut self, name: &str, args: &[Expr], argv: &mut [Value]) -> Option<Value> {
        let answer = match name {
            "isoctet" => true,
            "ord" => {
                return match args {
                    [arg] if self.octet_at(arg).is_some() => argv.first().cloned(),
                    _ => None,
                }
            }
            "isint" | "isnum" | "isreal" | "iseven" | "isodd" | "size" => false,
            "printf" | "strprintf" | "fprintf" => {
                let format = usize::from(name == "fprintf");
                let conversions = match argv.get(format) {
                    Some(Value::Str(text)) => conversions(text),
                    _ => return None,
                };
                let values = args.iter().zip(argv).skip(format + 1);
                // As in calc, `%s` and `%c` hold for the octets after them too.
                let (mut text, mut single) = (false, false);
                for ((arg, value), conversion) in values.zip(conversions) {
                    text |= conversion == 's';
                    single |= conversion == 'c';
                    if !text && !single {
                        continue;
                    }
                    let rest = match self.octet_at(arg) {
                        Some((Value::Block(block), at)) => block.text_from(at),
                        Some((Value::Str(s), at)) => {
                            let octets = crate::octets::bytes(&s);
                            crate::octets::text(octets.get(at..).unwrap_or_default())
                        }
                        _ => continue,
                    };
                    let count = if text { usize::MAX } else { 1 };
                    *value = Value::Str(rest.chars().take(count).collect());
                }
                return None;
            }
            _ => return None,
        };
        match args {
            [arg] if self.octet_at(arg).is_some() => Some(Value::boolean(answer)),
            _ => None,
        }
    }

    /// calc's `config("quo")` or `config("mod")`, for `//` and `%`.
    fn divide_mode(&self, op: BinOp) -> u8 {
        let item = if op == BinOp::IntDiv { "quo" } else { "mod" };
        builtins::config_mode(self, item)
    }

    pub fn unary_value(&mut self, op: UnOp, v: Value) -> Result<Value, String> {
        Ok(match (op, v) {
            (UnOp::Neg | UnOp::Pos, v @ (Value::Error(_) | Value::Null)) => v,
            (UnOp::BitNot, Value::Number(n)) if n.is_integer() => {
                Value::Number(Num::from_integer(-n.to_integer() - 1))
            }
            // calc only negates a fraction.
            (UnOp::BitNot, Value::Number(n)) => Value::Number(-n),
            (UnOp::BitNot, Value::Str(s)) => {
                let out: Vec<u8> = crate::octets::bytes(&s).iter().map(|b| !b).collect();
                Value::Str(crate::octets::string(&out).into())
            }
            (UnOp::BitNot, v @ Value::Object(_)) => {
                match matrix::user_op(self, "comp", std::slice::from_ref(&v)) {
                    Some(result) => result?,
                    None => return Err("no comp function for this object".to_string()),
                }
            }
            (UnOp::BitNot, _) => return self.raise_or("E_COMP", "~ needs an integer"),
            (UnOp::Count, v @ Value::Object(_)) => {
                match matrix::user_op(self, "content", std::slice::from_ref(&v)) {
                    Some(result) => result?,
                    None => return Err("no content function for this object".to_string()),
                }
            }
            (UnOp::Backslash, v) => {
                match matrix::user_op(self, "backslash", std::slice::from_ref(&v)) {
                    Some(result) => result?,
                    None => return self.raise_or("E_BACKSLASH", "\\\\ needs an object"),
                }
            }
            (UnOp::Count, v) => match content(&v) {
                Ok(count) => count,
                Err(message) => return self.raise_or("E_CONTENT", &message),
            },
            (UnOp::Not, v) => Value::boolean(!self.test_value(&v)?),
            (UnOp::Neg, Value::Str(s)) => Value::Str(s.chars().rev().collect()),
            (UnOp::Pos, v @ Value::Str(_)) => v,
            (UnOp::Neg, Value::Number(n)) => Value::Number(-n),
            (UnOp::Neg, Value::Complex(r, i)) => Value::Complex(-r, -i),
            (UnOp::Neg, Value::Matrix(mut m)) => {
                for slot in &mut Rc::make_mut(&mut m).data {
                    let old = std::mem::replace(slot, Value::Null);
                    *slot = self.unary_value(op, old)?;
                }
                Value::Matrix(m)
            }
            (UnOp::Neg | UnOp::Pos, v @ Value::Object(_)) => {
                let name = if op == UnOp::Neg { "neg" } else { "plus" };
                let own = matrix::user_op(self, name, std::slice::from_ref(&v));
                match own {
                    Some(result) => result?,
                    None if op == UnOp::Pos => v,
                    None => matrix::required(self, name, &[v])?,
                }
            }
            (UnOp::Pos, v @ (Value::Number(_) | Value::Complex(..) | Value::Matrix(_))) => v,
            (_, v) => return self.failure("NEG", &[v], "not a number".to_string()),
        })
    }

    fn eval_binary(&mut self, op: BinOp, l: &Expr, r: &Expr) -> Result<Value, String> {
        let lv = self.eval(l)?;
        // As in calc, `||` and `&&` short-circuit and yield an operand.
        if matches!(op, BinOp::Or | BinOp::And) {
            return match self.test_value(&lv)? == (op == BinOp::Or) {
                true => Ok(lv),
                false => self.eval(r),
            };
        }
        let rv = self.eval(r)?;
        self.combine(op, (l, lv), (r, rv))
    }

    /// `op` on two values, `l` and `r` being where they came from.
    fn combine(
        &mut self,
        op: BinOp,
        (l, lv): (&Expr, Value),
        (r, rv): (&Expr, Value),
    ) -> Result<Value, String> {
        // An octet equals the one-character string that holds it.
        let (lv, rv) = match (op, lv, rv) {
            (BinOp::Eq | BinOp::Ne, Value::Number(n), v @ Value::Str(_)) => {
                (self.as_character(l, n), v)
            }
            (BinOp::Eq | BinOp::Ne, v @ Value::Str(_), Value::Number(n)) => {
                (v, self.as_character(r, n))
            }
            (_, lv, rv) => (lv, rv),
        };
        if !self.wants_errors() {
            return self.binary_values(op, lv, rv);
        }
        let args = [lv, rv];
        self.binary_values(op, args[0].clone(), args[1].clone())
            .or_else(|message| {
                let square =
                    matches!(&args[1], Value::Number(n) if *n == Num::from_integer(2.into()));
                let site = match op {
                    BinOp::Add => "ADD",
                    BinOp::Sub => "SUB",
                    BinOp::Mul => "MUL",
                    BinOp::Div => "DIV",
                    BinOp::Shl | BinOp::Shr => "SHIFT",
                    BinOp::Pow if square => "SQUARE",
                    BinOp::Pow => "POWI",
                    BinOp::IntDiv => "QUO",
                    BinOp::Mod => "MOD",
                    BinOp::BitAnd => "AND",
                    BinOp::BitOr => "OR",
                    BinOp::BitXor => "XOR",
                    BinOp::AndNot => "SETMINUS",
                    BinOp::AbsDiff => "HASHOP",
                    _ => "",
                };
                // The operator's error has no number, unlike the builtin's.
                let message = match op {
                    BinOp::BitXor => "E_XOR".to_string(),
                    _ => message,
                };
                self.failure(site, &args, message)
            })
    }

    /// The string of the number `e` gave, if `e` reads an octet.
    fn as_character(&mut self, e: &Expr, n: Num) -> Value {
        // So does `++s[0]`, which gives the octet itself.
        let e = match e {
            Expr::PlaceStep(place, _, true) => place,
            other => other,
        };
        match (self.octet_at(e), n.to_integer().to_u8()) {
            (Some(_), Some(byte)) => Value::Str(crate::octets::string(&[byte]).into()),
            _ => Value::Number(n),
        }
    }

    /// Run `f` so that a failure calc has an error value for yields one.
    fn catching<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.catching += 1;
        let result = f(self);
        self.catching -= 1;
        result
    }

    /// Whether a failure is to give calc's error value. On the command line it
    /// always is, as in calc; elsewhere only where the value is used.
    pub(crate) fn wants_errors(&self) -> bool {
        self.catching > 0 || self.console
    }

    /// Turn a failure into its error value where one is wanted.
    fn failure(&mut self, site: &str, args: &[Value], message: String) -> Result<Value, String> {
        // A wrong number of arguments is a mistake in the script; calc does not
        // even compile it.
        // Nor does it carry on after one of its own "math errors".
        if message.contains("() expects ")
            || message.contains(" caused errcount to exceed ")
            // `eval` stops its caller too, if it ran at all.
            || self.halted.is_some()
            || site == "EVAL" && !message.starts_with("E_") && !message.starts_with("eval: ")
            || matrix::is_final(&message)
        {
            return Err(message);
        }
        match errors::classify(site, args, &message) {
            Some(code) if self.wants_errors() => self.raise(code),
            _ => Err(message),
        }
    }

    /// The error value named `name` where one is wanted, else a failure.
    fn raise_or(&mut self, name: &str, message: &str) -> Result<Value, String> {
        match errors::code(name) {
            Some(code) if self.wants_errors() => self.raise(code),
            _ => Err(message.to_string()),
        }
    }

    /// Count an error that gives no value.
    fn note(&mut self, error: &str) -> Result<(), String> {
        let message = match error {
            "E_INIT_01" | "E_INIT_05" => "only a matrix, object or list takes {..}",
            "E_INIT_03" => "too many items in {..}",
            _ if error.starts_with("E_INIT") => "{..}: protected",
            other => other,
        };
        self.raise_or(error, message).map(|_| ())
    }

    /// Count an error and make its value.
    pub fn raise(&mut self, code: i64) -> Result<Value, String> {
        self.error_count += 1;
        self.last_errno = code;
        if self.error_max >= 0 && self.error_count > self.error_max {
            return Err(crate::calc::arguments::too_many_errors(code));
        }
        Ok(Value::Error(code))
    }

    /// Apply an operator other than `&&` and `||` to two values.
    pub fn binary_values(&mut self, op: BinOp, lv: Value, rv: Value) -> Result<Value, String> {
        let (lv, rv) = match self.protecting {
            true => (lv.stripped(), rv.stripped()),
            false => (lv, rv),
        };
        // As in calc, what `1/0` gives is taken for infinite: a number over
        // it, or it to a negative power, is zero.
        let infinite = |v: &Value| matches!(v, Value::Error(10001));
        let over =
            op == BinOp::Div && matches!(&lv, Value::Number(n) if !n.is_zero()) && infinite(&rv);
        let negative = matches!(&rv, Value::Number(n) if n.is_integer() && n < &Num::zero());
        if over || (op == BinOp::Pow && infinite(&lv) && negative) {
            return Ok(Value::Number(Num::zero()));
        }
        let (lv, rv) = match without_operand(op, lv, rv)? {
            Operands::Result(value) => return Ok(value),
            Operands::Both(lv, rv) => (lv, rv),
        };
        let object = matches!(lv, Value::Object(_)) || matches!(rv, Value::Object(_));
        if op == BinOp::Div && !object && !self.test_value(&rv)? {
            return Err("division by zero".to_string());
        }
        // A list counts as the sum of its elements.
        if op == BinOp::Add {
            if let Value::List(items) = lv {
                let sum = items
                    .into_iter()
                    .try_fold(Value::Null, |sum, v| self.binary_values(op, sum, v))?;
                return self.binary_values(op, sum, rv);
            }
            if let Value::List(items) = rv {
                return items
                    .into_iter()
                    .try_fold(lv, |sum, v| self.binary_values(op, sum, v));
            }
        }
        let pointer = |v: &Value| matches!(v, Value::Pointer(_) | Value::Literal(_));
        if pointer(&lv) || pointer(&rv) {
            let octets = matches!(&lv, Value::Pointer(place) if self.is_octet(place));
            return pointer_op(op, &lv, &rv, octets);
        }
        if matches!(lv, Value::Str(_)) || matches!(rv, Value::Str(_)) {
            if let Some(result) = crate::octets::binary(op, &lv, &rv) {
                return result;
            }
        }
        if op == BinOp::AbsDiff {
            let difference = self.binary_values(BinOp::Sub, lv, rv)?;
            let Value::Number(n) = difference else {
                return Err("# needs real numbers".to_string());
            };
            return Ok(Value::Number(num_traits::Signed::abs(&n)));
        }
        // `list % n` and `list // n` work on each element.
        if let (BinOp::Mod | BinOp::IntDiv, Value::List(items)) = (op, &lv) {
            let each = items
                .iter()
                .map(|item| self.binary_values(op, item.clone(), rv.clone()));
            return Ok(Value::List(each.collect::<Result<_, _>>()?));
        }
        if matches!(lv, Value::Object(_)) || matches!(rv, Value::Object(_)) {
            // A product of a matrix and an object works on each element.
            if matches!(op, BinOp::Add | BinOp::Sub)
                || !matches!(lv, Value::Matrix(_)) && !matches!(rv, Value::Matrix(_))
            {
                return matrix::object_binary(self, op, lv, rv);
            }
        }
        let both = matches!((&lv, &rv), (Value::Matrix(_), Value::Matrix(_)));
        let compares = matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le)
            || matches!(op, BinOp::Gt | BinOp::Ge);
        let any = matches!(lv, Value::Matrix(_)) || matches!(rv, Value::Matrix(_));
        if both || (any && !compares) {
            return matrix::matrix_binary(self, op, lv, rv);
        }

        if matches!(
            op,
            BinOp::BitAnd | BinOp::BitXor | BinOp::AndNot | BinOp::BitOr | BinOp::Shl | BinOp::Shr
        ) {
            return bit_op(op, &lv, &rv);
        }

        // Any two values can be tested for equality, and strings ordered.
        let numeric = |v: &Value| matches!(v, Value::Number(_) | Value::Complex(..));
        if !(numeric(&lv) && numeric(&rv)) {
            let order = match (&lv, &rv) {
                (Value::Str(a), Value::Str(b)) => Some(a.cmp(b)),
                _ => None,
            };
            match (op, order) {
                (BinOp::Eq, _) => return Ok(Value::boolean(lv == rv)),
                (BinOp::Ne, _) => return Ok(Value::boolean(lv != rv)),
                (BinOp::Lt, Some(o)) => return Ok(Value::boolean(o.is_lt())),
                (BinOp::Le, Some(o)) => return Ok(Value::boolean(o.is_le())),
                (BinOp::Gt, Some(o)) => return Ok(Value::boolean(o.is_gt())),
                (BinOp::Ge, Some(o)) => return Ok(Value::boolean(o.is_ge())),
                // calc's answer for what has no order.
                (BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge, None) => return Ok(Value::Null),
                _ => {}
            }
        }

        // Real numbers need none of the work below.
        if let (Value::Number(x), Value::Number(y)) = (&lv, &rv) {
            match op {
                BinOp::Add => return Ok(Value::Number(ratio::add(x, y))),
                BinOp::Sub => return Ok(Value::Number(ratio::sub(x, y))),
                BinOp::Mul => return Ok(Value::Number(ratio::mul(x, y))),
                BinOp::Div if !y.is_zero() => return Ok(Value::Number(ratio::div(x, y))),
                BinOp::IntDiv | BinOp::Mod => {
                    let mode = self.divide_mode(op);
                    return Ok(Value::Number(divide(op, x, y, mode)));
                }
                _ => {}
            }
        }

        // Extract real and imaginary parts
        let (lr, li) = match &lv {
            Value::Number(n) => (n.clone(), Num::zero()),
            Value::Complex(r, i) => (r.clone(), i.clone()),
            _ => return Err("not a number".to_string()),
        };
        let (rr, ri) = match &rv {
            Value::Number(n) => (n.clone(), Num::zero()),
            Value::Complex(r, i) => (r.clone(), i.clone()),
            _ => return Err("not a number".to_string()),
        };

        // Perform operation on complex numbers
        let result = match op {
            BinOp::Add => Value::Complex(ratio::add(&lr, &rr), ratio::add(&li, &ri)),
            BinOp::Sub => Value::Complex(ratio::sub(&lr, &rr), ratio::sub(&li, &ri)),
            BinOp::Mul => {
                let (real, imag) = complex_times(&(lr, li), &(rr, ri));
                Value::Complex(real, imag)
            }
            BinOp::Div => {
                if rr.is_zero() && ri.is_zero() {
                    return Err("division by zero".into());
                }
                if ri.is_zero() {
                    Value::Complex(ratio::div(&lr, &rr), ratio::div(&li, &rr))
                } else {
                    let size = complex_size(&rr, &ri);
                    let (real, imag) = complex_times(&(lr, li), &(rr, -ri));
                    Value::Complex(ratio::div(&real, &size), ratio::div(&imag, &size))
                }
            }
            BinOp::Pow => return self.power_of((lr, li), (rr, ri)),
            BinOp::And
            | BinOp::Or
            | BinOp::BitAnd
            | BinOp::BitXor
            | BinOp::AndNot
            | BinOp::AbsDiff
            | BinOp::BitOr
            | BinOp::Shl
            | BinOp::Shr => {
                unreachable!("handled above")
            }
            BinOp::IntDiv | BinOp::Mod => {
                if !ri.is_zero() {
                    return Err("// and % need a real divisor".to_string());
                }
                // As in calc, the parts of a complex number are divided alone.
                let mode = self.divide_mode(op);
                let part = |x: &Num| match x.is_zero() {
                    true => Num::zero(),
                    false => divide(op, x, &rr, mode),
                };
                Value::Complex(part(&lr), part(&li))
            }
            BinOp::Eq => Value::boolean(lr == rr && li == ri),
            BinOp::Ne => Value::boolean(lr != rr || li != ri),
            // As in calc, an ordering holds only between numbers whose
            // imaginary parts are equal.
            BinOp::Lt => Value::boolean(li == ri && lr < rr),
            BinOp::Le => Value::boolean(li == ri && lr <= rr),
            BinOp::Gt => Value::boolean(li == ri && lr > rr),
            BinOp::Ge => Value::boolean(li == ri && lr >= rr),
        };

        // Simplify: if imaginary part is zero, return just the real part
        if let Value::Complex(r, i) = &result {
            if i.is_zero() {
                Ok(Value::Number(r.clone()))
            } else {
                Ok(result)
            }
        } else {
            Ok(result)
        }
    }

    /// `x^y` of real or complex numbers: exact for integer powers, otherwise
    /// the principal value to within epsilon.
    pub fn power_of(&mut self, x: (Num, Num), y: (Num, Num)) -> Result<Value, String> {
        let real = y.1.is_zero();
        if !real && x.0.is_zero() && x.1.is_zero() {
            return Ok(Value::Number(Num::zero()));
        }
        let (re, im) = if real && y.0.is_integer() && x.1.is_zero() {
            return Ok(Value::Number(number::pow_int(&x.0, &y.0.to_integer())?));
        } else if real && y.0.is_integer() {
            complex_pow(x, &y.0)?
        } else {
            calc::complex::power(
                &x,
                &y,
                &self.cfg.epsilon,
                builtins::config_mode(self, "triground"),
            )?
        };
        Ok(match im.is_zero() {
            true => Value::Number(re),
            false => Value::Complex(re, im),
        })
    }

    pub fn epsilon(&self) -> Num {
        self.cfg.epsilon.clone()
    }
}

/// The value of a number as written in a script.
fn literal_value(s: &str) -> Result<Value, String> {
    let (digits, imaginary) = match s.strip_suffix('i') {
        Some(digits) => (digits, true),
        None => (s, false),
    };
    // As in calc, a leading zero marks an octal integer.
    let octal =
        digits.len() > 1 && digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit());
    let value = if octal {
        num_bigint::BigInt::parse_bytes(digits.as_bytes(), 8).map(Num::from_integer)
    } else {
        number::parse_number(digits)
    };
    let n = value
        .or_else(|| match s {
            // As in calc, no digits after a prefix or an `e` count as 0.
            "0x" | "0X" | "0b" | "0B" => Some(Num::zero()),
            _ if octal => None,
            _ => number::parse_number(s.trim_end_matches(['+', '-']).trim_end_matches(['e', 'E'])),
        })
        .ok_or_else(|| format!("invalid number literal: {s}"))?;
    Ok(if imaginary && !n.is_zero() {
        Value::Complex(Num::zero(), n)
    } else {
        Value::Number(n)
    })
}

/// Whether an expression is made of numbers alone, which calc works out once,
/// when it reads the script.
fn is_constant(e: &Expr) -> bool {
    match e {
        Expr::Number(_) => true,
        Expr::Unary(_, inner) => is_constant(inner),
        Expr::Binary(_, l, r) => is_constant(l) && is_constant(r),
        _ => false,
    }
}

/// (a + bi)(c + di) = (ac - bd) + (ad + bc)i
fn complex_times(a: &(Num, Num), b: &(Num, Num)) -> (Num, Num) {
    let times = |x: &Num, y: &Num| ratio::mul(x, y);
    (
        ratio::sub(&times(&a.0, &b.0), &times(&a.1, &b.1)),
        ratio::add(&times(&a.0, &b.1), &times(&a.1, &b.0)),
    )
}

/// The square of the distance from 0.
fn complex_size(re: &Num, im: &Num) -> Num {
    ratio::add(&ratio::mul(re, re), &ratio::mul(im, im))
}

/// An integer power of a complex number, exactly, by repeated squaring.
fn complex_pow(base: (Num, Num), exponent: &Num) -> Result<(Num, Num), String> {
    // The limit is on the digits of the result, about `n` times the base's.
    let parts = [&base.0, &base.1];
    let bits = parts.iter().map(|x| x.numer().bits().max(x.denom().bits()));
    let bits = bits.max().unwrap_or(1).max(1);
    let n = exponent
        .to_integer()
        .to_i64()
        .filter(|n| n.unsigned_abs().saturating_mul(bits) <= 1 << 22)
        .ok_or("exponent too large for a complex base")?;
    let times = complex_times;
    let mut square = base;
    let mut result = (Num::from_integer(1.into()), Num::zero());
    let mut left = n.unsigned_abs();
    while left > 0 {
        if left & 1 == 1 {
            result = times(&result, &square);
        }
        left >>= 1;
        if left > 0 {
            square = times(&square, &square);
        }
    }
    if n < 0 {
        let size = complex_size(&result.0, &result.1);
        result = (ratio::div(&result.0, &size), ratio::div(&-&result.1, &size));
    }
    Ok(result)
}

/// `x // y` or `x % y`, rounding the quotient by the given `appr` mode.
fn divide(op: BinOp, x: &Num, y: &Num, mode: u8) -> Num {
    if y.is_zero() {
        return if op == BinOp::Mod {
            x.clone()
        } else {
            Num::zero()
        };
    }
    if op == BinOp::IntDiv {
        ratio::div(&number::appr(x, y, mode), y)
    } else {
        ratio::sub(x, &number::appr(x, y, mode))
    }
}

/// Largest left shift, so that a typo cannot exhaust memory.
const MAX_SHIFT: i64 = 1 << 24;

/// Integer `&`, `|`, `<<`, `>>`. Negative values are two's complement for
/// `&`/`|`; shifts move the magnitude and keep the sign, as in calc.
enum Operands {
    Result(Value),
    Both(Value, Value),
}

/// What an operator does with null and error values. As in calc, most return
/// such an operand; to `+`, `&` and `|` a null is as if it were not there.
fn without_operand(op: BinOp, l: Value, r: Value) -> Result<Operands, String> {
    let object = matches!(l, Value::Object(_)) || matches!(r, Value::Object(_));
    let void = |v: &Value| matches!(v, Value::Null | Value::Error(_));
    if object || !(void(&l) || void(&r)) {
        return Ok(Operands::Both(l, r));
    }
    let list = |v: &Value| matches!(v, Value::List(_));
    let result = match op {
        BinOp::Eq | BinOp::Ne => return Ok(Operands::Both(l, r)),
        BinOp::Add if list(&l) || list(&r) => return Ok(Operands::Both(l, r)),
        BinOp::Add | BinOp::BitAnd | BinOp::BitOr => match (&l, &r) {
            (Value::Null, _) => r,
            (_, Value::Null) | (Value::Error(_), _) => l,
            _ => r,
        },
        BinOp::Shl | BinOp::Shr if !void(&l) => return Err("E_SHIFT_2".to_string()),
        BinOp::BitXor => return Err("E_XOR".to_string()),
        BinOp::AndNot => return Err("E_SETMINUS".to_string()),
        BinOp::AbsDiff => return Err("E_HASHOP".to_string()),
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => Value::Null,
        _ if void(&l) => l,
        _ => r,
    };
    Ok(Operands::Result(result))
}

fn bit_op(op: BinOp, l: &Value, r: &Value) -> Result<Value, String> {
    if let (BinOp::Shl | BinOp::Shr, Value::Complex(re, im)) = (op, l) {
        let mut parts = [Num::zero(), Num::zero()];
        for (shifted, part) in parts.iter_mut().zip([re, im]) {
            *shifted = bit_op(op, &Value::Number(part.clone()), r)?
                .as_number()?
                .clone();
        }
        let [re, im] = parts;
        return Ok(match im.is_zero() {
            true => Value::Number(re),
            false => Value::Complex(re, im),
        });
    }
    let (l, r) = (l.as_number()?, r.as_number()?);
    if !l.is_integer() || !r.is_integer() {
        return Err("bit operators need integers".to_string());
    }
    let (a, b) = (l.to_integer(), r.to_integer());
    let result = match op {
        BinOp::BitAnd => a & b,
        BinOp::BitOr => a | b,
        BinOp::BitXor => a ^ b,
        BinOp::AndNot => a & !b,
        _ => {
            let count = b.to_i64().ok_or("shift count out of range")?;
            let left = if op == BinOp::Shl {
                count
            } else {
                count.checked_neg().ok_or("shift count out of range")?
            };
            if left > MAX_SHIFT {
                return Err("shift count out of range".to_string());
            }
            let magnitude = a.magnitude();
            let shifted = if left >= 0 {
                magnitude << left as u64
            } else {
                magnitude >> left.unsigned_abs()
            };
            num_bigint::BigInt::from_biguint(a.sign(), shifted)
        }
    };
    Ok(Value::Number(Num::from_integer(result)))
}
