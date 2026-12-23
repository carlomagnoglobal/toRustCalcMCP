//! Parser: build an AST from tokens using Pratt parsing.

use crate::lexer::{lex, Tok};

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(String),
    Str(String),
    Var(String),
    Assign(String, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Index(Box<Expr>, Box<Expr>), // list[index]
    // Control flow
    Define(String, Vec<String>, Box<Expr>), // name, params, body
    If(Box<Expr>, Box<Expr>, Option<Box<Expr>>), // cond, then_branch, else_branch
    While(Box<Expr>, Box<Expr>),            // cond, body
    For(String, Box<Expr>, Box<Expr>, Box<Expr>), // var, start, end, body
    Block(Vec<Expr>),                       // sequence of statements
    Print(Vec<Expr>),                       // print args
    CFor(Box<Expr>, Box<Expr>, Box<Expr>, Box<Expr>), // init, cond, step, body
    Local(Vec<(String, Option<Expr>)>),
    Global(Vec<(String, Option<Expr>)>),
    Return(Option<Box<Expr>>),
    Break,
    Continue,
    Step(String, i8, bool), // name, +1 or -1, prefix
    Undefine(Vec<String>),  // user functions to remove; empty for all
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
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
    BitOr,
    Shl,
    Shr,
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>) -> Self {
        Parser { toks, pos: 0 }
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
                "local" => Ok(Expr::Local(self.parse_declarations()?)),
                "global" => Ok(Expr::Global(self.parse_declarations()?)),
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

    /// A statement, allowing the comma operator: `a, b` yields `b`.
    fn parse_statement(&mut self) -> Result<Expr, String> {
        let undefine = matches!(self.peek(), Some(Tok::Ident(s)) if s == "undefine");
        // `undefine("x")` is still the builtin that deletes a variable.
        if undefine && matches!(self.toks.get(self.pos + 1), Some(Tok::Ident(_) | Tok::Star)) {
            return self.parse_undefine();
        }
        let first = self.parse_expr()?;
        self.parse_comma_tail(first)
    }

    fn parse_undefine(&mut self) -> Result<Expr, String> {
        self.advance();
        let mut names = Vec::new();
        loop {
            match self.advance() {
                Some(Tok::Ident(name)) => names.push(name),
                Some(Tok::Star) => return Ok(Expr::Undefine(Vec::new())),
                _ => return Err("expected function name after undefine".to_string()),
            }
            if self.peek() != Some(&Tok::Comma) {
                return Ok(Expr::Undefine(names));
            }
            self.advance();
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
            // calc allows a trailing comma, as in `errcount(0),;`.
            if self.at_end() {
                break;
            }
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
        let mut names = Vec::new();
        loop {
            let Some(Tok::Ident(name)) = self.advance() else {
                return Err("expected variable name".to_string());
            };
            let init = if self.peek() == Some(&Tok::Equal) {
                self.advance();
                Some(self.parse_assignment()?)
            } else {
                None
            };
            names.push((name, init));
            if self.peek() != Some(&Tok::Comma) {
                return Ok(names);
            }
            self.advance();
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
                | Tok::Pipe
                | Tok::Shl
                | Tok::Shr
                | Tok::OrOr,
            ) => {
                self.pos = start;
                self.parse_assignment()
            }
            _ => Ok(inner),
        }
    }

    /// A loop or branch body; a bare `;` is an empty one.
    fn parse_body(&mut self) -> Result<Expr, String> {
        if self.peek() == Some(&Tok::Semicolon) {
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
        if self.peek() != Some(&Tok::RParen) {
            loop {
                match self.advance() {
                    Some(Tok::Ident(p)) => params.push(p),
                    _ => return Err("expected parameter name".to_string()),
                }
                if self.peek() == Some(&Tok::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Tok::RParen)?;
        let body = if self.peek() == Some(&Tok::LBrace) {
            self.parse_block()?
        } else {
            self.expect(Tok::Equal)?;
            self.parse_assignment()?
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
            let e = if self.peek() == Some(&end) {
                empty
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

    fn parse_print(&mut self) -> Result<Expr, String> {
        self.expect(Tok::Print)?;
        let mut args = Vec::new();
        if self.peek() != Some(&Tok::Semicolon)
            && self.peek() != Some(&Tok::RParen)
            && self.peek().is_some()
        {
            loop {
                args.push(self.parse_assignment()?);
                if self.peek() == Some(&Tok::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        Ok(Expr::Print(args))
    }

    fn parse_block(&mut self) -> Result<Expr, String> {
        self.expect(Tok::LBrace)?;
        let mut stmts = Vec::new();
        while self.peek() != Some(&Tok::RBrace) && self.peek().is_some() {
            stmts.push(self.parse_statement()?);
            if self.peek() == Some(&Tok::Semicolon) {
                self.advance();
            } else if self.peek() != Some(&Tok::RBrace) && !self.after_block() {
                break;
            }
        }
        self.expect(Tok::RBrace)?;
        Ok(Expr::Block(stmts))
    }

    fn parse_assignment(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_logical_or()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Equal) => None,
                Some(&Tok::OpEqual(op)) => Some(match op {
                    "+" => BinOp::Add,
                    "-" => BinOp::Sub,
                    "*" => BinOp::Mul,
                    "/" => BinOp::Div,
                    "//" => BinOp::IntDiv,
                    "%" => BinOp::Mod,
                    "^" => BinOp::Pow,
                    "&" => BinOp::BitAnd,
                    "|" => BinOp::BitOr,
                    "<<" => BinOp::Shl,
                    _ => BinOp::Shr,
                }),
                _ => return Ok(expr),
            };
            let Some(name) = assigned_name(&expr).map(str::to_string) else {
                return Ok(expr);
            };
            self.advance();
            // As in calc, `=` groups to the right and `+=` and friends to the left.
            let value = match op {
                None => self.parse_assignment()?,
                Some(op) => {
                    let rhs = self.parse_logical_or()?;
                    Expr::Binary(op, Box::new(Expr::Var(name.clone())), Box::new(rhs))
                }
            };
            expr = after_target(expr, Expr::Assign(name, Box::new(value)));
        }
    }

    fn parse_logical_or(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_logical_and()?;
        while self.peek() == Some(&Tok::OrOr) {
            self.advance();
            let right = self.parse_logical_and()?;
            expr = Expr::Binary(BinOp::Or, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_comparison()?;
        while self.peek() == Some(&Tok::AndAnd) {
            self.advance();
            let right = self.parse_comparison()?;
            expr = Expr::Binary(BinOp::And, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_addition()?;

        loop {
            let op = match self.peek() {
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
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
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
            let op = match self.peek() {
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
        while self.peek() == Some(&Tok::Pipe) {
            self.advance();
            let right = self.parse_bit_and()?;
            expr = Expr::Binary(BinOp::BitOr, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    fn parse_bit_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_unary()?;
        while self.peek() == Some(&Tok::Amp) {
            self.advance();
            let right = self.parse_unary()?;
            expr = Expr::Binary(BinOp::BitAnd, Box::new(expr), Box::new(right));
        }
        Ok(expr)
    }

    /// `^`, `<<` and `>>` share one right-associative level, above unary signs.
    fn parse_power(&mut self) -> Result<Expr, String> {
        let expr = self.parse_postfix()?;
        let op = match self.peek() {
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
            Some(Tok::PlusPlus) => self.parse_prefix_step(1),
            Some(Tok::MinusMinus) => self.parse_prefix_step(-1),
            _ => self.parse_power(),
        }
    }

    fn parse_prefix_step(&mut self, delta: i8) -> Result<Expr, String> {
        self.advance();
        let target = self.parse_unary()?;
        let Some(name) = assigned_name(&target).map(str::to_string) else {
            return Err("expected variable after ++ or --".to_string());
        };
        Ok(after_target(target, Expr::Step(name, delta, true)))
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;

        loop {
            match self.peek() {
                Some(Tok::LParen) => {
                    // Function call
                    if let Expr::Var(name) = expr {
                        self.advance();
                        let args = self.parse_args()?;
                        self.expect(Tok::RParen)?;
                        expr = Expr::Call(name, args);
                    } else {
                        break;
                    }
                }
                Some(Tok::LBracket) => {
                    // List indexing: expr[index]
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(Tok::RBracket)?;
                    expr = Expr::Index(Box::new(expr), Box::new(index));
                }
                Some(Tok::Bang) => {
                    self.advance();
                    expr = Expr::Call("fact".to_string(), vec![expr]);
                }
                Some(&(Tok::PlusPlus | Tok::MinusMinus)) => {
                    let Expr::Var(name) = &expr else { break };
                    let delta = if self.peek() == Some(&Tok::PlusPlus) {
                        1
                    } else {
                        -1
                    };
                    expr = Expr::Step(name.clone(), delta, false);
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
            Some(Tok::Ident(s)) => Ok(Expr::Var(s)),
            Some(Tok::LParen) => {
                let expr = self.parse_statement()?;
                self.expect(Tok::RParen)?;
                Ok(expr)
            }
            _ => Err("expected expression".to_string()),
        }
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        let mut args = Vec::new();
        if self.peek() != Some(&Tok::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if self.peek() == Some(&Tok::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        Ok(args)
    }
}

pub fn parse(src: &str) -> Result<Vec<Expr>, String> {
    let toks = lex(src)?;
    let mut parser = Parser::new(toks);
    let mut exprs = Vec::new();

    while parser.peek().is_some() {
        if parser.peek() == Some(&Tok::Semicolon) {
            parser.advance();
            continue;
        }
        exprs.push(parser.parse_statement()?);
        if parser.peek() == Some(&Tok::Semicolon) {
            parser.advance();
        } else if parser.peek().is_some() && !parser.after_block() {
            return Err("expected ; or end of input".to_string());
        }
    }

    Ok(exprs)
}

/// The variable that `expr` leaves assignable, as in `(a = 3) = 4` or `++++a`.
fn assigned_name(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Var(name) | Expr::Assign(name, _) | Expr::Step(name, _, true) => Some(name),
        Expr::Block(items) => items.last().and_then(assigned_name),
        _ => None,
    }
}

/// Evaluate `target` for its effect, if it has one, and then `then`.
fn after_target(target: Expr, then: Expr) -> Expr {
    match target {
        Expr::Var(_) => then,
        other => Expr::Block(vec![other, then]),
    }
}
