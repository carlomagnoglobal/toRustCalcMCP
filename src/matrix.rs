//! `mat` and `obj` values: their shape, arithmetic, printing and builtins.

use crate::builtins;
use crate::config::Config;
use crate::eval::Interp;
use crate::number::Num;
use crate::parser::{BinOp, UnOp};
use crate::value::Assoc;
use crate::value::Value;
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};
use std::rc::Rc;

/// Most elements a matrix may hold, counting those of nested matrices.
pub const MAX_ELEMENTS: usize = 1_000_000;

/// Most indices a matrix may have, as calc.
pub const MAX_DIMENSIONS: usize = 4;

/// A matrix: inclusive index bounds and the elements in index order.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub dims: Vec<(i64, i64)>,
    pub data: Vec<Value>,
}

/// An object type made by `obj name {a, b}`.
#[derive(Debug, PartialEq)]
pub struct ObjType {
    /// How many types were defined before this one.
    pub index: usize,
    pub name: String,
    pub fields: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub kind: Rc<ObjType>,
    pub values: Vec<Value>,
}

fn extent((low, high): (i64, i64)) -> usize {
    (high - low + 1) as usize
}

impl Matrix {
    /// A one-dimensional matrix indexed from zero.
    pub fn vector(data: Vec<Value>) -> Matrix {
        Matrix {
            dims: vec![(0, data.len() as i64 - 1)],
            data,
        }
    }

    /// Position in `data` of the element with these indices.
    pub fn offset(&self, indices: &[i64]) -> Result<usize, String> {
        if indices.len() != self.dims.len() {
            return Err("wrong number of matrix indices".to_string());
        }
        let mut at = 0;
        for (&i, &(low, high)) in indices.iter().zip(&self.dims) {
            if i < low || i > high {
                return Err("index out of bounds".to_string());
            }
            at = at * extent((low, high)) + (i - low) as usize;
        }
        Ok(at)
    }

    /// The indices of the element at `at`.
    fn indices(&self, mut at: usize) -> Vec<i64> {
        let mut out = vec![0; self.dims.len()];
        for (slot, &(low, high)) in out.iter_mut().zip(&self.dims).rev() {
            let size = extent((low, high));
            *slot = low + (at % size) as i64;
            at /= size;
        }
        out
    }

    fn map(&self, f: impl FnMut(&Value) -> Result<Value, String>) -> Result<Matrix, String> {
        Ok(Matrix {
            dims: self.dims.clone(),
            data: self.data.iter().map(f).collect::<Result<_, _>>()?,
        })
    }

    /// Whether this is two-dimensional with as many rows as columns.
    fn square_side(&self) -> Option<usize> {
        match self.dims[..] {
            [r, c] if extent(r) == extent(c) => Some(extent(r)),
            _ => None,
        }
    }
}

/// Whether a value counts as true: an aggregate does if any element does.
pub fn is_true(value: &Value) -> bool {
    match value {
        Value::Block(b) => b.bytes().iter().any(|&x| x != 0),
        Value::Pointer(_) | Value::Literal(_) => true,
        Value::Number(n) => !n.is_zero(),
        Value::Null => false,
        Value::Str(s) => s.chars().any(|c| c != '\0'),
        Value::Matrix(m) => m.data.iter().any(is_true),
        Value::List(items) => items.iter().any(is_true),
        Value::Hash(map) => !map.is_empty(),
        Value::Guarded(inner) => is_true(&inner.0),
        Value::Object(o) => o.values.iter().any(is_true),
        _ => true,
    }
}

fn number(n: i64) -> Value {
    Value::Number(Num::from_integer(BigInt::from(n)))
}

fn wrap(m: Matrix) -> Value {
    Value::Matrix(Rc::new(m))
}

// ---- printing --------------------------------------------------------------

fn counts(total: usize, data: &[Value]) -> String {
    // As calc, only a number that is zero counts as zero here.
    let nonzero = data
        .iter()
        .filter(|v| !matches!(v, Value::Number(n) if n.is_zero()))
        .count();
    let plural = if total == 1 { "" } else { "s" };
    format!("({total} element{plural}, {nonzero} nonzero)")
}

fn matrix_header(m: &Matrix) -> String {
    format!("mat [{}] {}", ranges(m), counts(m.data.len(), &m.data))
}

/// The dimensions of a matrix as `mat` takes them: `3,1:4`.
pub fn ranges(m: &Matrix) -> String {
    let ranges: Vec<String> = m
        .dims
        .iter()
        .map(|&(low, high)| match low {
            0 => (high + 1).to_string(),
            _ => format!("{low}:{high}"),
        })
        .collect();
    ranges.join(",")
}

/// One element of a listing; nested matrices and lists are only summarised.
fn element_text(v: &Value, cfg: &Config) -> String {
    if let Some(text) = cfg.printed.get(&std::ptr::from_ref(v)) {
        return text.clone();
    }
    match v {
        Value::Null => "NULL".to_string(),
        Value::Str(s) => format!("\"{}\"", s.split('\0').next().unwrap_or_default()),
        Value::Matrix(m) => matrix_header(m),
        Value::List(items) => format!("list {}", counts(items.len(), items)),
        Value::Hash(map) => assoc_header(map),
        other => other.render(cfg),
    }
}

fn assoc_header(map: &Assoc) -> String {
    let plural = if map.len() == 1 { "" } else { "s" };
    format!("assoc ({} element{plural})", map.len())
}

/// The header and as many lines of a listing as `config("maxprint")` allows.
fn listing(header: String, lines: impl ExactSizeIterator<Item = String>, most: usize) -> String {
    if most == 0 {
        return header;
    }
    let total = lines.len();
    let mut out = vec![header];
    out.extend(lines.take(most));
    if total > most {
        out.push("  ...".to_string());
    }
    if total > 0 {
        out[0].push(':');
    }
    out.join("\n")
}

/// calc's listing of a matrix.
pub fn matrix_text(m: &Matrix, cfg: &Config) -> String {
    let lines = m.data.iter().enumerate().map(|(at, value)| {
        let indices: Vec<String> = m.indices(at).iter().map(i64::to_string).collect();
        format!("  [{}] = {}", indices.join(","), element_text(value, cfg))
    });
    listing(matrix_header(m), lines, cfg.maxprint)
}

/// calc's listing of a list.
pub fn list_text(items: &[Value], cfg: &Config) -> String {
    let lines = items
        .iter()
        .enumerate()
        .map(|(at, value)| format!("\t[[{at}]] = {}", element_text(value, cfg)));
    listing(
        format!("list {}", counts(items.len(), items)),
        lines,
        cfg.maxprint,
    )
}

/// calc's listing of an association, in its own order.
pub fn assoc_text(map: &Assoc, cfg: &Config) -> String {
    if cfg.maxprint == 0 {
        return assoc_header(map);
    }
    // calc shows the indices as fractions.
    let exact = Config {
        mode: crate::config::Mode::Frac,
        ..cfg.clone()
    };
    let mut out = vec![format!("  {}:", assoc_header(map))];
    out.extend(map.iter().take(cfg.maxprint).map(|(key, value)| {
        let indices = key.iter().map(|k| element_text(&k.value(), &exact));
        let indices: Vec<String> = indices.collect();
        format!("  [{}] = {}", indices.join(","), element_text(value, cfg))
    }));
    if map.len() > cfg.maxprint {
        out.push("  ...".to_string());
    }
    out.join("\n")
}

/// calc's listing of its settings, one to a line.
pub fn settings_text(settings: &Assoc, cfg: &Config) -> String {
    let own = |item: &&&str| !matches!(**item, "ibase" | "obase");
    let lines = crate::builtins::CONFIG_ITEMS
        .iter()
        .filter(own)
        .map(|item| {
            let value = settings.get(&[crate::value::Atom::Str(item.to_string())]);
            let text = value.map_or(String::new(), |v| element_text(v, cfg));
            format!("{item:<16}{text}")
        });
    lines.collect::<Vec<_>>().join("\n")
}

pub fn object_text(o: &Object, cfg: &Config) -> String {
    let values: Vec<String> = o.values.iter().map(|v| element_text(v, cfg)).collect();
    format!("obj {} {{{}}}", o.kind.name, values.join(", "))
}

// ---- object operators ------------------------------------------------------

/// The type name of the first object among `values`.
fn object_type(values: &[&Value]) -> Option<String> {
    values.iter().find_map(|v| match v {
        Value::Object(o) => Some(o.kind.name.clone()),
        _ => None,
    })
}

/// Call the user's `type_op` function, if defined, with as many of `args` as it
/// takes; missing ones are null.
pub fn user_op(it: &mut Interp, op: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let kind = object_type(&args.iter().collect::<Vec<_>>())?;
    let function = it.function(&format!("{kind}_{op}"))?;
    let Value::Function(params, _) = &function else {
        return None;
    };
    let mut args = args.to_vec();
    args.resize(params.len(), Value::Null);
    Some(it.call_value(&function, &args))
}

/// The function that `op` of these objects needs, or calc's complaint.
pub fn required(it: &mut Interp, op: &str, args: &[Value]) -> Result<Value, String> {
    user_op(it, op, args).unwrap_or_else(|| {
        let kind = object_type(&args.iter().collect::<Vec<_>>()).unwrap_or_default();
        Err(format!("Function \"{kind}_{op}\" is undefined"))
    })
}

/// Whether a failure is one of those that end the statement in calc, and give
/// no error value.
pub fn is_final(message: &str) -> bool {
    message.starts_with("Incompatible ")
        || message.starts_with("Matrix ")
        || message.starts_with("Raising ")
        || message.starts_with("Function \"")
}

/// A binary operator with an object operand.
pub fn object_binary(it: &mut Interp, op: BinOp, l: Value, r: Value) -> Result<Value, String> {
    let args = [l, r];
    let name = match op {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::IntDiv => "quo",
        BinOp::Mod => "mod",
        BinOp::BitAnd => "and",
        BinOp::BitXor => "xor",
        BinOp::AndNot => "setminus",
        BinOp::AbsDiff => "abs",
        BinOp::BitOr => "or",
        BinOp::Shl | BinOp::Shr => "shift",
        BinOp::Eq | BinOp::Ne => {
            let differ = match user_op(it, "cmp", &args) {
                Some(result) => is_true(&result?),
                None => args[0] != args[1],
            };
            return Ok(Value::boolean(differ == (op == BinOp::Ne)));
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let order = required(it, "rel", &args)?;
            let order = order.as_number()?;
            return Ok(Value::boolean(match op {
                BinOp::Lt => order.is_negative(),
                BinOp::Le => !order.is_positive(),
                BinOp::Gt => order.is_positive(),
                _ => !order.is_negative(),
            }));
        }
        BinOp::Pow => return object_power(it, args),
        BinOp::And | BinOp::Or => return Err("unsupported object operator".to_string()),
    };
    let [l, mut r] = args;
    if op == BinOp::Shr {
        r = it.unary_value(UnOp::Neg, r)?;
    }
    required(it, name, &[l, r])
}

/// `x^n` through `xx_pow`, else by repeated multiplication.
fn object_power(it: &mut Interp, args: [Value; 2]) -> Result<Value, String> {
    if let Some(result) = user_op(it, "pow", &args) {
        return result;
    }
    let [mut base, exponent] = args;
    let exponent = exponent.as_number()?;
    let n = exponent
        .is_integer()
        .then(|| exponent.to_integer())
        .and_then(|n| n.to_i64())
        .filter(|n| n.unsigned_abs() <= 1_000_000)
        .ok_or("object power needs a small integer exponent")?;
    if n < 0 {
        base = required(it, "inv", &[base])?;
    }
    if n == 0 {
        return user_op(it, "one", &[base]).unwrap_or_else(|| Ok(number(1)));
    }
    let mut result = base.clone();
    for bit in (0..63 - n.unsigned_abs().leading_zeros()).rev() {
        result = match user_op(it, "square", std::slice::from_ref(&result)) {
            Some(square) => square?,
            None => required(it, "mul", &[result.clone(), result])?,
        };
        if n.unsigned_abs() >> bit & 1 == 1 {
            result = required(it, "mul", &[result, base.clone()])?;
        }
    }
    Ok(result)
}

// ---- matrix operators ------------------------------------------------------

fn same_shape(a: &Matrix, b: &Matrix) -> bool {
    a.dims.len() == b.dims.len()
        && a.dims
            .iter()
            .zip(&b.dims)
            .all(|(&x, &y)| extent(x) == extent(y))
}

/// The bounds of `a + b` or `a - b`: those of `b` where `a` starts at zero.
fn joined_bounds(a: &Matrix, b: &Matrix, what: &str) -> Result<Vec<(i64, i64)>, String> {
    if a.dims.len() != b.dims.len() {
        return Err(format!("Incompatible matrix dimensions for {what}"));
    }
    let pairs = a.dims.iter().zip(&b.dims);
    let bounds = pairs.map(|(&x, &y)| {
        let differ = x.0 != 0 && y.0 != 0 && x.0 != y.0;
        let from = if x.0 != 0 { x.0 } else { y.0 };
        (!differ && extent(x) == extent(y)).then_some((from, from + x.1 - x.0))
    });
    let bounds: Option<Vec<_>> = bounds.collect();
    bounds.ok_or_else(|| format!("Incompatible matrix bounds for {what}"))
}

/// Element-wise `a op b` of equally shaped matrices, indexed as `a`.
fn zip(it: &mut Interp, op: BinOp, a: &Matrix, b: &Matrix) -> Result<Matrix, String> {
    let data = a
        .data
        .iter()
        .zip(&b.data)
        .map(|(x, y)| it.binary_values(op, x.clone(), y.clone()))
        .collect::<Result<_, _>>()?;
    Ok(Matrix {
        dims: a.dims.clone(),
        data,
    })
}

/// The sum of the products of corresponding pairs.
fn sum_products<'a>(
    it: &mut Interp,
    pairs: impl Iterator<Item = (&'a Value, &'a Value)>,
) -> Result<Value, String> {
    let mut sum: Option<Value> = None;
    for (x, y) in pairs {
        let product = it.binary_values(BinOp::Mul, x.clone(), y.clone())?;
        sum = Some(match sum {
            Some(s) => it.binary_values(BinOp::Add, s, product)?,
            None => product,
        });
    }
    Ok(sum.unwrap_or_else(|| number(0)))
}

fn multiply(it: &mut Interp, a: &Matrix, b: &Matrix) -> Result<Matrix, String> {
    let incompatible = |what: &str| Err(format!("Incompatible bounds for {what}"));
    match (&a.dims[..], &b.dims[..]) {
        (&[rows, inner], &[inner2, columns]) => {
            if extent(inner) != extent(inner2) {
                return incompatible("2D * 2D matrix mul");
            }
            let (m, n, p) = (extent(rows), extent(inner), extent(columns));
            if m.saturating_mul(p) > MAX_ELEMENTS {
                return Err("matrix too large".to_string());
            }
            let mut data = Vec::with_capacity(m * p);
            for i in 0..m {
                for j in 0..p {
                    let pairs = (0..n).map(|k| (&a.data[i * n + k], &b.data[k * p + j]));
                    data.push(sum_products(it, pairs)?);
                }
            }
            Ok(Matrix {
                dims: vec![rows, columns],
                data,
            })
        }
        (&[x], &[y]) if extent(x) == extent(y) => zip(it, BinOp::Mul, a, b),
        // A vector scales the rows or columns of a matrix.
        (&[x], &[rows, columns]) if extent(x) == extent(rows) => {
            let width = extent(columns);
            let data = b
                .data
                .iter()
                .enumerate()
                .map(|(at, v)| it.binary_values(BinOp::Mul, a.data[at / width].clone(), v.clone()))
                .collect::<Result<_, _>>()?;
            Ok(Matrix {
                dims: b.dims.clone(),
                data,
            })
        }
        (&[_, columns], &[y]) if extent(columns) == extent(y) => {
            let width = extent(columns);
            let data = a
                .data
                .iter()
                .enumerate()
                .map(|(at, v)| it.binary_values(BinOp::Mul, v.clone(), b.data[at % width].clone()))
                .collect::<Result<_, _>>()?;
            Ok(Matrix {
                dims: a.dims.clone(),
                data,
            })
        }
        ([_], [_]) => incompatible("1D * 1D  matmul"),
        ([_], [_, _]) => incompatible("1D * 2D matmul"),
        ([_, _], [_]) => incompatible("2D * 1D matmul"),
        _ => Err("Matrix dimensions not compatible for mul".to_string()),
    }
}

/// A binary operator with a matrix operand.
pub fn matrix_binary(it: &mut Interp, op: BinOp, l: Value, r: Value) -> Result<Value, String> {
    match (op, l, r) {
        (BinOp::Eq | BinOp::Ne, l, r) => {
            let equal = match (&l, &r) {
                (Value::Matrix(a), Value::Matrix(b)) => same_shape(a, b) && a.data == b.data,
                _ => false,
            };
            Ok(Value::boolean(equal == (op == BinOp::Eq)))
        }
        (BinOp::Add | BinOp::Sub, Value::Matrix(a), Value::Matrix(b)) => {
            let what = if op == BinOp::Add { "add" } else { "sub" };
            let dims = joined_bounds(&a, &b, what)?;
            let joined = zip(it, op, &a, &b)?;
            Ok(wrap(Matrix { dims, ..joined }))
        }
        (BinOp::Mul, Value::Matrix(a), Value::Matrix(b)) => multiply(it, &a, &b).map(wrap),
        (BinOp::Pow, Value::Matrix(a), r) => power(it, &a, r.as_number()?).map(wrap),
        (
            BinOp::Mul | BinOp::Div | BinOp::IntDiv | BinOp::Mod | BinOp::Shl | BinOp::Shr,
            Value::Matrix(a),
            r,
        ) if !matches!(r, Value::Matrix(_)) => a
            .map(|x| it.binary_values(op, x.clone(), r.clone()))
            .map(wrap),
        (BinOp::Mul, l, Value::Matrix(b)) => b
            .map(|x| it.binary_values(op, l.clone(), x.clone()))
            .map(wrap),
        _ => Err("unsupported matrix operation".to_string()),
    }
}

fn identity(dims: &[(i64, i64)], side: usize) -> Matrix {
    Matrix {
        dims: dims.to_vec(),
        data: (0..side * side)
            .map(|at| number((at / side == at % side) as i64))
            .collect(),
    }
}

/// An integer power: of a square matrix, or of each element of a vector.
fn power(it: &mut Interp, m: &Matrix, exponent: &Num) -> Result<Matrix, String> {
    if !exponent.is_integer() {
        return Err("matrix power needs an integer exponent".to_string());
    }
    let n = exponent
        .to_integer()
        .to_i64()
        .filter(|n| n.unsigned_abs() <= 1_000_000)
        .ok_or("matrix exponent out of range")?;
    if m.dims.len() < 2 {
        let e = Value::Number(exponent.clone());
        return m.map(|x| it.binary_values(BinOp::Pow, x.clone(), e.clone()));
    }
    let side = m.square_side().ok_or("matrix is not square")?;
    let mut base = if n < 0 { inverse(it, m)? } else { m.clone() };
    let mut result = identity(&m.dims, side);
    let mut left = n.unsigned_abs();
    while left > 0 {
        if left & 1 == 1 {
            result = multiply(it, &result, &base)?;
        }
        left >>= 1;
        if left > 0 {
            base = multiply(it, &base, &base)?;
        }
    }
    Ok(result)
}

/// Reduce `rows` (each of length `width`) to make the left square the identity,
/// returning the determinant of that square, or `None` if it is singular.
fn eliminate(
    it: &mut Interp,
    rows: &mut [Vec<Value>],
    width: usize,
) -> Result<Option<Value>, String> {
    let side = rows.len();
    let mut determinant = number(1);
    for col in 0..side {
        let Some(pivot) = (col..side).find(|&r| is_true(&rows[r][col])) else {
            return Ok(None);
        };
        if pivot != col {
            rows.swap(pivot, col);
            determinant = it.unary_value(UnOp::Neg, determinant)?;
        }
        let head = rows[col][col].clone();
        determinant = it.binary_values(BinOp::Mul, determinant, head.clone())?;
        for slot in &mut rows[col][col..width] {
            *slot = it.binary_values(BinOp::Div, slot.clone(), head.clone())?;
        }
        let tail = rows[col][col..width].to_vec();
        for (r, row) in rows.iter_mut().enumerate() {
            if r == col || !is_true(&row[col]) {
                continue;
            }
            let factor = row[col].clone();
            for (slot, above) in row[col..width].iter_mut().zip(&tail) {
                let part = it.binary_values(BinOp::Mul, factor.clone(), above.clone())?;
                *slot = it.binary_values(BinOp::Sub, slot.clone(), part)?;
            }
        }
    }
    Ok(Some(determinant))
}

fn determinant(it: &mut Interp, m: &Matrix) -> Result<Value, String> {
    if m.dims.len() < 2 {
        let mut product = number(1);
        for x in &m.data {
            product = it.binary_values(BinOp::Mul, product, x.clone())?;
        }
        return Ok(product);
    }
    let side = m.square_side().ok_or("det: matrix is not square")?;
    // As calc, the small cases are written out, so that elements which are
    // objects are only combined with each other.
    let term = |it: &mut Interp, factors: &[usize]| {
        let mut product = m.data[factors[0]].clone();
        for &at in &factors[1..] {
            product = it.binary_values(BinOp::Mul, product, m.data[at].clone())?;
        }
        Ok::<_, String>(product)
    };
    let (plus, minus): (&[&[usize]], &[&[usize]]) = match side {
        2 => (&[&[0, 3]], &[&[1, 2]]),
        3 => (
            &[&[0, 4, 8], &[1, 5, 6], &[2, 3, 7]],
            &[&[2, 4, 6], &[0, 5, 7], &[1, 3, 8]],
        ),
        _ => (&[], &[]),
    };
    if !plus.is_empty() {
        let mut total = term(it, plus[0])?;
        for factors in &plus[1..] {
            let next = term(it, factors)?;
            total = it.binary_values(BinOp::Add, total, next)?;
        }
        for factors in minus {
            let next = term(it, factors)?;
            total = it.binary_values(BinOp::Sub, total, next)?;
        }
        // A result that tests false is the number zero, as in calc.
        let zero = !it.test_value(&total)?;
        return Ok(if zero { number(0) } else { total });
    }
    if side > 200 {
        return Err("det: matrix too large".to_string());
    }
    let mut rows: Vec<Vec<Value>> = m.data.chunks(side).map(<[Value]>::to_vec).collect();
    Ok(eliminate(it, &mut rows, side)?.unwrap_or_else(|| number(0)))
}

fn inverse(it: &mut Interp, m: &Matrix) -> Result<Matrix, String> {
    if m.dims.len() < 2 {
        return m.map(|x| it.binary_values(BinOp::Div, number(1), x.clone()));
    }
    let side = m.square_side().ok_or("inverse: matrix is not square")?;
    if side > 200 {
        return Err("inverse: matrix too large".to_string());
    }
    let unit = identity(&m.dims, side);
    let mut rows: Vec<Vec<Value>> = m
        .data
        .chunks(side)
        .zip(unit.data.chunks(side))
        .map(|(a, b)| a.iter().chain(b).cloned().collect())
        .collect();
    eliminate(it, &mut rows, 2 * side)?.ok_or("Matrix is not invertible")?;
    Ok(Matrix {
        dims: m.dims.clone(),
        data: rows
            .into_iter()
            .flat_map(|r| r.into_iter().skip(side))
            .collect(),
    })
}

// ---- builtins --------------------------------------------------------------

fn sum(it: &mut Interp, data: &[Value]) -> Result<Value, String> {
    let mut total = number(0);
    for x in data {
        total = it.binary_values(BinOp::Add, total, x.clone())?;
    }
    Ok(total)
}

fn extreme(it: &mut Interp, data: &[Value], keep: BinOp) -> Result<Value, String> {
    let mut best = data.first().cloned().unwrap_or(Value::Null);
    for x in data.iter().skip(1) {
        if is_true(&it.binary_values(keep, x.clone(), best.clone())?) {
            best = x.clone();
        }
    }
    Ok(best)
}

fn sorted(it: &mut Interp, m: &Matrix) -> Result<Matrix, String> {
    Ok(Matrix {
        dims: m.dims.clone(),
        data: crate::builtins::in_order(it, m.data.clone())?,
    })
}

/// A builtin applied to a matrix; `None` leaves it to the ordinary one.
fn matrix_builtin(
    it: &mut Interp,
    name: &str,
    m: &Matrix,
    args: &[Value],
) -> Option<Result<Value, String>> {
    let count = args.len();
    let bound = |i: &Value| -> Result<(i64, i64), String> {
        let i = i.as_number()?.to_integer().to_usize();
        i.and_then(|i| i.checked_sub(1))
            .and_then(|i| m.dims.get(i).copied())
            .ok_or_else(|| format!("{name}: no such dimension"))
    };
    Some(match (name, count) {
        ("size", 1) => Ok(number(m.data.len() as i64)),
        ("ismat", 1) => Ok(Value::boolean(true)),
        ("matdim", 1) => Ok(number(m.dims.len() as i64)),
        ("matmin", 2) => bound(&args[1]).map(|b| number(b.0)),
        ("matmax", 2) => bound(&args[1]).map(|b| number(b.1)),
        ("matmin", 1) => extreme(it, &m.data, BinOp::Lt),
        ("matmax", 1) => extreme(it, &m.data, BinOp::Gt),
        ("min", 1) => extreme(it, &m.data, BinOp::Lt),
        ("max", 1) => extreme(it, &m.data, BinOp::Gt),
        ("matsum", 1) | ("sum", 1) => sum(it, &m.data),
        ("mattrace", 1) => match (m.dims.len(), m.square_side()) {
            (0 | 1, _) => sum(it, &m.data),
            (_, Some(side)) => {
                let diagonal: Vec<Value> = m.data.iter().step_by(side + 1).cloned().collect();
                sum(it, &diagonal)
            }
            _ => Err("mattrace: matrix is not square".to_string()),
        },
        ("mattrans", 1) => match m.dims[..] {
            [rows, columns] => {
                let (r, c) = (extent(rows), extent(columns));
                let data = (0..r * c)
                    .map(|at| m.data[(at % r) * c + at / r].clone())
                    .collect();
                Ok(wrap(Matrix {
                    dims: vec![columns, rows],
                    data,
                }))
            }
            _ => Ok(args[0].clone()),
        },
        ("det", 1) => determinant(it, m),
        ("inverse", 1) | ("inv", 1) => inverse(it, m).map(wrap),
        ("isident", 1) => {
            let one = number(1);
            Ok(Value::boolean(match (m.dims.len(), m.square_side()) {
                (0 | 1, _) => m.data.iter().all(|x| *x == one),
                (_, Some(side)) => m.data == identity(&m.dims, side).data,
                _ => false,
            }))
        }
        ("reverse", 1) => Ok(wrap(Matrix {
            dims: m.dims.clone(),
            data: m.data.iter().rev().cloned().collect(),
        })),
        ("sort", 1) => sorted(it, m).map(wrap),
        ("dp", 2) => match &args[1] {
            Value::Matrix(b) if m.data.len() == b.data.len() => {
                sum_products(it, m.data.iter().zip(&b.data))
            }
            _ => Err("dp: needs two matrices of the same size".to_string()),
        },
        ("cp", 2) => match &args[1] {
            Value::Matrix(b) if m.data.len() == 3 && b.data.len() == 3 => (|| {
                let mut data = Vec::new();
                for (i, j) in [(1, 2), (2, 0), (0, 1)] {
                    let x = it.binary_values(BinOp::Mul, m.data[i].clone(), b.data[j].clone())?;
                    let y = it.binary_values(BinOp::Mul, m.data[j].clone(), b.data[i].clone())?;
                    data.push(it.binary_values(BinOp::Sub, x, y)?);
                }
                Ok(wrap(Matrix {
                    dims: vec![(0, 2)],
                    data,
                }))
            })(),
            _ => Err("cp: needs two matrices of size 3".to_string()),
        },
        // These work on every element, keeping the shape.
        ("conj" | "scale" | "round" | "bround" | "appr" | "int" | "frac", _) if count >= 1 => {
            let f = it.builtins.get(name).copied()?;
            let rest = &args[1..];
            m.map(|x| {
                let mut one = vec![x.clone()];
                one.extend_from_slice(rest);
                builtins::call(it, name, f, &one)
            })
            .map(wrap)
        }
        _ => return None,
    })
}

/// Builtins given a matrix or an object; `None` leaves it to the ordinary one.
pub fn builtin(it: &mut Interp, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match args.first() {
        Some(Value::Matrix(m)) => matrix_builtin(it, name, m, args),
        _ => {
            let Some(Value::Object(o)) = args.iter().find(|v| matches!(v, Value::Object(_))) else {
                return None;
            };
            match name {
                "size" if args.len() == 1 => Some(Ok(number(o.values.len() as i64))),
                "abs" | "norm" | "conj" | "sgn" | "int" | "frac" | "sqrt" | "round" | "bround"
                | "root" | "scale" | "fact" => Some(required(it, name, args)),
                "test" => user_op(it, name, args),
                "inverse" => Some(required(it, "inv", args)),
                _ => None,
            }
        }
    }
}
