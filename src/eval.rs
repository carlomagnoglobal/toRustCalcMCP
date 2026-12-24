//! Tree-walking evaluator.

use crate::builtins;
use crate::config::Config;
use crate::number::{self, Num};
use crate::parser::{BinOp, Expr, UnOp};
use crate::value::Value;
use num_traits::{ToPrimitive, Zero};
use std::collections::HashMap;

/// What an `fopen` mode allows.
#[derive(Clone, Copy, Debug)]
pub struct FileMode {
    pub write: bool,
    pub append: bool,
}

pub type BuiltinFn = fn(&mut Interp, &[Value]) -> Result<Value, String>;

/// Pending non-local exit from a block or loop.
pub enum Flow {
    Return(Value),
    Break,
    Continue,
}

/// Deepest allowed nesting of user function calls, to avoid stack overflow.
const MAX_CALL_DEPTH: usize = 512;

/// Most lines kept from `print` inside blocks, so a runaway loop stays bounded.
const MAX_OUTPUT_LINES: usize = 100_000;

pub struct Interp {
    pub cfg: Config,
    pub global_vars: HashMap<String, Value>,
    pub scope_stack: Vec<HashMap<String, Value>>, // Stack of local scopes
    pub builtins: HashMap<String, BuiltinFn>,
    pub rng_seed: u64,                        // Seed for RNG (LCG-style)
    pub error_count: i64,                     // Number of errors occurred
    pub error_max: i64,                       // Max errors before stopping (0 = unlimited)
    pub last_errno: i64,                      // Last error code
    pub error_messages: HashMap<i64, String>, // Error code to message mapping
    pub open_files: Vec<(String, u64)>,       // File path and current position for each fd
    pub file_modes: Vec<FileMode>,            // How each of `open_files` was opened
    pub next_fd: i64,                         // Next available file descriptor
    pub memory_blocks: HashMap<i64, Vec<u8>>, // Allocated memory blocks (id -> data)
    pub next_block_id: i64,                   // Next block ID to allocate
    pub eval_stack: Vec<Value>,               // Evaluation stack for push/pop
    pub argv_vec: Vec<String>,                // Command-line arguments
    pub current_cmd: String,                  // Current command buffer
    pub flow: Option<Flow>,                   // Pending return/break/continue
    pub output: Vec<String>,                  // Text printed inside blocks
}

impl Default for Interp {
    fn default() -> Self {
        let mut it = Interp {
            cfg: Config::default(),
            global_vars: HashMap::new(),
            scope_stack: Vec::new(),
            builtins: HashMap::new(),
            rng_seed: 1, // Default seed
            error_count: 0,
            error_max: 0, // 0 = unlimited
            last_errno: 0,
            error_messages: HashMap::new(),
            open_files: Vec::new(),
            file_modes: Vec::new(),
            next_fd: 3, // 0=stdin, 1=stdout, 2=stderr
            memory_blocks: HashMap::new(),
            next_block_id: 1, // Block IDs start at 1
            eval_stack: Vec::new(),
            argv_vec: Vec::new(),
            current_cmd: String::new(),
            flow: None,
            output: Vec::new(),
        };
        builtins::register(&mut it.builtins);
        it
    }
}

/// Whether a statement only assigns. As in calc, such a statement prints
/// nothing and its value does not become `.`.
fn is_assignment(expr: &Expr) -> bool {
    match expr {
        Expr::Assign(..) | Expr::Step(..) => true,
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
        // Only the current function's locals are visible, not the caller's.
        if let Some(v) = self.scope_stack.last().and_then(|s| s.get(name)) {
            return Some(v.clone());
        }
        // Check global scope; `.` is null until a line leaves a value.
        self.global_vars
            .get(name)
            .cloned()
            .or_else(|| (name == ".").then_some(Value::Null))
    }

    // Set a variable in the current scope
    fn set_var(&mut self, name: String, value: Value) {
        let is_global = self.global_vars.contains_key(&name);
        if let Some(scope) = self
            .scope_stack
            .last_mut()
            .filter(|s| !is_global || s.contains_key(&name))
        {
            scope.insert(name, value);
        } else {
            self.global_vars.insert(name, value);
        }
    }

    /// Remove the named user functions, or all of them when `names` is empty.
    fn undefine_functions(&mut self, names: &[String]) {
        self.global_vars.retain(|name, value| {
            !matches!(value, Value::Function(..)) || !(names.is_empty() || names.contains(name))
        });
    }

    pub fn eval_str(&mut self, src: &str) -> Result<Value, String> {
        Ok(self.eval_all(src)?.pop().unwrap_or(Value::Null))
    }

    pub fn eval_all(&mut self, src: &str) -> Result<Vec<Value>, String> {
        Ok(self.run(src)?.into_iter().map(|(value, _)| value).collect())
    }

    /// The values a calculator shows for `src`: assignments are left out.
    pub fn eval_shown(&mut self, src: &str) -> Result<Vec<Value>, String> {
        let values = self.run(src)?.into_iter();
        Ok(values.filter_map(|(v, shown)| shown.then_some(v)).collect())
    }

    /// Evaluate each statement, noting whether its value is to be shown.
    fn run(&mut self, src: &str) -> Result<Vec<(Value, bool)>, String> {
        let stmts = crate::parser::parse(src)?;
        let mut out = Vec::with_capacity(stmts.len());
        let mut last = None;
        for s in stmts {
            let value = self.eval(&s);
            // A `return` outside a function ends that statement only.
            let value = match self.flow.take() {
                Some(Flow::Return(v)) => value.map(|_| v),
                _ => value,
            }?;
            let shown = !is_assignment(&s);
            if shown && !matches!(value, Value::Null) {
                last = Some(value.clone());
            }
            out.push((value, shown));
        }
        // As in calc, `.` changes once the whole line has run.
        if let Some(value) = last {
            self.global_vars.insert(".".to_string(), value);
        }
        Ok(out)
    }

    pub fn eval_render(&mut self, src: &str) -> Result<String, String> {
        self.output.clear();
        let vals = self.eval_shown(src)?;
        let mut lines = std::mem::take(&mut self.output);
        lines.extend(vals.iter().map(|v| v.render(&self.cfg)));
        let lines: Vec<String> = lines.into_iter().filter(|s| !s.is_empty()).collect();
        Ok(lines.join("\n"))
    }

    /// Call a function value (user-defined) with the given arguments.
    /// Used by builtins like select/forall/modify that take a function argument.
    pub fn call_value(&mut self, func: &Value, args: &[Value]) -> Result<Value, String> {
        match func {
            Value::Function(params, body) => {
                if params.len() != args.len() {
                    return Err(format!(
                        "function expects {} args, got {}",
                        params.len(),
                        args.len()
                    ));
                }
                self.apply(params, body, args)
            }
            _ => Err("not a function".to_string()),
        }
    }

    /// Run a function body in a new scope; the caller has checked the arity.
    fn apply(&mut self, params: &[String], body: &Expr, args: &[Value]) -> Result<Value, String> {
        if self.scope_stack.len() >= MAX_CALL_DEPTH {
            return Err("recursion too deep".to_string());
        }
        let local_scope = params.iter().cloned().zip(args.iter().cloned()).collect();
        self.scope_stack.push(local_scope);
        let result = self.eval(body);
        self.scope_stack.pop();
        match self.flow.take() {
            Some(Flow::Return(v)) => result.map(|_| v),
            _ => result,
        }
    }

    /// `quomod(x, y, q, r[, rnd])`: store the quotient and remainder in the
    /// variables `q` and `r`; 1 if the remainder is nonzero.
    fn quomod_into(&mut self, args: &[Expr]) -> Result<Value, String> {
        let (x, y, q, r, rnd) = match args {
            [x, y, Expr::Var(q), Expr::Var(r)] => (x, y, q, r, None),
            [x, y, Expr::Var(q), Expr::Var(r), rnd] => (x, y, q, r, Some(rnd)),
            _ => return Err("quomod: expected (x, y, q, r[, rnd])".to_string()),
        };
        let x = self.eval(x)?.as_number()?.clone();
        let y = self.eval(y)?.as_number()?.clone();
        let mode = match rnd {
            Some(e) => {
                let mode = self.eval(e)?.as_number()?.clone();
                if !mode.is_integer() {
                    return Err("quomod: rnd must be an integer".to_string());
                }
                (mode.to_integer() & num_bigint::BigInt::from(31))
                    .to_u8()
                    .ok_or("quomod: bad rnd")?
            }
            None => 0,
        };
        // calc rounds the quotient by the same rules as `appr`.
        let (quotient, remainder) = if y.is_zero() {
            (Num::zero(), x)
        } else {
            let quotient = number::appr(&x, &y, mode) / &y;
            let remainder = x - &quotient * &y;
            (quotient, remainder)
        };
        let inexact = !remainder.is_zero();
        self.set_var(q.clone(), Value::Number(quotient));
        self.set_var(r.clone(), Value::Number(remainder));
        Ok(Value::boolean(inexact))
    }

    /// Evaluate a statement inside a block or loop, keeping what it prints.
    fn exec(&mut self, stmt: &Expr) -> Result<Value, String> {
        let value = self.eval(stmt)?;
        if let (Expr::Print(_), Value::Str(text)) = (stmt, &value) {
            if self.output.len() < MAX_OUTPUT_LINES {
                self.output.push(text.clone());
            }
            return Ok(Value::Null);
        }
        Ok(value)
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
            Some(Flow::Return(_)) => true,
            None => false,
        }
    }

    fn truthy(&mut self, cond: &Expr) -> Result<bool, String> {
        Ok(is_true(&self.eval(cond)?))
    }

    pub fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        match e {
            Expr::Number(s) => {
                let (digits, imaginary) = match s.strip_suffix('i') {
                    Some(digits) => (digits, true),
                    None => (s.as_str(), false),
                };
                // As in calc, a leading zero marks an octal integer.
                let octal = digits.len() > 1
                    && digits.starts_with('0')
                    && digits.bytes().all(|b| b.is_ascii_digit());
                let value = if octal {
                    num_bigint::BigInt::parse_bytes(digits.as_bytes(), 8).map(Num::from_integer)
                } else {
                    number::parse_number(digits)
                };
                let n = value.ok_or_else(|| format!("invalid number literal: {s}"))?;
                Ok(if imaginary && !n.is_zero() {
                    Value::Complex(Num::zero(), n)
                } else {
                    Value::Number(n)
                })
            }
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Var(name) => self
                .get_var(name)
                .ok_or_else(|| format!("undefined variable: {name}")),
            Expr::Assign(name, rhs) => {
                let v = self.eval(rhs)?;
                self.set_var(name.clone(), v.clone());
                Ok(v)
            }
            Expr::Unary(op, inner) => {
                let v = self.eval(inner)?;
                Ok(match op {
                    UnOp::Not => Value::boolean(!is_true(&v)),
                    UnOp::Neg => match v {
                        Value::Number(n) => Value::Number(-n),
                        Value::Complex(r, i) => Value::Complex(-r, -i),
                        _ => return Err("not a number".to_string()),
                    },
                    UnOp::Pos => match v {
                        Value::Number(n) => Value::Number(n),
                        Value::Complex(r, i) => Value::Complex(r, i),
                        _ => return Err("not a number".to_string()),
                    },
                })
            }
            Expr::Binary(op, l, r) => self.eval_binary(*op, l, r),
            Expr::Call(name, args)
                if name == "quomod" && args.len() >= 4 && self.get_var(name).is_none() =>
            {
                self.quomod_into(args)
            }
            Expr::Call(name, args) => {
                let argv: Vec<Value> = args
                    .iter()
                    .map(|a| self.eval(a))
                    .collect::<Result<_, _>>()?;
                // Check if it's a user-defined function first
                if let Some(Value::Function(params, body)) = self.get_var(name) {
                    if params.len() != argv.len() {
                        return Err(format!(
                            "{}() expects {} args, got {}",
                            name,
                            params.len(),
                            argv.len()
                        ));
                    }
                    return self.apply(&params, &body, &argv);
                }
                // Otherwise look for builtin
                let Some(f) = self.builtins.get(name).copied() else {
                    return Err(format!("undefined function: {name}()"));
                };
                builtins::call(self, name, f, &argv)
            }
            Expr::Define(name, params, body) => {
                let func = Value::Function(params.clone(), std::rc::Rc::new((**body).clone()));
                self.set_var(name.clone(), func);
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
            Expr::Block(stmts) => {
                let mut result = Value::Null;
                for stmt in stmts {
                    result = self.exec(stmt)?;
                    if self.flow.is_some() {
                        break;
                    }
                }
                Ok(result)
            }
            Expr::Undefine(names) => {
                // As in calc, naming something that is not a function is harmless.
                self.undefine_functions(names);
                Ok(Value::Null)
            }
            Expr::Local(names) | Expr::Global(names) => {
                for (name, init) in names {
                    let value = match init {
                        Some(e) => Some(self.eval(e)?),
                        None => None,
                    };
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
                    Some(e) => self.eval(e)?,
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
                    .ok_or_else(|| format!("undefined variable: {name}"))?;
                let step = Num::from_integer(num_bigint::BigInt::from(*delta));
                let new = Value::Number(old.as_number()? + step);
                self.set_var(name.clone(), new.clone());
                Ok(if *prefix { new } else { old })
            }
            Expr::Print(args) => {
                let values: Vec<Value> = args
                    .iter()
                    .map(|a| self.eval(a))
                    .collect::<Result<_, _>>()?;
                let mut output = Vec::new();
                for v in values.iter().filter(|v| !matches!(v, Value::Null)) {
                    output.push(v.render(&self.cfg));
                }
                Ok(Value::Str(output.join(" ")))
            }
            Expr::Index(list_expr, index_expr) => {
                let list_val = self.eval(list_expr)?;
                let index_val = self.eval(index_expr)?;

                match list_val {
                    Value::List(items) => {
                        let idx_num = index_val.as_number()?;
                        if !idx_num.is_integer() {
                            return Err("index must be an integer".to_string());
                        }
                        let idx = idx_num.numer();
                        let idx_i64 = idx.to_i64().ok_or("index out of range".to_string())?;
                        let idx_usize = if idx_i64 < 0 {
                            // Negative indexing: -1 is last element
                            let len = items.len() as i64;
                            (len + idx_i64) as usize
                        } else {
                            idx_i64 as usize
                        };

                        items
                            .get(idx_usize)
                            .cloned()
                            .ok_or("index out of bounds".to_string())
                    }
                    _ => Err("cannot index non-list value".to_string()),
                }
            }
        }
    }

    fn eval_binary(&mut self, op: BinOp, l: &Expr, r: &Expr) -> Result<Value, String> {
        let lv = self.eval(l)?;
        // As in calc, `||` and `&&` short-circuit and yield an operand.
        match op {
            BinOp::Or if is_true(&lv) => return Ok(lv),
            BinOp::And if !is_true(&lv) => return Ok(lv),
            BinOp::Or | BinOp::And => return self.eval(r),
            _ => {}
        }
        let rv = self.eval(r)?;

        if matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::Shl | BinOp::Shr) {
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
            BinOp::Add => Value::Complex(&lr + &rr, &li + &ri),
            BinOp::Sub => Value::Complex(&lr - &rr, &li - &ri),
            BinOp::Mul => {
                // (a+bi)(c+di) = (ac-bd) + (ad+bc)i
                let real = &lr * &rr - &li * &ri;
                let imag = &lr * &ri + &li * &rr;
                Value::Complex(real, imag)
            }
            BinOp::Div => {
                // (a+bi)/(c+di) = ((ac+bd) + (bc-ad)i) / (c^2 + d^2)
                if rr.is_zero() && ri.is_zero() {
                    return Err("division by zero".into());
                }
                let denom = &rr * &rr + &ri * &ri;
                let real = (&lr * &rr + &li * &ri) / &denom;
                let imag = (&li * &rr - &lr * &ri) / &denom;
                Value::Complex(real, imag)
            }
            BinOp::Pow => {
                // For now, only support integer/real powers, not general complex powers
                if !ri.is_zero() || !rr.is_integer() {
                    return Err("complex exponentiation not supported".to_string());
                }
                if li.is_zero() {
                    Value::Number(number::pow(&lr, &rr)?)
                } else {
                    return Err("complex base exponentiation not supported".to_string());
                }
            }
            BinOp::And | BinOp::Or | BinOp::BitAnd | BinOp::BitOr | BinOp::Shl | BinOp::Shr => {
                unreachable!("handled above")
            }
            BinOp::IntDiv | BinOp::Mod => {
                if !li.is_zero() || !ri.is_zero() {
                    return Err("// and % are not supported for complex numbers".to_string());
                }
                Value::Number(divide(op, &lr, &rr))
            }
            BinOp::Eq => Value::boolean(lr == rr && li == ri),
            BinOp::Ne => Value::boolean(lr != rr || li != ri),
            BinOp::Lt => {
                if !li.is_zero() || !ri.is_zero() {
                    return Err("comparison not defined for complex numbers".to_string());
                }
                Value::boolean(lr < rr)
            }
            BinOp::Le => {
                if !li.is_zero() || !ri.is_zero() {
                    return Err("comparison not defined for complex numbers".to_string());
                }
                Value::boolean(lr <= rr)
            }
            BinOp::Gt => {
                if !li.is_zero() || !ri.is_zero() {
                    return Err("comparison not defined for complex numbers".to_string());
                }
                Value::boolean(lr > rr)
            }
            BinOp::Ge => {
                if !li.is_zero() || !ri.is_zero() {
                    return Err("comparison not defined for complex numbers".to_string());
                }
                Value::boolean(lr >= rr)
            }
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

    pub fn epsilon(&self) -> Num {
        self.cfg.epsilon.clone()
    }
}

/// `//` and `%` with calc's default rounding: the quotient truncates toward
/// zero, the remainder takes the sign of the divisor, and dividing by zero
/// gives a zero quotient.
fn divide(op: BinOp, x: &Num, y: &Num) -> Num {
    if y.is_zero() {
        return if op == BinOp::Mod {
            x.clone()
        } else {
            Num::zero()
        };
    }
    let q = x / y;
    if op == BinOp::IntDiv {
        q.trunc()
    } else {
        x - y * q.floor()
    }
}

/// Largest left shift, so that a typo cannot exhaust memory.
const MAX_SHIFT: i64 = 1 << 24;

/// Integer `&`, `|`, `<<`, `>>`. Negative values are two's complement for
/// `&`/`|`; shifts move the magnitude and keep the sign, as in calc.
fn bit_op(op: BinOp, l: &Value, r: &Value) -> Result<Value, String> {
    let (l, r) = (l.as_number()?, r.as_number()?);
    if !l.is_integer() || !r.is_integer() {
        return Err("bit operators need integers".to_string());
    }
    let (a, b) = (l.to_integer(), r.to_integer());
    let result = match op {
        BinOp::BitAnd => a & b,
        BinOp::BitOr => a | b,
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

fn is_true(value: &Value) -> bool {
    match value {
        Value::Number(n) => !n.is_zero(),
        Value::Null => false,
        _ => true,
    }
}
