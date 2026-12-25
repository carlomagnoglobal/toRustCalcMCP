//! calc's check of the names in a line before any of it runs: a variable must
//! have been assigned or declared, and a function must declare its own.

use std::collections::HashSet;

use crate::parser::{Expr, Scope};

/// The variables that a line makes by assigning them, which start as 0; or
/// what is wrong with its names, in the order they are written.
pub fn check(line: &[Expr], known: &dyn Fn(&str) -> bool) -> Result<Vec<String>, Vec<String>> {
    let mut names = Names {
        known,
        declared: HashSet::new(),
        in_function: false,
        new: Vec::new(),
        wrong: Vec::new(),
    };
    names.all(line);
    match names.wrong.is_empty() {
        true => Ok(names.new),
        false => Err(names.wrong),
    }
}

struct Names<'a> {
    /// The names there were before this line.
    known: &'a dyn Fn(&str) -> bool,
    declared: HashSet<String>,
    in_function: bool,
    new: Vec<String>,
    wrong: Vec<String>,
}

impl Names<'_> {
    fn declare(&mut self, name: &str) {
        self.declared.insert(name.to_string());
    }

    fn used(&mut self, name: &str) {
        if !self.declared.contains(name) && !(self.known)(name) {
            self.wrong.push(format!("\"{name}\" is undefined"));
        }
    }

    /// A name about to be assigned: outside functions, that is enough.
    fn assigned(&mut self, name: &str) {
        match self.in_function {
            true => self.used(name),
            false if self.declared.contains(name) || (self.known)(name) => {}
            false => {
                self.new.push(name.to_string());
                self.declare(name);
            }
        }
    }

    fn all<'e>(&mut self, items: impl IntoIterator<Item = &'e Expr>) {
        for item in items {
            self.expr(item);
        }
    }

    fn declarations(&mut self, names: &[(String, Option<Expr>)]) {
        for (name, value) in names {
            self.declare(name);
            self.all(value);
        }
    }

    fn define(&mut self, name: &str, params: &[String], body: &Expr) {
        let outer = self.declared.clone();
        self.declared.extend(params.iter().cloned());
        let nested = std::mem::replace(&mut self.in_function, true);
        let before = self.wrong.len();
        self.expr(body);
        let count = self.wrong.len() - before;
        if count > 0 {
            self.wrong.push(format!(
                "Compilation of \"{name}\" failed: {count} error(s)"
            ));
        }
        self.in_function = nested;
        self.declared = outer;
        self.declare(name);
    }

    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Var(name) | Expr::Step(name, ..) => self.used(name),
            Expr::Assign(name, value) => {
                // `x op= y` reads `x` first.
                match &**value {
                    Expr::Compound(_, target, _) if matches!(&**target, Expr::Var(n) if n == name) =>
                        {}
                    _ => self.assigned(name),
                }
                self.expr(value);
            }
            Expr::Unary(_, a)
            | Expr::Member(a, _)
            | Expr::PlaceStep(a, ..)
            | Expr::Read(a, _)
            | Expr::Ref(a)
            | Expr::AddrOf(a)
            | Expr::Deref(a)
            | Expr::Label(_, a) => self.expr(a),
            Expr::Binary(_, a, b)
            | Expr::Flat(a, b)
            | Expr::Store(a, _, b)
            | Expr::Compound(_, a, b)
            | Expr::Init(a, b)
            | Expr::While(a, b)
            | Expr::DoWhile(a, b) => self.all([&**a, &**b]),
            Expr::Call(_, args) => self.all(args),
            Expr::Index(base, at) => {
                self.expr(base);
                self.all(at);
            }
            Expr::InitList(items) => self.all(items.iter().flatten()),
            Expr::MatNew(levels) => {
                for (low, high) in levels.iter().flatten() {
                    self.expr(low);
                    self.all(high);
                }
            }
            Expr::Decl(scope, vars) => {
                for (name, value) in vars {
                    match scope {
                        Scope::Current => self.assigned(name),
                        Scope::Local | Scope::Global => self.declare(name),
                    }
                    self.expr(value);
                }
            }
            Expr::Define(name, params, body) => self.define(name, params, body),
            Expr::If(condition, then, other) => {
                self.all([&**condition, &**then]);
                self.all(other.as_deref());
            }
            Expr::For(name, start, end, body) => {
                // The port's own loop makes its variable.
                self.declare(name);
                self.all([&**start, &**end, &**body]);
            }
            Expr::CFor(init, condition, step, body) => {
                self.all([&**init, &**condition, &**step, &**body]);
            }
            Expr::Block(items) | Expr::Braces(items) => self.all(items),
            Expr::Print(items, _) => self.all(items.iter().map(|(item, _)| item)),
            Expr::Local(names) | Expr::Global(names) | Expr::Static(names) => {
                self.declarations(names);
            }
            Expr::Statics(names) => self.declared.extend(names.iter().cloned()),
            Expr::Return(value) | Expr::Quit(value, _) => self.all(value.as_deref()),
            Expr::Switch(value, cases) => {
                self.expr(value);
                for (case, steps) in cases {
                    self.all(case);
                    self.all(steps);
                }
            }
            Expr::Number(_)
            | Expr::Str(_)
            | Expr::Goto(_)
            | Expr::ObjNew(_)
            | Expr::ObjDef(..)
            | Expr::Break
            | Expr::Continue
            | Expr::Show(_)
            | Expr::WriteGlobals(_)
            | Expr::ChangeDir(_)
            | Expr::Help(_)
            | Expr::Undefine(_) => {}
        }
    }
}
