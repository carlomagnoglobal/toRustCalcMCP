//! Parser: build an AST from tokens using Pratt parsing.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::lexer::{lex_lines, Tok};

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(String),
    Str(String),
    Var(String),
    Assign(String, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Index(Box<Expr>, Vec<Expr>), // a[i] or a[i, j]
    Flat(Box<Expr>, Box<Expr>),  // a[[n]], the n-th element in storage order
    Member(Box<Expr>, String),   // p.x
    /// Assignment to an element or member, with the operator of `+=` and co.
    Store(Box<Expr>, Option<BinOp>, Box<Expr>),
    /// The value of `a op= b`: `b` is worked out before `a` is read.
    Compound(BinOp, Box<Expr>, Box<Expr>),
    Goto(String),
    /// `name: statement`.
    Label(String, Box<Expr>),
    /// `++`/`--` on an element or member; true when written in front.
    PlaceStep(Box<Expr>, i8, bool),
    /// `{a, , b}`: values for successive elements, blanks left as they are.
    InitList(Vec<Option<Expr>>),
    /// A matrix or object with its elements taken from an `InitList`.
    Init(Box<Expr>, Box<Expr>),
    /// `mat[..][..]`: one list of `lo:hi` ranges per level of nesting.
    MatNew(Vec<Vec<(Expr, Option<Expr>)>>),
    ObjNew(String),
    ObjDef(String, Vec<String>),
    /// Variables created by `mat` or `obj`, optionally `local` or `global`.
    Decl(Scope, Vec<(String, Expr)>),
    /// `read [-once] file`.
    Read(Box<Expr>, bool),
    // Control flow
    Define(String, Vec<String>, Box<Expr>), // name, params, body
    If(Box<Expr>, Box<Expr>, Option<Box<Expr>>), // cond, then_branch, else_branch
    While(Box<Expr>, Box<Expr>),            // cond, body
    For(String, Box<Expr>, Box<Expr>, Box<Expr>), // var, start, end, body
    Block(Vec<Expr>),                       // sequence of statements
    /// `{ .. }` outside functions, where the value of each statement is shown.
    Braces(Vec<Expr>),
    /// The arguments, true when a space precedes; then, when a separator ends
    /// the statement and so leaves the line open, whether that adds a space.
    Print(Vec<(Expr, bool)>, Option<bool>),
    CFor(Box<Expr>, Box<Expr>, Box<Expr>, Box<Expr>), // init, cond, step, body
    Local(Vec<(String, Option<Expr>)>),
    Global(Vec<(String, Option<Expr>)>),
    Return(Option<Box<Expr>>),
    Static(Vec<(String, Option<Expr>)>),
    /// The `static` names of a function body, known from the moment it runs.
    Statics(Vec<String>),
    /// `` `x `` as an argument: the function's changes come back to `x`.
    Ref(Box<Expr>),
    /// `&x`, a pointer to a place.
    AddrOf(Box<Expr>),
    /// `*p`, what a pointer points at.
    Deref(Box<Expr>),
    Break,
    Continue,
    Step(String, i8, bool),    // name, +1 or -1, prefix
    Show(String),              // what `show` is to list
    WriteGlobals(String),      // `write file`
    ChangeDir(Option<String>), // `cd [directory]`, home by default
    Help(String),
    OwnHelp(String),               // `rhelp`: this port's help
    Undefine(Vec<String>),         // user functions to remove; empty for all
    DoWhile(Box<Expr>, Box<Expr>), // body, cond
    /// The value and each `case` (`None` for `default`) with its statements.
    Switch(Box<Expr>, Vec<(Option<Expr>, Vec<Expr>)>),
    /// `quit "message"`; true for `abort`, which leaves every level at once.
    Quit(Option<Box<Expr>>, bool),
}

/// Where a declared variable lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Current,
    Local,
    Global,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
    BitNot,
    /// `#x`: how many bits are set.
    Count,
    /// `\\x`, which only an object's own function gives a meaning.
    Backslash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    IntDiv,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitXor,
    /// `a \\ b`: the bits of `a` that are not in `b`.
    AndNot,
    /// `a # b`: the difference without its sign.
    AbsDiff,
    BitOr,
    Shl,
    Shr,
}

/// As in calc, a `static` outside functions is bound when the code is parsed:
/// the names it hides, until `global` or the end of the file.
#[derive(Clone, Default, Debug)]
pub struct StaticNames {
    hidden: HashMap<String, String>,
}

impl StaticNames {
    /// Whether a file-level `static` has this name.
    pub fn hides(&self, name: &str) -> bool {
        self.hidden.contains_key(name)
    }

    /// Start hiding `name` behind a `static` of this file.
    pub fn hide(&mut self, name: &str) -> String {
        // No two are alike, whichever file they are in.
        static DECLARED: AtomicUsize = AtomicUsize::new(0);
        let number = DECLARED.fetch_add(1, Ordering::Relaxed);
        let hidden = format!("{name}\0s{number}");
        self.hidden.insert(name.to_string(), hidden.clone());
        hidden
    }

    /// Stop hiding `name`, as `undefine static` does.
    pub fn reveal(&mut self, name: &str) {
        self.hidden.remove(name);
    }

    /// The variable that `name` stands for.
    pub fn name(&self, name: &str) -> String {
        self.hidden
            .get(name)
            .map_or(name, String::as_str)
            .to_string()
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    statics: Vec<String>, // Declared in the function being parsed
    /// Whether each token begins a new line outside all brackets.
    breaks: Vec<bool>,
    /// The hidden variable each file-level `static` name stands for.
    files: StaticNames,
    /// Declarations met inside expressions, to be run first.
    early: Vec<Expr>,
    /// Whether a function body is being parsed.
    in_define: bool,
    /// Where the statement being parsed begins.
    begun: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>, lines: Vec<usize>) -> Self {
        let mut breaks = vec![false; toks.len()];
        for i in lines {
            if let Some(b) = breaks.get_mut(i) {
                *b = true;
            }
        }
        let mut depth = 0usize;
        for (tok, b) in toks.iter().zip(&mut breaks) {
            *b &= depth == 0;
            match tok {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        Parser {
            toks,
            pos: 0,
            statics: Vec::new(),
            breaks,
            files: StaticNames::default(),
            early: Vec::new(),
            in_define: false,
            begun: 0,
        }
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn advance(&mut self) -> Option<Tok> {
        if self.pos < self.toks.len() {
            let tok = self.toks[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    /// Whether the next token begins a new line outside all brackets.
    fn new_line(&self) -> bool {
        self.breaks.get(self.pos) == Some(&true)
    }

    /// The next token, if it can carry on the expression before it: as in
    /// calc, an operator that begins a line does not.
    fn peek_infix(&self) -> Option<&Tok> {
        if self.new_line() {
            None
        } else {
            self.peek()
        }
    }

    fn expect(&mut self, expected: Tok) -> Result<(), String> {
        if self.peek() == Some(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(format!("expected {:?}, found {:?}", expected, self.peek()))
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        // Handle statement-level constructs
        match self.peek() {
            Some(Tok::Define) => self.parse_define(),
            Some(Tok::If) => self.parse_if(),
            Some(Tok::While) => self.parse_while(),
            Some(Tok::For) => self.parse_for(),
            Some(Tok::Print) => self.parse_print(),
            Some(Tok::LBrace) => self.parse_block(),
            Some(Tok::Ident(w)) => match w.as_str() {
                "return" => self.parse_return(),
                "local" | "global" | "static" => self.parse_scoped(),
                "mat" if matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) => {
                    self.advance();
                    self.parse_mat(Scope::Current)
                }
                "obj" if self.declares_object() => {
                    self.advance();
                    let decl = self.parse_obj(Scope::Current)?;
                    // Another statement may follow, as in `obj p {x}, q = 1`.
                    Ok(decl)
                }
                "read" if self.reads_file() => self.parse_read(),
                "do" if matches!(
                    self.toks.get(self.pos + 1),
                    Some(
                        Tok::LBrace
                            | Tok::Ident(_)
                            | Tok::PlusPlus
                            | Tok::MinusMinus
                            | Tok::Semicolon
                            | Tok::LParen
                            | Tok::Star
                            | Tok::Print
                            | Tok::If
                            | Tok::For
                            | Tok::While
                    )
                ) =>
                {
                    self.parse_do()
                }
                "switch" if self.toks.get(self.pos + 1) == Some(&Tok::LParen) => {
                    self.parse_switch()
                }
                "quit" | "exit" | "abort" if self.quits() => self.parse_quit(),
                "goto" if matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) => {
                    self.pos += 1;
                    match self.advance() {
                        Some(Tok::Ident(label)) => Ok(Expr::Goto(label)),
                        _ => Err("expected a label after goto".to_string()),
                    }
                }
                "break" => {
                    self.advance();
                    Ok(Expr::Break)
                }
                "continue" => {
                    self.advance();
                    Ok(Expr::Continue)
                }
                _ => self.parse_assignment(),
            },
            _ => self.parse_assignment(),
        }
    }

    fn parse_do(&mut self) -> Result<Expr, String> {
        self.pos += 1;
        // `do i++; while (..)` needs no braces.
        let body = match self.peek() {
            Some(Tok::LBrace) => self.parse_block()?,
            Some(Tok::Semicolon) => Expr::Block(Vec::new()),
            _ => self.parse_statement()?,
        };
        if self.peek() == Some(&Tok::Semicolon) {
            self.pos += 1;
        }
        self.expect(Tok::While)?;
        let cond = self.parse_condition()?;
        Ok(Expr::DoWhile(Box::new(body), Box::new(cond)))
    }

    fn parse_switch(&mut self) -> Result<Expr, String> {
        self.pos += 1;
        self.expect(Tok::LParen)?;
        let value = self.parse_comma()?;
        self.expect(Tok::RParen)?;
        self.expect(Tok::LBrace)?;
        let mut cases = Vec::new();
        while self.peek() != Some(&Tok::RBrace) {
            let label = match self.advance() {
                Some(Tok::Ident(w)) if w == "case" => Some(self.parse_assignment()?),
                Some(Tok::Ident(w)) if w == "default" => None,
                _ => return Err("expected case or default".to_string()),
            };
            self.expect(Tok::Colon)?;
            let mut body = Vec::new();
            while !matches!(self.peek(), None | Some(Tok::RBrace))
                && !matches!(self.peek(), Some(Tok::Ident(w)) if w == "case" || w == "default")
            {
                body.push(self.parse_statement()?);
                if self.peek() == Some(&Tok::Semicolon) {
                    self.pos += 1;
                } else if !self.after_block() {
                    break;
                }
            }
            cases.push((label, body));
        }
        self.expect(Tok::RBrace)?;
        Ok(Expr::Switch(Box::new(value), cases))
    }

    /// Whether `quit` here is the command and not a variable of that name.
    fn quits(&self) -> bool {
        matches!(
            self.toks.get(self.pos + 1),
            None | Some(Tok::Semicolon | Tok::RBrace | Tok::String(_))
        ) || self.breaks.get(self.pos + 1) == Some(&true)
    }

    fn parse_quit(&mut self) -> Result<Expr, String> {
        let abort = matches!(self.peek(), Some(Tok::Ident(word)) if word == "abort");
        self.pos += 1;
        let message = match self.peek() {
            Some(Tok::String(_)) if !self.new_line() => Some(Box::new(self.parse_assignment()?)),
            _ => None,
        };
        Ok(Expr::Quit(message, abort))
    }

    fn hide(&mut self, name: &str) -> String {
        self.files.hide(name)
    }

    /// `global x`, `local x` or `static x` as an operand: the name, declared
    /// before the statement or function it is in runs.
    fn parse_declared(&mut self, scope: &str) -> Result<Expr, String> {
        let Some(Tok::Ident(name)) = self.advance() else {
            return Err(format!("no identifier after {scope} specifier"));
        };
        let mut known = name.clone();
        let early = if scope == "static" {
            match self.in_define {
                true => self.statics.push(name.clone()),
                false => known = self.hide(&name),
            }
            Expr::Static(vec![(known.clone(), None)])
        } else {
            self.files.hidden.remove(&name);
            match scope {
                "global" => Expr::Global(vec![(name, None)]),
                _ => Expr::Local(vec![(name, None)]),
            }
        };
        self.early.push(early);
        Ok(Expr::Var(known))
    }

    /// Make a `static mat` or `static obj` declaration a static one.
    fn keep(&mut self, decl: Expr, kept: bool) -> Expr {
        match decl {
            Expr::Decl(_, mut vars) if kept => {
                for (name, _) in &mut vars {
                    if !self.in_define {
                        *name = self.hide(name);
                    }
                }
                self.statics.extend(vars.iter().map(|(n, _)| n.clone()));
                Expr::Static(vars.into_iter().map(|(n, v)| (n, Some(v))).collect())
            }
            Expr::Block(steps) if kept => {
                Expr::Block(steps.into_iter().map(|s| self.keep(s, kept)).collect())
            }
            other => other,
        }
    }

    /// `local`, `global` or `static`, possibly followed by `mat` or `obj`.
    fn parse_scoped(&mut self) -> Result<Expr, String> {
        let scope = match self.peek() {
            Some(Tok::Ident(w)) if w == "global" => Scope::Global,
            _ => Scope::Local,
        };
        let kept = matches!(self.peek(), Some(Tok::Ident(w)) if w == "static");
        match self.toks.get(self.pos + 1) {
            Some(Tok::Ident(w)) if w == "mat" => {
                self.pos += 2;
                let decl = self.parse_mat(scope)?;
                Ok(self.keep(decl, kept))
            }
            Some(Tok::Ident(w)) if w == "obj" => {
                self.pos += 2;
                let decl = self.parse_obj(scope)?;
                Ok(self.keep(decl, kept))
            }
            _ => {
                let mut names = self.parse_declarations()?;
                if kept && !self.in_define {
                    for (name, _) in &mut names {
                        *name = self.hide(name);
                    }
                } else if !kept {
                    for (name, _) in &names {
                        self.files.hidden.remove(name);
                    }
                }
                Ok(match scope {
                    _ if kept => {
                        self.statics.extend(names.iter().map(|(n, _)| n.clone()));
                        Expr::Static(names)
                    }
                    Scope::Global => Expr::Global(names),
                    _ => Expr::Local(names),
                })
            }
        }
    }

    /// Whether `obj` here starts a declaration rather than a new object:
    /// `obj type {..}` or `obj type name`.
    fn declares_object(&self) -> bool {
        matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)))
            && matches!(
                self.toks.get(self.pos + 2),
                Some(Tok::LBrace | Tok::Ident(_))
            )
    }

    /// `mat a, b [..] = {..}, c [..]`, after the `mat` keyword.
    fn parse_mat(&mut self, scope: Scope) -> Result<Expr, String> {
        // `mat x.v[3]` makes a member a matrix.
        if let (Some(Tok::Ident(name)), Some(Tok::Dot), Some(Tok::Ident(field))) = (
            self.peek(),
            self.toks.get(self.pos + 1),
            self.toks.get(self.pos + 2),
        ) {
            let member = Expr::Member(Box::new(Expr::Var(name.clone())), field.clone());
            self.pos += 3;
            let shape = self.parse_mat_shape()?;
            let value = self.parse_initialisers(shape)?;
            return Ok(Expr::Store(Box::new(member), None, Box::new(value)));
        }
        let mut vars = Vec::new();
        loop {
            let mut names = Vec::new();
            while let Some(Tok::Ident(name)) = self.peek_infix() {
                names.push(name.clone());
                self.pos += 1;
                if self.peek() == Some(&Tok::Comma) {
                    self.pos += 1;
                }
            }
            if names.is_empty() || self.peek() != Some(&Tok::LBracket) {
                return Err("expected mat name[size]".to_string());
            }
            let mut value = self.parse_mat_shape()?;
            value = self.parse_initialisers(value)?;
            vars.extend(names.into_iter().map(|n| (n, value.clone())));
            // Without a scope, an expression follows the comma.
            if scope != Scope::Current
                && self.peek() == Some(&Tok::Comma)
                && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)))
            {
                self.pos += 1;
                // `mat a[2], mat b[3]` may say it again.
                let again = matches!(self.peek(), Some(Tok::Ident(w)) if w == "mat");
                if again && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) {
                    self.pos += 1;
                }
                continue;
            }
            return Ok(Expr::Decl(scope, vars));
        }
    }

    /// The `[..]` groups of a matrix.
    fn parse_mat_shape(&mut self) -> Result<Expr, String> {
        let mut levels = Vec::new();
        while self.peek() == Some(&Tok::LBracket) {
            self.pos += 1;
            let mut ranges = Vec::new();
            while self.peek() != Some(&Tok::RBracket) {
                let low = self.parse_assignment()?;
                let high = if self.peek() == Some(&Tok::Colon) {
                    self.pos += 1;
                    Some(self.parse_assignment()?)
                } else {
                    None
                };
                ranges.push((low, high));
                if self.peek() != Some(&Tok::Comma) {
                    break;
                }
                self.pos += 1;
            }
            self.expect(Tok::RBracket)?;
            levels.push(ranges);
        }
        Ok(Expr::MatNew(levels))
    }

    /// Any number of `= {..}` after a new matrix or object.
    fn parse_initialisers(&mut self, mut value: Expr) -> Result<Expr, String> {
        while self.peek() == Some(&Tok::Equal) && self.toks.get(self.pos + 1) == Some(&Tok::LBrace)
        {
            self.pos += 1;
            let items = self.parse_init_list()?;
            value = Expr::Init(Box::new(value), Box::new(items));
        }
        Ok(value)
    }

    fn parse_init_list(&mut self) -> Result<Expr, String> {
        self.expect(Tok::LBrace)?;
        let mut items = Vec::new();
        if self.peek() == Some(&Tok::RBrace) {
            self.pos += 1;
            return Ok(Expr::InitList(items));
        }
        loop {
            items.push(match self.peek() {
                Some(Tok::Comma | Tok::RBrace) => None,
                Some(Tok::LBrace) => Some(self.parse_init_list()?),
                _ => Some(self.parse_assignment()?),
            });
            match self.advance() {
                Some(Tok::Comma) => {}
                Some(Tok::RBrace) => return Ok(Expr::InitList(items)),
                _ => return Err("expected , or } in initialiser".to_string()),
            }
        }
    }

    /// `obj type [{fields}] [name [= {..}], ...]`, after the `obj` keyword.
    fn parse_obj(&mut self, scope: Scope) -> Result<Expr, String> {
        let Some(Tok::Ident(kind)) = self.advance() else {
            return Err("expected object type name".to_string());
        };
        let mut steps = Vec::new();
        if self.peek() == Some(&Tok::LBrace) {
            steps.push(Expr::ObjDef(kind.clone(), self.parse_fields()?));
            // `obj t {a,b} = {1,2}` also gives an object, which becomes `.`.
            if self.peek() == Some(&Tok::Equal) && self.toks.get(self.pos + 1) == Some(&Tok::LBrace)
            {
                steps.push(self.parse_initialisers(Expr::ObjNew(kind.clone()))?);
            }
        }
        let mut vars: Vec<(String, Expr)> = Vec::new();
        // Names written without commas share the initialiser after them.
        let mut group = 0;
        while let Some(Tok::Ident(name)) = self.peek_infix() {
            let name = name.clone();
            self.pos += 1;
            let value = self.parse_initialisers(Expr::ObjNew(kind.clone()))?;
            let initialised = matches!(value, Expr::Init(..));
            vars.push((name, value.clone()));
            if initialised {
                for (_, shared) in &mut vars[group..] {
                    *shared = value.clone();
                }
            }
            if matches!(self.peek_infix(), Some(Tok::Ident(_))) {
                continue;
            }
            // `P, Q` and `P = {..}, R = {..}` carry on with another name.
            let named = matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)));
            let brace = matches!(self.toks.get(self.pos + 2), Some(Tok::LBrace));
            // Without a scope, an expression follows the comma.
            let again = scope != Scope::Current;
            if !again || self.peek() != Some(&Tok::Comma) || !named || brace {
                break;
            }
            self.pos += 1;
            // `obj p A, obj q B`
            if matches!(self.peek(), Some(Tok::Ident(w)) if w == "obj")
                && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_)))
            {
                self.pos += 1;
                steps.push(Expr::Decl(scope, std::mem::take(&mut vars)));
                steps.push(self.parse_obj(scope)?);
                break;
            }
            group = vars.len();
        }
        if !vars.is_empty() {
            steps.push(Expr::Decl(scope, vars));
        }
        match steps.len() {
            0 => Err("expected object fields or variable".to_string()),
            1 => Ok(steps.remove(0)),
            _ => Ok(Expr::Block(steps)),
        }
    }

    /// The names in braces that define an object type.
    fn parse_fields(&mut self) -> Result<Vec<String>, String> {
        self.expect(Tok::LBrace)?;
        let mut fields = Vec::new();
        while let Some(Tok::Ident(field)) = self.peek() {
            fields.push(field.clone());
            self.pos += 1;
            if self.peek() == Some(&Tok::Comma) {
                self.pos += 1;
            }
        }
        self.expect(Tok::RBrace)?;
        Ok(fields)
    }

    /// Whether `read` here is the command and not a variable of that name.
    fn reads_file(&self) -> bool {
        matches!(
            self.toks.get(self.pos + 1),
            Some(Tok::Ident(_) | Tok::String(_) | Tok::Minus | Tok::Slash | Tok::Dot)
        )
    }

    /// `read [-once] file`, the file being a string, `$variable` or bare name.
    fn parse_read(&mut self) -> Result<Expr, String> {
        self.pos += 1;
        let mut once = false;
        if self.peek() == Some(&Tok::Minus) {
            self.pos += 1;
            match self.advance() {
                Some(Tok::Ident(w)) if w == "once" => once = true,
                _ => return Err("expected read [-once] file".to_string()),
            }
        }
        if let Some(Tok::String(name)) = self.peek() {
            let name = name.clone();
            self.pos += 1;
            return Ok(Expr::Read(Box::new(Expr::Str(name)), once));
        }
        // `read $var` reads the file the variable names.
        if self.peek() == Some(&Tok::Dollar) {
            self.pos += 1;
            let Some(Tok::Ident(var)) = self.advance() else {
                return Err("expected a variable after $".to_string());
            };
            return Ok(Expr::Read(Box::new(Expr::Var(var)), once));
        }
        let name = self.parse_file_name()?;
        let first = Expr::Read(Box::new(Expr::Str(name)), once);
        // `read a b c` reads each of them.
        let mut reads = vec![first];
        while let Some(Tok::Ident(next)) = self.peek() {
            let ends = matches!(
                self.toks.get(self.pos + 1),
                None | Some(Tok::Semicolon | Tok::Define | Tok::Ident(_))
            );
            if !ends || next == "read" || self.new_line() {
                break;
            }
            reads.push(Expr::Read(Box::new(Expr::Str(next.clone())), once));
            self.pos += 1;
        }
        Ok(match reads.len() {
            1 => reads.remove(0),
            _ => Expr::Block(reads),
        })
    }

    /// A statement, allowing the comma operator: `a, b` yields `b`.
    fn parse_statement(&mut self) -> Result<Expr, String> {
        let undefine = matches!(self.peek(), Some(Tok::Ident(s)) if s == "undefine");
        // `undefine("x")` is still the builtin that deletes a variable.
        let after = self.toks.get(self.pos + 1);
        let bare = matches!(after, None | Some(Tok::Semicolon | Tok::RBrace))
            || self.breaks.get(self.pos + 1) == Some(&true);
        if undefine && (bare || matches!(after, Some(Tok::Ident(_) | Tok::Star))) {
            return self.parse_undefine();
        }
        if bare && matches!(self.peek(), Some(Tok::Ident(s)) if s == "show") {
            self.pos += 1;
            return Ok(Expr::Show(String::new()));
        }
        if let (Some(Tok::Ident(show)), Some(Tok::Ident(what))) =
            (self.peek(), self.toks.get(self.pos + 1))
        {
            if show == "show" {
                let what = what.clone();
                self.pos += 2;
                return Ok(Expr::Show(what));
            }
        }
        if let Some(command) = self.parse_command()? {
            return Ok(command);
        }
        // `name: statement` is a label to `goto`.
        if let (Some(Tok::Ident(label)), Some(Tok::Colon)) =
            (self.peek(), self.toks.get(self.pos + 1))
        {
            if label != "default" {
                let label = label.clone();
                self.pos += 2;
                let after = match self.at_end() {
                    true => Expr::Block(Vec::new()),
                    false => self.parse_statement()?,
                };
                return Ok(Expr::Label(label, Box::new(after)));
            }
        }
        let first = self.parse_expr()?;
        self.parse_comma_tail(first)
    }

    /// `write file`, `cd [directory]`, `help topic` and `rhelp [topic]`.
    fn parse_command(&mut self) -> Result<Option<Expr>, String> {
        let Some(Tok::Ident(word)) = self.peek() else {
            return Ok(None);
        };
        let word = word.clone();
        if !matches!(word.as_str(), "write" | "cd" | "help" | "rhelp") {
            return Ok(None);
        }
        // These are words of the language, not names.
        let topic = match self.toks.get(self.pos + 1) {
            Some(Tok::Define) => "define",
            Some(Tok::If) => "if",
            Some(Tok::For) => "for",
            Some(Tok::While) => "while",
            Some(Tok::Print) => "print",
            _ => "",
        };
        if word == "rhelp" && !topic.is_empty() {
            self.pos += 2;
            return Ok(Some(Expr::OwnHelp(topic.to_string())));
        }
        let ends = self
            .breaks
            .get(self.pos + 1)
            .is_some_and(|new_line| *new_line);
        let named = match self.toks.get(self.pos + 1) {
            _ if ends && word == "rhelp" => false,
            None | Some(Tok::Semicolon) if word == "rhelp" => false,
            Some(Tok::String(_) | Tok::Ident(_)) => true,
            // `write /tmp/x`, though not `help / 2`.
            Some(Tok::Slash | Tok::Dot) => !word.ends_with("help"),
            None | Some(Tok::Semicolon) if word == "cd" => false,
            _ => return Ok(None),
        };
        self.pos += 1;
        let name = match named {
            true => Some(self.parse_file_name()?),
            false => None,
        };
        Ok(Some(match (word.as_str(), name) {
            ("cd", name) => Expr::ChangeDir(name),
            ("write", Some(name)) => Expr::WriteGlobals(name),
            ("rhelp", name) => Expr::OwnHelp(name.unwrap_or_default()),
            (_, name) => Expr::Help(name.unwrap_or_default()),
        }))
    }

    /// A file name, which needs no quotes if it is made of words, `/`, `.` and
    /// `-`.
    fn parse_file_name(&mut self) -> Result<String, String> {
        if let Some(Tok::String(name)) = self.peek() {
            let name = name.clone();
            self.pos += 1;
            return Ok(name);
        }
        let mut name = String::new();
        let mut parted = true;
        while !(self.new_line() && !name.is_empty()) {
            match self.peek() {
                Some(Tok::Ident(word)) if parted => name.push_str(word),
                Some(Tok::Number(digits)) if parted => name.push_str(digits),
                Some(Tok::Slash) => name.push('/'),
                Some(Tok::Dot) => name.push('.'),
                Some(Tok::Minus) => name.push('-'),
                _ => break,
            }
            parted = !matches!(self.peek(), Some(Tok::Ident(_) | Tok::Number(_)));
            self.pos += 1;
        }
        match name.is_empty() {
            true => Err("expected a name".to_string()),
            false => Ok(name),
        }
    }

    fn parse_undefine(&mut self) -> Result<Expr, String> {
        self.advance();
        let mut names = Vec::new();
        let mut all = false;
        if self.at_end() || self.new_line() {
            return Ok(Expr::Block(Vec::new()));
        }
        loop {
            match self.advance() {
                Some(Tok::Ident(word)) if word == "static" => match self.advance() {
                    Some(Tok::Ident(name)) if !self.in_define => self.files.reveal(&name),
                    Some(Tok::Ident(_)) => {}
                    _ => return Err("expected a name after undefine static".to_string()),
                },
                Some(Tok::Ident(name)) => names.push(name),
                Some(Tok::Star) => all = true,
                _ => return Err("expected function name after undefine".to_string()),
            }
            // Commas between the names are allowed, as in calc.
            if self.peek() == Some(&Tok::Comma) {
                self.advance();
            }
            if self.at_end() || self.new_line() {
                return Ok(match (all, names.is_empty()) {
                    (true, _) => Expr::Undefine(Vec::new()),
                    (false, true) => Expr::Block(Vec::new()),
                    (false, false) => Expr::Undefine(names),
                });
            }
        }
    }

    /// An expression where the comma operator applies, as in `for (a, b; ...)`.
    fn parse_comma(&mut self) -> Result<Expr, String> {
        let first = self.parse_assignment()?;
        self.parse_comma_tail(first)
    }

    fn parse_comma_tail(&mut self, first: Expr) -> Result<Expr, String> {
        if self.peek() != Some(&Tok::Comma) {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.peek() == Some(&Tok::Comma) {
            self.advance();
            // Nothing after a comma is null, as in `errcount(0),;`.
            items.push(self.parse_assignment()?);
        }
        Ok(Expr::Block(items))
    }

    /// Whether the current position ends a statement.
    fn at_end(&self) -> bool {
        matches!(self.peek(), None | Some(Tok::Semicolon | Tok::RBrace))
    }

    /// Whether the previous token closed a block, making `;` optional.
    fn after_block(&self) -> bool {
        self.pos > 0 && self.toks[self.pos - 1] == Tok::RBrace
    }

    fn parse_return(&mut self) -> Result<Expr, String> {
        self.advance();
        if self.at_end() {
            return Ok(Expr::Return(None));
        }
        Ok(Expr::Return(Some(Box::new(self.parse_assignment()?))))
    }

    fn parse_declarations(&mut self) -> Result<Vec<(String, Option<Expr>)>, String> {
        self.advance();
        let mut names: Vec<(String, Option<Expr>)> = Vec::new();
        // As in calc, none at all is harmless.
        if self.at_end() || self.new_line() {
            return Ok(names);
        }
        // Names written without commas share the initialiser after them.
        let mut group = 0;
        loop {
            // calc takes any number of commas, also at the end.
            while self.peek() == Some(&Tok::Comma) {
                self.pos += 1;
                group = names.len();
            }
            if self.at_end() || self.new_line() {
                return Ok(names);
            }
            let Some(Tok::Ident(name)) = self.advance() else {
                return Err("expected variable name".to_string());
            };
            let init = if self.peek() == Some(&Tok::Equal) {
                self.advance();
                Some(self.parse_assignment()?)
            } else {
                None
            };
            names.push((name, init.clone()));
            if init.is_some() {
                for (_, shared) in &mut names[group..] {
                    *shared = init.clone();
                }
            }
            // calc allows the commas to be left out, as in `local a b c`.
            match self.peek() {
                Some(Tok::Comma) => {}
                Some(Tok::Ident(_)) if !self.new_line() => {}
                _ => return Ok(names),
            }
        }
    }

    /// Condition of `if`/`while`. A leading parenthesised group is the whole
    /// condition unless an operator follows it, so `if (x) -y;` works.
    fn parse_condition(&mut self) -> Result<Expr, String> {
        if self.peek() != Some(&Tok::LParen) {
            return self.parse_assignment();
        }
        let start = self.pos;
        self.advance();
        let inner = self.parse_comma()?;
        self.expect(Tok::RParen)?;
        match self.peek() {
            Some(
                Tok::Star
                | Tok::Slash
                | Tok::SlashSlash
                | Tok::Percent
                | Tok::Caret
                | Tok::EqEq
                | Tok::BangEq
                | Tok::Lt
                | Tok::LtEq
                | Tok::Gt
                | Tok::GtEq
                | Tok::AndAnd
                | Tok::Amp
                | Tok::Tilde
                | Tok::Pipe
                | Tok::Shl
                | Tok::Shr
                | Tok::Question
                | Tok::OrOr,
            ) => {
                self.pos = start;
                self.parse_assignment()
            }
            _ => Ok(inner),
        }
    }

    /// A loop or branch body; a bare `;` is an empty one. As in calc, so is
    /// a line that ends first, outside all brackets: what follows it is the
    /// next statement, not the body.
    fn parse_body(&mut self) -> Result<Expr, String> {
        if self.new_line() || matches!(self.peek(), None | Some(Tok::Semicolon)) {
            return Ok(Expr::Block(Vec::new()));
        }
        self.parse_statement()
    }

    fn parse_define(&mut self) -> Result<Expr, String> {
        self.expect(Tok::Define)?;
        let name = match self.advance() {
            Some(Tok::Ident(n)) => n,
            _ => return Err("expected function name".to_string()),
        };
        self.expect(Tok::LParen)?;
        let mut params = Vec::new();
        let mut defaults = Vec::new();
        if self.peek() != Some(&Tok::RParen) {
            loop {
                match self.advance() {
                    Some(Tok::Ident(p)) => params.push(p),
                    _ => return Err("expected parameter name".to_string()),
                }
                if self.peek() == Some(&Tok::Equal) {
                    self.pos += 1;
                    let name = params[params.len() - 1].clone();
                    defaults.push((name, self.parse_assignment()?));
                }
                if self.peek() == Some(&Tok::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Tok::RParen)?;
        let outer = std::mem::take(&mut self.statics);
        let files = self.files.hidden.clone();
        for p in &params {
            self.files.hidden.remove(p);
        }
        let in_define = std::mem::replace(&mut self.in_define, true);
        let early = std::mem::take(&mut self.early);
        // As in calc, a braced body gives nothing unless it says `return`.
        let body = if self.peek() == Some(&Tok::LBrace) {
            Expr::Block(vec![self.parse_block()?, Expr::Return(None)])
        } else {
            self.expect(Tok::Equal)?;
            self.parse_assignment()?
        };
        let mut first = std::mem::replace(&mut self.early, early);
        let body = match first.is_empty() {
            true => body,
            false => {
                first.push(body);
                Expr::Block(first)
            }
        };
        let statics = std::mem::replace(&mut self.statics, outer);
        self.in_define = in_define;
        // `local` names come back into sight; names `global` took do not.
        let globals: Vec<String> = files
            .keys()
            .filter(|k| !self.files.hidden.contains_key(*k) && statics_ended(&body, k))
            .cloned()
            .collect();
        self.files.hidden = files;
        for name in globals {
            self.files.hidden.remove(&name);
        }
        let body = match statics.is_empty() {
            true => body,
            false => Expr::Block(vec![Expr::Statics(statics), body]),
        };
        // A default applies when the argument is left out or null.
        let body = if defaults.is_empty() {
            body
        } else {
            let mut stmts: Vec<Expr> = defaults
                .into_iter()
                .map(|(name, value)| {
                    let missing = Expr::Call("isnull".to_string(), vec![Expr::Var(name.clone())]);
                    let set = Expr::Assign(name, Box::new(value));
                    Expr::If(Box::new(missing), Box::new(set), None)
                })
                .collect();
            stmts.push(body);
            Expr::Block(stmts)
        };
        Ok(Expr::Define(name, params, Box::new(body)))
    }

    fn parse_if(&mut self) -> Result<Expr, String> {
        self.expect(Tok::If)?;
        let cond = Box::new(self.parse_condition()?);
        let then_branch = Box::new(self.parse_body()?);
        // `if (c) a; else b;` has a `;` before `else`.
        let is_else = |t: Option<&Tok>| matches!(t, Some(Tok::Ident(s)) if s == "else");
        if self.peek() == Some(&Tok::Semicolon) && is_else(self.toks.get(self.pos + 1)) {
            self.advance();
        }
        let else_branch = if is_else(self.peek()) {
            self.advance();
            Some(Box::new(self.parse_body()?))
        } else {
            None
        };
        Ok(Expr::If(cond, then_branch, else_branch))
    }

    fn parse_while(&mut self) -> Result<Expr, String> {
        self.expect(Tok::While)?;
        let cond = Box::new(self.parse_condition()?);
        let body = Box::new(self.parse_body()?);
        Ok(Expr::While(cond, body))
    }

    /// `for (init; cond; step) body`; each clause may be empty.
    fn parse_c_for(&mut self) -> Result<Expr, String> {
        self.expect(Tok::LParen)?;
        let mut clause = |end: Tok, empty: Expr| -> Result<Box<Expr>, String> {
            let declares = |t: &Tok| matches!(t, Tok::Ident(w) if w == "local" || w == "static" || w == "global");
            let e = if self.peek() == Some(&end) {
                empty
            } else if self.peek().is_some_and(declares) {
                // As in `for (local i = 0; ..)`.
                self.parse_scoped()?
            } else {
                self.parse_comma()?
            };
            self.expect(end)?;
            Ok(Box::new(e))
        };
        let nothing = Expr::Block(Vec::new());
        let init = clause(Tok::Semicolon, nothing.clone())?;
        let cond = clause(Tok::Semicolon, Expr::Number("1".to_string()))?;
        let step = clause(Tok::RParen, nothing)?;
        let body = Box::new(self.parse_body()?);
        Ok(Expr::CFor(init, cond, step, body))
    }

    fn parse_for(&mut self) -> Result<Expr, String> {
        self.expect(Tok::For)?;
        if self.peek() == Some(&Tok::LParen) {
            return self.parse_c_for();
        }
        let var = match self.advance() {
            Some(Tok::Ident(v)) => v,
            _ => return Err("expected loop variable".to_string()),
        };
        self.expect(Tok::Equal)?;
        let start = Box::new(self.parse_assignment()?);
        // Expect a comma or 'to' keyword
        if self.peek() == Some(&Tok::Comma)
            || self
                .peek()
                .map(|t| matches!(t, Tok::Ident(s) if s == "to"))
                .unwrap_or(false)
        {
            self.advance();
        } else {
            return Err("expected ',' or 'to' in for loop".to_string());
        }
        let end = Box::new(self.parse_assignment()?);
        let body = Box::new(self.parse_body()?);
        Ok(Expr::For(var, start, end, body))
    }

    /// `print a, b : c`: a comma puts a space between values, a colon does not.
    fn parse_print(&mut self) -> Result<Expr, String> {
        self.expect(Tok::Print)?;
        let mut args = Vec::new();
        let mut spaced = false;
        // What a last `,` or `:` leaves open: the line goes on.
        let mut open = None;
        while !matches!(
            self.peek(),
            None | Some(Tok::Semicolon | Tok::RParen | Tok::RBrace)
        ) && !(open.is_some() && self.new_line())
        {
            let item = match self.peek() {
                Some(Tok::Comma | Tok::Colon) => Expr::Str(String::new()),
                _ => self.parse_assignment()?,
            };
            let text = matches!(item, Expr::Str(_));
            args.push((item, spaced));
            open = None;
            match self.peek() {
                Some(Tok::Comma) => spaced = true,
                Some(Tok::Colon) => spaced = false,
                // As in calc, `print "x = " x` needs no separator.
                Some(Tok::Ident(_)) if text && !self.new_line() => {
                    spaced = false;
                    continue;
                }
                _ => break,
            }
            open = Some(spaced);
            self.pos += 1;
        }
        Ok(Expr::Print(args, open))
    }

    fn parse_block(&mut self) -> Result<Expr, String> {
        self.expect(Tok::LBrace)?;
        let mut stmts = Vec::new();
        while self.peek() != Some(&Tok::RBrace) && self.peek().is_some() {
            if self.peek() == Some(&Tok::Semicolon) {
                self.pos += 1;
                continue;
            }
            stmts.push(self.parse_statement()?);
            if self.peek() == Some(&Tok::Semicolon) {
                self.advance();
            } else if self.peek() != Some(&Tok::RBrace)
                && !self.after_block()
                // `do .. while (..)` needs no `;` after its condition.
                && !matches!(stmts.last(), Some(Expr::DoWhile(..)))
            {
                break;
            }
        }
        self.expect(Tok::RBrace)?;
        Ok(match self.in_define {
            true => Expr::Block(stmts),
            false => Expr::Braces(stmts),
        })
    }

    fn parse_assignment(&mut self) -> Result<Expr, String> {
        // As in calc, an expression that is left out is null.
        let ended = matches!(
            self.peek(),
            None | Some(Tok::Semicolon | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::RBrace)
        );
        if ended || (self.new_line() && self.pos != self.begun) {
            return Ok(Expr::Block(Vec::new()));
        }
        let mut expr = self.parse_conditional()?;
        loop {
            let op = match self.peek_infix() {
                Some(Tok::Equal) => None,
                Some(&Tok::OpEqual(op)) => Some(match op {
                    "+" => BinOp::Add,
                    "-" => BinOp::Sub,
                    "#" => BinOp::AbsDiff,
                    "*" => BinOp::Mul,
                    "/" => BinOp::Div,
                    "//" => BinOp::IntDiv,
                    "%" => BinOp::Mod,
                    "^" => BinOp::Pow,
                    "&" => BinOp::BitAnd,
                    "|" => BinOp::BitOr,
                    "~" => BinOp::BitXor,
                    "\\" => BinOp::AndNot,
                    "<<" => BinOp::Shl,
                    _ => BinOp::Shr,
                }),
                _ => return Ok(expr),
            };
            // `(c ? a : b) = v`, `a || b = v` and `a && b = v` assign to the
            // operand that would be the value.
            if assignable_choice(&expr) {
                self.advance();
                let value = match op {
                    None => self.parse_assignment()?,
                    Some(_) => self.parse_logical_or()?,
                };
                expr = assign_choice(expr, op, value);
                continue;
            }
            let name = assigned_name(&expr).map(str::to_string);
            if name.is_none() && !is_place(&expr) {
                // `(mat[2]) = {1,2}` fills the new value.
                if op.is_none() && self.toks.get(self.pos + 1) == Some(&Tok::LBrace) {
                    expr = self.parse_initialisers(expr)?;
                    continue;
                }
                return Ok(expr);
            }
            self.advance();
            let braced = self.peek() == Some(&Tok::LBrace);
            // As in calc, `=` groups to the right and `+=` and friends to the left.
            let value = match op {
                _ if braced => self.parse_init_list()?,
                None => self.parse_assignment()?,
                Some(_) => self.parse_logical_or()?,
            };
            let Some(name) = name else {
                expr = Expr::Store(Box::new(expr), op, Box::new(value));
                continue;
            };
            let target = || Box::new(Expr::Var(name.clone()));
            let value = match braced {
                true => Expr::Init(target(), Box::new(value)),
                false => value,
            };
            let value = match op {
                Some(op) => Expr::Compound(op, target(), Box::new(value)),
                None => value,
            };
            expr = after_target(expr, Expr::Assign(name, Box::new(value)));
        }
    }

    /// `cond ? a : b`, grouping to the right.
    fn parse_conditional(&mut self) -> Result<Expr, String> {
        let cond = self.parse_logical_or()?;
        if self.peek_infix() != Some(&Tok::Question) {
            return Ok(cond);
        }
        self.advance();
        let yes = self.parse_assignment()?;
        self.expect(Tok::Colon)?;
        // As in calc, `c ? a : b = v` assigns to the value chosen.
        let no = self.parse_conditional()?;
        Ok(Expr::If(Box::new(cond), Box::new(yes), Some(Box::new(no))))
    }

    fn parse_logical_or(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_logical_and()?;
        while self.peek_infix() == Some(&Tok::OrOr) {
            self.advance();
            let right = self.parse_logical_and()?;
            expr = Expr::Binary(BinOp::Or, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_comparison()?;
        while self.peek_infix() == Some(&Tok::AndAnd) {
            self.advance();
            let right = self.parse_comparison()?;
            expr = Expr::Binary(BinOp::And, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_addition()?;

        loop {
            let op = match self.peek_infix() {
                Some(Tok::EqEq) => BinOp::Eq,
                Some(Tok::BangEq) => BinOp::Ne,
                Some(Tok::Lt) => BinOp::Lt,
                Some(Tok::LtEq) => BinOp::Le,
                Some(Tok::Gt) => BinOp::Gt,
                Some(Tok::GtEq) => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_addition()?;
            expr = Expr::Binary(op, Box::new(expr), Box::new(right));
        }

        Ok(expr)
    }

    fn parse_addition(&mut self) -> Result<Expr, String> {
        // As in calc, a leading sign applies to the whole first term, so
        // `-6 % 4` is `-(6 % 4)`.
        let sign = match self.peek() {
            Some(Tok::Minus) => Some(UnOp::Neg),
            Some(Tok::Plus) => Some(UnOp::Pos),
            _ => None,
        };
        if sign.is_some() {
            self.advance();
        }
        let mut expr = self.parse_multiplication()?;
        if let Some(op) = sign {
            expr = Expr::Unary(op, Box::new(expr));
        }

        loop {
            let op = match self.peek_infix() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                Some(Tok::Hash) => BinOp::AbsDiff,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplication()?;
            expr = Expr::Binary(op, Box::new(expr), Box::new(right));
        }

        Ok(expr)
    }

    fn parse_multiplication(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_bit_or()?;

        loop {
            let op = match self.peek_infix() {
                Some(Tok::Star) => BinOp::Mul,
                Some(Tok::Slash) => BinOp::Div,
                Some(Tok::SlashSlash) => BinOp::IntDiv,
                Some(Tok::Percent) => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_bit_or()?;
            expr = Expr::Binary(op, Box::new(expr), Box::new(right));
        }

        Ok(expr)
    }

    // `|` and `&` bind tighter than arithmetic, unlike C.
    fn parse_bit_or(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_bit_and()?;
        while self.peek_infix() == Some(&Tok::Pipe) {
            self.advance();
            let right = self.parse_bit_and()?;
            expr = Expr::Binary(BinOp::BitOr, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_bit_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_unary()?;
        // calc's `~` between values is exclusive or.
        loop {
            let op = match self.peek_infix() {
                Some(Tok::Amp) => BinOp::BitAnd,
                Some(Tok::Tilde) => BinOp::BitXor,
                Some(Tok::Backslash) => BinOp::AndNot,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            expr = Expr::Binary(op, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    /// `^`, `<<` and `>>` share one right-associative level, above unary signs.
    fn parse_power(&mut self) -> Result<Expr, String> {
        let expr = self.parse_postfix()?;
        let op = match self.peek_infix() {
            Some(Tok::Caret) => BinOp::Pow,
            Some(Tok::Shl) => BinOp::Shl,
            Some(Tok::Shr) => BinOp::Shr,
            _ => return Ok(expr),
        };
        self.advance();
        let right = self.parse_unary()?;
        Ok(Expr::Binary(op, Box::new(expr), Box::new(right)))
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::Neg, Box::new(expr)))
            }
            // `/x` is the reciprocal.
            Some(Tok::Slash) => {
                self.advance();
                let expr = self.parse_unary()?;
                let one = Box::new(Expr::Number("1".to_string()));
                Ok(Expr::Binary(BinOp::Div, one, Box::new(expr)))
            }
            Some(Tok::Plus) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::Pos, Box::new(expr)))
            }
            Some(Tok::Bang) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::Not, Box::new(expr)))
            }
            Some(Tok::Tilde) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::BitNot, Box::new(expr)))
            }
            Some(Tok::Backslash) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::Backslash, Box::new(expr)))
            }
            Some(Tok::Hash) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary(UnOp::Count, Box::new(expr)))
            }
            Some(Tok::Amp) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::AddrOf(Box::new(expr)))
            }
            Some(Tok::Star) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Deref(Box::new(expr)))
            }
            // `**p` reads through two pointers; the lexer sees a power sign.
            Some(Tok::Caret) => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Deref(Box::new(Expr::Deref(Box::new(expr)))))
            }
            Some(Tok::PlusPlus) => self.parse_prefix_step(1),
            Some(Tok::MinusMinus) => self.parse_prefix_step(-1),
            _ => self.parse_power(),
        }
    }

    fn parse_prefix_step(&mut self, delta: i8) -> Result<Expr, String> {
        self.advance();
        let target = self.parse_unary()?;
        prefix_step(target, delta)
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;

        loop {
            match self.peek_infix() {
                Some(Tok::LParen) => {
                    // Function call
                    if let Expr::Var(name) = expr {
                        // A function may share its name with a `static`.
                        let name = name.split('\0').next().unwrap_or_default().to_string();
                        self.advance();
                        let args = self.parse_args()?;
                        self.expect(Tok::RParen)?;
                        expr = Expr::Call(name, args);
                    } else {
                        break;
                    }
                }
                Some(Tok::LBracket) => {
                    self.advance();
                    if self.peek() == Some(&Tok::LBracket) {
                        self.advance();
                        let index = self.parse_expr()?;
                        self.expect(Tok::RBracket)?;
                        self.expect(Tok::RBracket)?;
                        expr = Expr::Flat(Box::new(expr), Box::new(index));
                        continue;
                    }
                    let mut indices = Vec::new();
                    while self.peek() != Some(&Tok::RBracket) {
                        indices.push(self.parse_assignment()?);
                        if self.peek() != Some(&Tok::Comma) {
                            break;
                        }
                        self.advance();
                    }
                    self.expect(Tok::RBracket)?;
                    expr = Expr::Index(Box::new(expr), indices);
                }
                Some(Tok::Dot | Tok::Arrow) => {
                    // `p->x` is `(*p).x`.
                    if self.advance() == Some(Tok::Arrow) {
                        expr = Expr::Deref(Box::new(expr));
                    }
                    let Some(Tok::Ident(field)) = self.advance() else {
                        return Err("expected a member name".to_string());
                    };
                    expr = Expr::Member(Box::new(expr), field);
                }
                Some(Tok::Bang) => {
                    self.advance();
                    expr = Expr::Call("fact".to_string(), vec![expr]);
                }
                Some(&(Tok::PlusPlus | Tok::MinusMinus)) => {
                    let delta = if self.peek() == Some(&Tok::PlusPlus) {
                        1
                    } else {
                        -1
                    };
                    expr = match postfix_step(expr, delta) {
                        Ok(stepped) => stepped,
                        Err(unchanged) => {
                            expr = unchanged;
                            break;
                        }
                    };
                    self.advance();
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.advance() {
            Some(Tok::Number(s)) => Ok(Expr::Number(s)),
            Some(Tok::String(s)) => Ok(Expr::Str(s)),
            // As in `n >= 1 || quit "too small"`.
            Some(Tok::Ident(s)) if s == "quit" && matches!(self.peek(), Some(Tok::String(_))) => {
                let message = self.parse_primary()?;
                Ok(Expr::Quit(Some(Box::new(message)), false))
            }
            Some(Tok::Ident(s)) if s == "mat" && self.peek() == Some(&Tok::LBracket) => {
                self.parse_mat_shape()
            }
            // As values, these are the variable they make.
            Some(Tok::Ident(s)) if s == "mat" && matches!(self.peek(), Some(Tok::Ident(_))) => {
                self.parse_mat(Scope::Current)
            }
            Some(Tok::Ident(s))
                if s == "obj"
                    && matches!(self.peek(), Some(Tok::Ident(_)))
                    && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_))) =>
            {
                self.parse_obj(Scope::Current)
            }
            Some(Tok::Ident(s)) if s == "obj" && matches!(self.peek(), Some(Tok::Ident(_))) => {
                let Some(Tok::Ident(kind)) = self.advance() else {
                    return Err("expected object type name".to_string());
                };
                if self.peek() != Some(&Tok::LBrace) {
                    return Ok(Expr::ObjNew(kind));
                }
                // `obj t {a,b}`, with values or not, defines the type too.
                let define = Expr::ObjDef(kind.clone(), self.parse_fields()?);
                let value = self.parse_initialisers(Expr::ObjNew(kind))?;
                Ok(Expr::Block(vec![define, value]))
            }
            Some(Tok::Ident(s)) if matches!(s.as_str(), "global" | "local" | "static") => {
                self.parse_declared(&s)
            }
            Some(Tok::Ident(s)) => Ok(Expr::Var(self.files.name(&s))),
            Some(Tok::LParen) => {
                let declares = |t: &Tok| matches!(t, Tok::Ident(w) if matches!(w.as_str(), "global" | "local" | "static"));
                let expr = match self.peek().is_some_and(declares) {
                    true => self.parse_comma()?,
                    false => self.parse_statement()?,
                };
                self.expect(Tok::RParen)?;
                Ok(expr)
            }
            _ => Err("expected expression".to_string()),
        }
    }

    /// Arguments of a call; as in calc, a blank one is null.
    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        let mut args = Vec::new();
        if self.peek() == Some(&Tok::RParen) {
            return Ok(args);
        }
        loop {
            args.push(match self.peek() {
                Some(Tok::Comma | Tok::RParen) => Expr::Block(Vec::new()),
                Some(Tok::Backtick) => {
                    self.pos += 1;
                    Expr::Ref(Box::new(self.parse_expr()?))
                }
                Some(Tok::Ident(w)) if matches!(w.as_str(), "global" | "local" | "static") => {
                    self.parse_assignment()?
                }
                // An object as a value, not the statement that declares one.
                Some(Tok::Ident(w))
                    if w == "obj" && matches!(self.toks.get(self.pos + 2), Some(Tok::LBrace)) =>
                {
                    self.parse_assignment()?
                }
                _ => self.parse_expr()?,
            });
            if self.peek() != Some(&Tok::Comma) {
                return Ok(args);
            }
            self.advance();
        }
    }
}

pub fn parse(src: &str) -> Result<Vec<Expr>, String> {
    Ok(parse_lines(src)?.into_iter().flatten().collect())
}

/// The statements of `src`, grouped by the line they begin on.
pub fn parse_lines(src: &str) -> Result<Vec<Vec<Expr>>, String> {
    parse_within(src, &mut StaticNames::default())
}

/// `parse_lines` of code within a file's `static` names, which it may change.
pub fn parse_within(src: &str, files: &mut StaticNames) -> Result<Vec<Vec<Expr>>, String> {
    let (toks, lines) = lex_lines(src)?;
    let mut parser = Parser::new(toks, lines);
    parser.files = files.clone();
    let mut exprs: Vec<Vec<Expr>> = Vec::new();

    while parser.peek().is_some() {
        if parser.peek() == Some(&Tok::Semicolon) {
            parser.advance();
            continue;
        }
        let first = parser.peek().cloned();
        // As in calc, a line that begins with a command or a brace is run up to
        // where that ends, and then goes on as if it began there.
        let alone = exprs.last().is_some_and(|line| {
            matches!(
                line[..],
                [Expr::Braces(_)
                    | Expr::Define(..)
                    | Expr::Read(..)
                    | Expr::Undefine(_)
                    | Expr::Show(_)
                    | Expr::Help(_)
                    | Expr::OwnHelp(_)
                    | Expr::WriteGlobals(_)
                    | Expr::ChangeDir(_)]
            )
        });
        if parser.new_line() || exprs.is_empty() || alone {
            exprs.push(Vec::new());
        }
        parser.begun = parser.pos;
        let statement = parser.parse_statement()?;
        if let Some(line) = exprs.last_mut() {
            line.append(&mut parser.early);
            line.push(statement);
        }
        // A new line ends a statement. `read`, and whatever precedes a
        // `define`, need no `;` even on the same line.
        let command = matches!(first, Some(Tok::Ident(w)) if w == "read")
            || matches!(
                exprs.last().and_then(|line| line.last()),
                Some(Expr::DoWhile(..))
            );
        if parser.peek() == Some(&Tok::Semicolon) {
            parser.advance();
        } else if !matches!(parser.peek(), None | Some(Tok::Define))
            && !command
            && !parser.after_block()
            && !parser.new_line()
        {
            return Err("expected ; or end of input".to_string());
        }
    }

    *files = parser.files;
    Ok(exprs)
}

/// Whether `body` declares `name` global, ending a file's `static` of it.
fn statics_ended(body: &Expr, name: &str) -> bool {
    match body {
        Expr::Global(names) => names.iter().any(|(n, _)| n == name),
        Expr::Decl(Scope::Global, vars) => vars.iter().any(|(n, _)| n == name),
        Expr::Block(items) | Expr::Braces(items) => items.iter().any(|e| statics_ended(e, name)),
        Expr::If(_, then, other) => {
            statics_ended(then, name) || other.as_ref().is_some_and(|e| statics_ended(e, name))
        }
        _ => false,
    }
}

/// The names that `body` declares global.
pub fn globals_in(body: &Expr) -> Vec<String> {
    let mut names = Vec::new();
    collect_globals(body, &mut names);
    names
}

fn collect_globals(e: &Expr, names: &mut Vec<String>) {
    match e {
        Expr::Global(vars) => names.extend(vars.iter().map(|(n, _)| n.clone())),
        Expr::Decl(Scope::Global, vars) => names.extend(vars.iter().map(|(n, _)| n.clone())),
        Expr::Block(items) | Expr::Braces(items) => {
            items.iter().for_each(|e| collect_globals(e, names))
        }
        Expr::If(_, then, other) => {
            collect_globals(then, names);
            if let Some(other) = other {
                collect_globals(other, names);
            }
        }
        Expr::While(_, body)
        | Expr::For(.., body)
        | Expr::CFor(.., body)
        | Expr::DoWhile(body, _)
        | Expr::Label(_, body) => collect_globals(body, names),
        _ => {}
    }
}

/// `++x` and `--x`. As in calc, a prefix step goes before the postfix steps
/// of the same operand, as in `++++a++++`.
fn prefix_step(target: Expr, delta: i8) -> Result<Expr, String> {
    match target {
        Expr::Step(name, after, false) => {
            let first = Expr::Step(name.clone(), delta, true);
            Ok(Expr::Block(vec![first, Expr::Step(name, after, false)]))
        }
        Expr::Block(mut items) if matches!(items.last(), Some(Expr::Step(_, _, false))) => {
            let after = items.pop().unwrap_or(Expr::Block(Vec::new()));
            let before = match items.pop() {
                Some(only) if items.is_empty() => only,
                last => {
                    items.extend(last);
                    Expr::Block(items)
                }
            };
            let stepped = prefix_step(before, delta)?;
            Ok(Expr::Block(vec![stepped, after]))
        }
        place if is_place(&place) => Ok(Expr::PlaceStep(Box::new(place), delta, true)),
        // `++a[i]++`: step once by both, so that the place is found only once.
        Expr::PlaceStep(place, after, false) => {
            let both = Expr::PlaceStep(place, after.saturating_add(delta), false);
            let first = Expr::Number(delta.to_string());
            Ok(Expr::Binary(BinOp::Add, Box::new(both), Box::new(first)))
        }
        target => {
            let Some(name) = assigned_name(&target).map(str::to_string) else {
                return Err("expected variable after ++ or --".to_string());
            };
            Ok(after_target(target, Expr::Step(name, delta, true)))
        }
    }
}

/// `x++` and `x--`, or `x` back when it cannot be stepped. Further steps add
/// up, the value staying the one before them all.
fn postfix_step(target: Expr, delta: i8) -> Result<Expr, Expr> {
    match target {
        Expr::Step(name, before, false) => {
            Ok(Expr::Step(name, before.saturating_add(delta), false))
        }
        Expr::PlaceStep(place, before, false) => {
            Ok(Expr::PlaceStep(place, before.saturating_add(delta), false))
        }
        Expr::Block(mut items) if matches!(items.last(), Some(Expr::Step(_, _, false))) => {
            if let Some(Expr::Step(_, before, _)) = items.last_mut() {
                *before = before.saturating_add(delta);
            }
            Ok(Expr::Block(items))
        }
        Expr::Var(name) => Ok(Expr::Step(name, delta, false)),
        place if is_place(&place) => Ok(Expr::PlaceStep(Box::new(place), delta, false)),
        target => match assigned_name(&target).map(str::to_string) {
            Some(name) => Ok(after_target(target, Expr::Step(name, delta, false))),
            None => Err(target),
        },
    }
}

/// Whether `expr` picks one of two variables.
fn assignable_choice(expr: &Expr) -> bool {
    let target = |e: &Expr| assigned_name(e).is_some() || assignable_choice(e);
    match expr {
        Expr::If(_, yes, Some(no)) => target(yes) && target(no),
        Expr::Binary(BinOp::Or | BinOp::And, a, b) => target(a) && target(b),
        _ => false,
    }
}

/// `expr op= value`, where `expr` is one that `assignable_choice` accepts.
fn assign_choice(expr: Expr, op: Option<BinOp>, value: Expr) -> Expr {
    let choose = |c: Expr, yes: Expr, no: Expr| {
        let yes = assign_choice(yes, op, value.clone());
        let no = assign_choice(no, op, value.clone());
        Expr::If(Box::new(c), Box::new(yes), Some(Box::new(no)))
    };
    match expr {
        Expr::If(c, yes, Some(no)) => choose(*c, *yes, *no),
        Expr::Binary(BinOp::Or, a, b) => choose((*a).clone(), *a, *b),
        Expr::Binary(BinOp::And, a, b) => choose((*a).clone(), *b, *a),
        target => {
            let name = assigned_name(&target).unwrap_or_default().to_string();
            let value = match op {
                Some(op) => {
                    let var = Box::new(Expr::Var(name.clone()));
                    Expr::Compound(op, var, Box::new(value))
                }
                None => value,
            };
            after_target(target, Expr::Assign(name, Box::new(value)))
        }
    }
}

/// The variable that `expr` leaves assignable, as in `(a = 3) = 4` or `++++a`.
fn assigned_name(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Var(name) | Expr::Assign(name, _) | Expr::Step(name, _, true) => Some(name),
        Expr::Block(items) => items.last().and_then(assigned_name),
        _ => None,
    }
}

/// Whether `expr` names an element or member of a variable.
pub fn is_place(expr: &Expr) -> bool {
    match expr {
        Expr::Deref(_) => true,
        Expr::Call(name, args) => name == "param" && args.len() == 1,
        Expr::Index(base, _) | Expr::Flat(base, _) | Expr::Member(base, _) => {
            matches!(**base, Expr::Var(_)) || is_place(base)
        }
        _ => false,
    }
}

/// Evaluate `target` for its effect, if it has one, and then `then`.
fn after_target(target: Expr, then: Expr) -> Expr {
    match target {
        Expr::Var(_) => then,
        other => Expr::Block(vec![other, then]),
    }
}
