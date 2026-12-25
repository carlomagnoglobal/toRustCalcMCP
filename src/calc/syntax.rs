//! calc's check of a command before it runs: its compiler without the code it
//! makes, for calc's own errors, warnings and line numbers.
//!
//! Translated to Rust from calc's `token.c`, `codegen.c`, `addop.c`, `label.c`
//! and `symbol.c`, and changed: it emits no code, and it knows this port's
//! `for name = first, last` loop.
//!
//! Copyright (C) 1999-2007,2014,2017,2021-2023  David I. Bell, Landon Curt
//! Noll and Ernest Bowen
//!
//! calc is free software; it is under version 2.1 of the GNU Lesser General
//! Public License, as is this file: see `COPYING-LGPL`.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// The fewest and most arguments of each of calc's builtins.
const ARITY: &str = include_str!("arity.txt");

/// The most dimensions a matrix can have.
const MAX_DIMENSIONS: usize = 4;
/// The most characters in a name.
const MAX_NAME: usize = 256;
/// The most labels in a function.
const MAX_LABELS: usize = 100;

fn arity(name: &str) -> Option<(usize, usize)> {
    static TABLE: OnceLock<HashMap<&str, (usize, usize)>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let row = |line: &'static str| {
            let mut words = line.split(' ');
            let name = words.next()?;
            let mut number = || words.next()?.parse().ok();
            Some((name, (number()?, number()?)))
        };
        ARITY.lines().filter_map(row).collect()
    });
    table.get(name).copied()
}

/// What a name stands for outside the command being checked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    Nothing,
    Global,
    Static,
}

/// What the compiler remembers from one command to the next.
#[derive(Clone, Default, Debug)]
pub struct Memory {
    /// Element names, numbered as they are first seen.
    elements: HashMap<String, usize>,
    objects: HashMap<String, Vec<String>>,
    /// Every name that was called or defined as a function.
    functions: HashSet<String>,
}

impl Memory {
    /// The number of an element's name, given one if it is new.
    pub fn number(&mut self, element: &str) -> usize {
        let next = self.elements.len();
        *self.elements.entry(element.to_string()).or_insert(next)
    }
}

/// The session as the checker sees it.
pub struct Session<'a> {
    pub variable: &'a dyn Fn(&str) -> Known,
    /// Whether there is a global variable, even behind a `static`.
    pub global: &'a dyn Fn(&str) -> bool,
    /// Whether there is a user function of this name.
    pub function: &'a dyn Fn(&str) -> bool,
    /// Whether the port takes this many arguments where calc does not.
    pub accepts: &'a dyn Fn(&str, usize) -> bool,
    pub redeclared: bool,
    pub duplicated: bool,
    /// Whether to go on after an error, and after how many no more.
    pub goes_on: bool,
    pub most_errors: usize,
    /// Whether this is a string for `eval`, where a new line ends nothing.
    pub nested: bool,
}

/// A command of the source, as calc would take it.
#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    /// Where the next command begins, and on which line.
    pub end: usize,
    pub line: usize,
    /// Errors and, with `true`, warnings, in the order they were found.
    pub messages: Vec<(bool, String)>,
    pub errors: usize,
    /// A `show` that names nothing asks for the list of what there is.
    pub hint: bool,
    /// The quote that a string at its start lacks. calc says so, and yet runs
    /// the line.
    pub quote: Option<char>,
    /// The source ended inside the command.
    pub cut_off: bool,
    /// The variables it makes, which begin as 0.
    pub new: Vec<String>,
    /// The `static` names outside functions and the object types that it
    /// declares, which calc makes even if the command has errors.
    pub statics: Vec<String>,
    pub objects: Vec<(String, Vec<String>)>,
    /// The functions it removes, with `None` for all of them, and the `static`
    /// names it ends. calc does so while it reads the command.
    pub undefined: Vec<Option<String>>,
    pub ended: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
enum Tok {
    Eof,
    NewLine,
    Semicolon,
    Colon,
    Comma,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Question,
    Backquote,
    Period,
    Arrow,
    Old,
    Str,
    Number(Constant),
    Imaginary,
    Symbol(String),
    Key(&'static str),
    Assign,
    /// `op=`.
    OpAssign,
    PlusPlus,
    MinusMinus,
    Not,
    Op(&'static str),
    /// `@` and `$`, which nothing takes.
    Stray,
}

/// What matters of a constant for whether a sum of constants is one.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Constant {
    zero: bool,
    whole: bool,
}

/// The last instruction calc would have made.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Code {
    None,
    Number(Constant),
    /// Others that `OP_POP` drops with a warning.
    Constant,
    Undefined,
    Other,
}

const VALUE: u8 = 1;
const ASSIGNS: u8 = 4;

/// The rest of the source is not to be read: an error, and no going on.
struct Stop;

type Step<T> = Result<T, Stop>;

#[derive(Clone, Copy)]
enum Skip {
    Nothing,
    ToComma,
    ToSemicolon,
}

/// Where a statement is: what may stand in it.
#[derive(Clone, Copy, Default)]
struct Within {
    in_loop: bool,
    can_break: bool,
    in_switch: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    /// Not declared but used.
    Use,
    Global,
    Local,
    Static,
}

struct Checker<'a> {
    source: &'a str,
    at: usize,
    line: usize,
    file: Option<&'a str>,
    session: &'a Session<'a>,
    memory: &'a mut Memory,

    newlines: bool,
    token: Tok,
    token_at: usize,
    token_line: usize,
    rescan: bool,

    messages: Vec<(bool, String)>,
    hint: bool,
    quote: Option<char>,
    /// Errors in all, and since the function or line began.
    errors: usize,
    counted: usize,
    cut_off: bool,
    new: Vec<String>,

    in_function: bool,
    params: HashSet<String>,
    locals: HashSet<String>,
    /// What this command declares outside functions and inside one.
    declared: HashMap<String, Known>,
    objects: Vec<(String, Vec<String>)>,
    undefined: Vec<Option<String>>,
    ended: Vec<String>,
    own_statics: HashSet<String>,
    labels: Vec<(String, bool)>,
    last: Code,
    before: Code,
    /// Whether the `default` of each `switch` around this one was seen.
    defaults: Vec<bool>,
}

/// Check the command that begins at `at`. `None` if there are no more.
pub fn command(
    source: &str,
    at: usize,
    line: usize,
    file: Option<&str>,
    session: &Session,
    memory: &mut Memory,
) -> Option<Command> {
    let mut checker = Checker {
        source,
        at,
        line,
        file,
        session,
        memory,
        newlines: !session.nested,
        token: Tok::Eof,
        token_at: at,
        token_line: line,
        rescan: false,
        messages: Vec::new(),
        hint: false,
        quote: None,
        errors: 0,
        counted: 0,
        cut_off: false,
        new: Vec::new(),
        in_function: false,
        params: HashSet::new(),
        locals: HashSet::new(),
        declared: HashMap::new(),
        objects: Vec::new(),
        undefined: Vec::new(),
        ended: Vec::new(),
        own_statics: HashSet::new(),
        labels: Vec::new(),
        last: Code::None,
        before: Code::None,
        defaults: Vec::new(),
    };
    let stopped = match checker.command() {
        Ok(false) if checker.messages.is_empty() => return None,
        Ok(false) => false,
        Ok(true) => false,
        Err(Stop) => true,
    };
    let (end, line) = match (stopped, checker.rescan) {
        (true, _) => (source.len(), checker.line),
        (false, true) => (checker.token_at, checker.token_line),
        (false, false) => (checker.at, checker.line),
    };
    Some(Command {
        end,
        line,
        messages: checker.messages,
        errors: checker.errors,
        hint: checker.hint,
        quote: checker.quote,
        cut_off: checker.cut_off,
        new: checker.new,
        statics: checker
            .declared
            .into_iter()
            .filter(|(_, known)| *known == Known::Static)
            .map(|(name, _)| name)
            .collect(),
        objects: checker.objects,
        undefined: checker.undefined,
        ended: checker.ended,
    })
}

impl Checker<'_> {
    // Characters and tokens.

    fn peek(&self) -> Option<char> {
        self.source[self.at..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        match c {
            Some(c) => {
                self.at += c.len_utf8();
                self.line += usize::from(c == '\n');
            }
            None => self.cut_off = true,
        }
        c
    }

    fn follows(&mut self, wanted: char) -> bool {
        let yes = self.peek() == Some(wanted);
        if yes {
            self.next();
        }
        yes
    }

    fn mode(&mut self, newlines: bool) -> bool {
        std::mem::replace(&mut self.newlines, newlines)
    }

    fn get(&mut self) -> Step<Tok> {
        if !std::mem::take(&mut self.rescan) {
            self.token = self.scan()?;
        }
        Ok(self.token.clone())
    }

    fn unget(&mut self) {
        self.rescan = true;
    }

    /// Take the next token if it is this one.
    fn take(&mut self, wanted: &Tok) -> Step<bool> {
        let same = self.get()? == *wanted;
        self.rescan = !same;
        Ok(same)
    }

    fn scan(&mut self) -> Step<Tok> {
        loop {
            (self.token_at, self.token_line) = (self.at, self.line);
            let Some(c) = self.next() else {
                return Ok(Tok::Eof);
            };
            return Ok(match c {
                ' ' | '\t' | '\r' | '\0' | '\x07' | '\x08' | '\x0b' | '\x0c' => continue,
                '\n' if self.newlines => Tok::NewLine,
                '\n' => continue,
                '{' => Tok::LeftBrace,
                '}' => Tok::RightBrace,
                '(' => Tok::LeftParen,
                ')' => Tok::RightParen,
                '[' => Tok::LeftBracket,
                ']' => Tok::RightBracket,
                ';' => Tok::Semicolon,
                ':' => Tok::Colon,
                ',' => Tok::Comma,
                '?' => Tok::Question,
                '`' => Tok::Backquote,
                '@' | '$' => Tok::Stray,
                '"' | '\'' => self.string(c)?,
                '=' if self.follows('=') => Tok::Op("=="),
                '=' => Tok::Assign,
                '+' if self.follows('+') => Tok::PlusPlus,
                '-' if self.follows('-') => Tok::MinusMinus,
                '-' if self.follows('>') => Tok::Arrow,
                '*' if self.follows('*') => self.operator("^"),
                '/' if self.follows('*') => {
                    self.comment()?;
                    continue;
                }
                '/' if self.follows('/') => self.operator("//"),
                '<' if self.follows('<') => self.operator("<<"),
                '>' if self.follows('>') => self.operator(">>"),
                '<' if self.follows('=') => Tok::Op("<="),
                '>' if self.follows('=') => Tok::Op(">="),
                '<' => Tok::Op("<"),
                '>' => Tok::Op(">"),
                '&' if self.follows('&') => Tok::Op("&&"),
                '|' if self.follows('|') => Tok::Op("||"),
                '!' if self.follows('=') => Tok::Op("!="),
                '!' => Tok::Not,
                '#' if self.follows('!') || self.follows('#') => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.next();
                    }
                    continue;
                }
                '#' if self.peek() == Some('\n') => continue,
                '\\' if self.follows('\n') => continue,
                '^' => self.operator("^"),
                '+' => self.operator("+"),
                '-' => self.operator("-"),
                '*' => self.operator("*"),
                '/' => self.operator("/"),
                '%' => self.operator("%"),
                '&' => self.operator("&"),
                '|' => self.operator("|"),
                '#' => self.operator("#"),
                '~' => self.operator("~"),
                '\\' => self.operator("\\"),
                '_' => self.symbol(c)?,
                c if c.is_ascii_alphabetic() => self.symbol(c)?,
                c if c.is_ascii_digit() || c == '.' => self.number()?,
                c => {
                    self.error(Skip::Nothing, format!("Unknown token character '{c}'"))?;
                    continue;
                }
            });
        }
    }

    fn operator(&mut self, name: &'static str) -> Tok {
        match self.follows('=') {
            true => Tok::OpAssign,
            false => Tok::Op(name),
        }
    }

    fn comment(&mut self) -> Step<()> {
        loop {
            match self.next() {
                Some('*') if self.follows('/') => return Ok(()),
                Some('\0') | None => return self.say("Unterminated comment"),
                Some(_) => {}
            }
        }
    }

    fn string(&mut self, mut quote: char) -> Step<Tok> {
        loop {
            match self.peek() {
                None => {
                    self.next();
                    self.say("Unterminated string constant")?;
                    return Ok(Tok::Str);
                }
                Some('\n') if self.newlines => {
                    self.quote = Some(quote);
                    self.say("Unterminated string constant")?;
                    return Ok(Tok::Str);
                }
                Some('\\') => {
                    self.next();
                    self.next();
                }
                Some(c) if c == quote => {
                    self.next();
                    let blank = |c: char| c == ' ' || c == '\t' || (c == '\n' && !self.newlines);
                    let mut at = self.at;
                    let mut line = self.line;
                    let mut joined = None;
                    for c in self.source[self.at..].chars() {
                        if !blank(c) {
                            joined = Some(c).filter(|c| matches!(c, '"' | '\''));
                            break;
                        }
                        at += c.len_utf8();
                        line += usize::from(c == '\n');
                    }
                    (self.at, self.line) = (at, line);
                    match joined {
                        Some(c) => {
                            self.next();
                            quote = c;
                        }
                        None => return Ok(Tok::Str),
                    }
                }
                Some(_) => {
                    self.next();
                }
            }
        }
    }

    fn symbol(&mut self, first: char) -> Step<Tok> {
        let mut name = String::from(first);
        while let Some(c) = self
            .peek()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        {
            self.next();
            name.push(c);
        }
        if name.len() > MAX_NAME {
            name.truncate(MAX_NAME);
            self.say("Symbol too long")?;
        }
        Ok(match name.as_str() {
            "if" => Tok::Key("if"),
            "else" => Tok::Key("else"),
            "for" => Tok::Key("for"),
            "while" => Tok::Key("while"),
            "do" => Tok::Key("do"),
            "continue" => Tok::Key("continue"),
            "break" => Tok::Key("break"),
            "goto" => Tok::Key("goto"),
            "return" => Tok::Key("return"),
            "local" => Tok::Key("local"),
            "global" => Tok::Key("global"),
            "static" => Tok::Key("static"),
            "switch" => Tok::Key("switch"),
            "case" => Tok::Key("case"),
            "default" => Tok::Key("default"),
            "quit" | "exit" => Tok::Key("quit"),
            "define" => Tok::Key("define"),
            "read" => Tok::Key("read"),
            "show" => Tok::Key("show"),
            "help" | "man" => Tok::Key("help"),
            "write" => Tok::Key("write"),
            "mat" => Tok::Key("mat"),
            "obj" => Tok::Key("obj"),
            "print" => Tok::Key("print"),
            "cd" => Tok::Key("cd"),
            "undefine" => Tok::Key("undefine"),
            "abort" => Tok::Key("abort"),
            _ => Tok::Symbol(name),
        })
    }

    /// The number that begins with the character before `at`.
    fn number(&mut self) -> Step<Tok> {
        let start = self.at - 1;
        let bytes = self.source.as_bytes();
        let byte = |at: usize| bytes.get(at).copied().unwrap_or(0);
        if byte(start) == b'.' && byte(start + 1).is_ascii_alphabetic() {
            return Ok(Tok::Period);
        }
        // Read as much as is still the beginning of a number.
        let mut end = start + 1;
        while end <= bytes.len() {
            match length(&bytes[start..end]) {
                None => {
                    self.at = end - 1;
                    self.say("Badly formatted number")?;
                    return Ok(Tok::Number(Constant {
                        zero: true,
                        whole: true,
                    }));
                }
                Some(n) if n < end - start => break,
                Some(_) => end += 1,
            }
        }
        self.at = end - 1;
        let text = &self.source[start..self.at];
        if text == "." {
            return Ok(Tok::Old);
        }
        if text.ends_with(['i', 'I']) {
            return Ok(Tok::Imaginary);
        }
        let number = crate::number::parse_number(text);
        Ok(Tok::Number(Constant {
            zero: number
                .as_ref()
                .is_some_and(|n| *n == crate::ratio::Num::from_integer(0.into())),
            whole: number.is_some_and(|n| n.is_integer()),
        }))
    }

    // Messages.

    fn placed(&self, text: String) -> String {
        match self.file {
            Some(file) => format!("\"{file}\", line {}: {text}", self.line),
            None => text,
        }
    }

    fn warn(&mut self, text: impl Into<String>) {
        let text = self.placed(text.into());
        self.messages.push((true, format!("Warning: {text}")));
    }

    fn say(&mut self, text: &str) -> Step<()> {
        self.error(Skip::Nothing, text)
    }

    fn error(&mut self, skip: Skip, text: impl Into<String>) -> Step<()> {
        self.errors += 1;
        self.counted += 1;
        let text = self.placed(text.into());
        self.messages.push((false, text));
        if !self.session.goes_on {
            return Err(Stop);
        }
        let most = self.session.most_errors;
        if most > 0 && self.counted > most {
            let text = "Too many scan errors, compilation aborted.";
            self.messages.push((false, text.to_string()));
            return Err(Stop);
        }
        if matches!(skip, Skip::Nothing) {
            return Ok(());
        }
        self.unget();
        loop {
            match self.get()? {
                Tok::NewLine | Tok::Semicolon | Tok::LeftBrace | Tok::RightBrace | Tok::Eof => {
                    break
                }
                Tok::Comma if matches!(skip, Skip::ToComma) => break,
                _ => {}
            }
        }
        self.unget();
        Ok(())
    }

    // Instructions, as far as the warnings depend on them.

    fn begin(&mut self) {
        self.params.clear();
        self.locals.clear();
        self.labels.clear();
        self.defaults.clear();
        self.counted = 0;
        self.clear();
    }

    fn clear(&mut self) {
        self.last = Code::None;
        self.before = Code::None;
    }

    fn add(&mut self, code: Code) {
        self.before = self.last;
        self.last = code;
    }

    fn other(&mut self) {
        self.add(Code::Other);
    }

    /// Replace two constants by the result of an operator, if calc does so.
    fn arithmetic(&mut self, op: &str) {
        if let (Code::Number(_), Code::Number(b)) = (self.before, self.last) {
            let folds = match op {
                "/" => !b.zero,
                "^" => b.whole,
                "+" | "-" | "*" => true,
                _ => false,
            };
            if folds {
                self.before = Code::None;
                return;
            }
        }
        self.other();
    }

    fn negate(&mut self) {
        match &mut self.last {
            // A negative power is not worked out beforehand.
            Code::Number(n) => n.whole &= n.zero,
            _ => self.other(),
        }
    }

    fn value(&mut self) {
        // An address becomes the value there.
        if self.last == Code::Constant {
            self.last = Code::Other;
        }
    }

    fn pop(&mut self) {
        match self.last {
            Code::Number(_) | Code::Constant => {
                self.clear();
                self.warn("Constant before comma operator");
            }
            Code::Undefined => self.clear(),
            _ => self.other(),
        }
    }

    // Names.

    fn known(&self, name: &str) -> Known {
        if self.own_statics.contains(name) {
            return Known::Static;
        }
        match self.declared.get(name) {
            Some(known) => *known,
            None => (self.session.variable)(name),
        }
    }

    fn add_global(&mut self, name: &str) {
        if self.known(name) == Known::Nothing {
            self.new.push(name.to_string());
            self.declared.insert(name.to_string(), Known::Global);
        }
    }

    fn define(&mut self, name: &str, scope: Scope) {
        if self.params.contains(name) {
            if self.session.duplicated {
                let other = match scope {
                    Scope::Local => "local",
                    Scope::Global => "global",
                    _ => "static",
                };
                self.warn(format!("both {other} and parameter \"{name}\" defined"));
            }
        } else if self.locals.contains(name) {
            if scope == Scope::Local && self.session.redeclared {
                self.warn(format!("redeclaration of local \"{name}\""));
                return;
            }
            if self.session.duplicated {
                let other = match scope {
                    Scope::Global => "global",
                    _ => "static",
                };
                self.warn(format!("both local and {other} \"{name}\" defined"));
            }
        } else {
            match self.known(name) {
                Known::Static if scope == Scope::Global => {
                    self.own_statics.remove(name);
                    self.declared.insert(name.to_string(), Known::Global);
                    self.new.push(name.to_string());
                }
                Known::Global if scope == Scope::Global && self.session.redeclared => {
                    self.warn(format!("redeclaration of global \"{name}\""));
                    return;
                }
                _ => {}
            }
        }
        match scope {
            Scope::Local => {
                self.locals.insert(name.to_string());
            }
            Scope::Static if self.in_function => {
                self.own_statics.insert(name.to_string());
            }
            Scope::Static => {
                self.declared.insert(name.to_string(), Known::Static);
            }
            _ => self.add_global(name),
        }
    }

    /// Use a name, which outside functions an assignment defines.
    fn refer(&mut self, name: &str, scope: Scope, defines: bool) -> Step<()> {
        let local = self.params.contains(name) || self.locals.contains(name);
        match scope {
            Scope::Global => {
                if !local && self.known(name) == Known::Global {
                    self.warn("Unnecessary global specifier");
                }
                self.add_global(name);
            }
            Scope::Static if self.in_function => {
                self.own_statics.insert(name.to_string());
            }
            Scope::Static => {
                self.declared.insert(name.to_string(), Known::Static);
            }
            Scope::Local => {
                if !self.params.contains(name) && self.locals.contains(name) {
                    self.warn("Unnecessary local specifier");
                }
                self.locals.insert(name.to_string());
            }
            Scope::Use if local || self.known(name) != Known::Nothing => {}
            // The port's own: a function's name stands for the function.
            Scope::Use if !defines && (self.session.function)(name) => {}
            Scope::Use if self.in_function || !defines => {
                return self.say(&format!("\"{name}\" is undefined"));
            }
            Scope::Use => self.add_global(name),
        }
        self.add(Code::Constant);
        Ok(())
    }

    // Labels of `goto`.

    fn label(&mut self, name: String, here: bool) -> Step<()> {
        if let Some(label) = self.labels.iter_mut().find(|(n, _)| *n == name) {
            if here && label.1 {
                return self.say(&format!("Label \"{name}\" is multiply defined"));
            }
            label.1 |= here;
        } else if self.labels.len() >= MAX_LABELS {
            return self.say("Too many labels in use");
        } else {
            self.labels.push((name, here));
        }
        if here {
            self.clear();
        }
        Ok(())
    }

    fn check_labels(&mut self) -> Step<()> {
        for (name, here) in self.labels.clone() {
            if !here {
                self.say(&format!("Label \"{name}\" was never defined"))?;
            }
        }
        Ok(())
    }

    // Commands.

    /// One command; false if only blanks were left.
    fn command(&mut self) -> Step<bool> {
        if self.session.nested {
            self.evaluate()?;
            return Ok(true);
        }
        loop {
            match self.get()? {
                Tok::NewLine | Tok::Semicolon => {}
                Tok::Eof => return Ok(false),
                Tok::Key("define") => {
                    self.function()?;
                    self.own_statics.clear();
                    return Ok(true);
                }
                Tok::Key("help" | "read" | "write" | "cd") => {
                    self.words();
                    return Ok(true);
                }
                // The port's own command.
                Tok::Symbol(name)
                    if name == "rhelp"
                        && crate::help::asks_own(
                            &self.source[self.at..],
                            self.known(&name) != Known::Nothing,
                        ) =>
                {
                    self.words();
                    return Ok(true);
                }
                _ => {
                    self.unget();
                    // Errors are counted from here on, as in calc.
                    (self.errors, self.counted) = (0, 0);
                    self.evaluate()?;
                    return Ok(true);
                }
            }
        }
    }

    /// The file names after a command, where only blanks separate words.
    fn words(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                '\n' | ';' => return,
                '"' | '\'' => {
                    self.next();
                    while self.peek().is_some_and(|other| other != '\n') {
                        if self.next() == Some(c) {
                            break;
                        }
                    }
                }
                _ => {
                    self.next();
                }
            }
        }
    }

    fn evaluate(&mut self) -> Step<()> {
        self.in_function = false;
        self.begin();
        if self.get()? == Tok::LeftBrace {
            self.body(Within::default())?;
        } else {
            self.unget();
            loop {
                match self.get()? {
                    Tok::Semicolon => {}
                    Tok::NewLine | Tok::Eof => break,
                    _ => {
                        self.unget();
                        self.statement(Within::default())?;
                    }
                }
            }
        }
        self.check_labels()
    }

    fn function(&mut self) -> Step<()> {
        self.mode(false);
        let Tok::Symbol(name) = self.get()? else {
            return self.say("Function name was expected");
        };
        if arity(&name).is_some() {
            return self.error(Skip::ToSemicolon, "Using builtin function name");
        }
        self.memory.functions.insert(name.clone());
        self.in_function = true;
        self.begin();
        if self.get()? != Tok::LeftParen {
            return self.error(Skip::ToSemicolon, "Left parenthesis expected for function");
        }
        loop {
            let param = match self.get()? {
                Tok::RightParen => break,
                Tok::Symbol(param) => param,
                _ => {
                    let text = "Using non-identifier as function parameter";
                    return self.error(Skip::ToComma, text);
                }
            };
            if self.params.contains(&param) {
                self.say(&format!("Parameter \"{param}\" is already defined"))?;
            } else {
                self.params.insert(param);
            }
            let mut next = self.get()?;
            if next == Tok::Assign {
                self.assignment_op()?;
                self.other();
                self.clear();
                next = self.get()?;
            }
            match next {
                Tok::RightParen => break,
                Tok::Comma => {}
                _ => {
                    let text = "Using other than comma to separate parameters";
                    return self.error(Skip::ToComma, text);
                }
            }
        }
        match self.get()? {
            Tok::Assign => {
                self.mode(true);
                self.list()?;
            }
            Tok::LeftBrace => self.body(Within::default())?,
            _ => return self.say("Left brace or equals sign expected for function"),
        }
        self.check_labels()?;
        if self.counted > 0 {
            let count = self.counted;
            self.say(&format!(
                "Compilation of \"{name}\" failed: {count} error(s)"
            ))?;
        }
        Ok(())
    }

    /// What follows a `{`, with its `}`.
    fn body(&mut self, within: Within) -> Step<()> {
        let mode = self.mode(false);
        loop {
            match self.get()? {
                Tok::RightBrace => {
                    self.mode(mode);
                    return Ok(());
                }
                Tok::Eof => return self.say("End-of-file in function body"),
                _ => {
                    self.unget();
                    self.statement(within)?;
                }
            }
        }
    }

    // Declarations.

    fn declarations(&mut self, scope: Scope) -> Step<()> {
        loop {
            match self.get()? {
                Tok::Comma => {}
                Tok::NewLine | Tok::Semicolon | Tok::RightBrace | Tok::Eof => {
                    self.unget();
                    return Ok(());
                }
                Tok::Symbol(_) => {
                    self.unget();
                    self.simple_declaration(scope)?;
                }
                Tok::Key("mat") => self.matrix_declaration(scope)?,
                Tok::Key("obj") => {
                    self.object(scope)?;
                    self.pop();
                }
                _ => {
                    let text = "Bad syntax in declaration statement";
                    return self.error(Skip::ToSemicolon, text);
                }
            }
        }
    }

    fn simple_declaration(&mut self, scope: Scope) -> Step<()> {
        loop {
            match self.get()? {
                Tok::Symbol(_) => {
                    self.unget();
                    if self.variable(scope)? {
                        self.pop();
                    }
                }
                Tok::Comma => {}
                _ => {
                    self.unget();
                    return Ok(());
                }
            }
        }
    }

    /// One declared name, or several given the same value; true with a value.
    fn variable(&mut self, scope: Scope) -> Step<bool> {
        match self.get()? {
            Tok::Symbol(name) => {
                let given = self.variable(scope)?;
                self.define(&name, scope);
                if given {
                    self.refer(&name, Scope::Use, false)?;
                    self.other();
                }
                Ok(given)
            }
            Tok::Assign => {
                self.assignment_op()?;
                Ok(true)
            }
            _ => {
                self.unget();
                Ok(false)
            }
        }
    }

    fn matrix_declaration(&mut self, scope: Scope) -> Step<()> {
        loop {
            match self.get()? {
                Tok::Symbol(_) => {
                    self.unget();
                    self.matrix(scope)?;
                    self.pop();
                }
                Tok::Comma => {}
                _ => {
                    self.unget();
                    return Ok(());
                }
            }
        }
    }

    fn matrix(&mut self, scope: Scope) -> Step<()> {
        match self.get()? {
            Tok::Symbol(name) => {
                if scope == Scope::Use {
                    self.unget();
                    self.name(false, Scope::Use, true)?;
                } else {
                    self.define(&name, scope);
                    self.refer(&name, Scope::Use, false)?;
                }
                while self.take(&Tok::Comma)? {}
                self.matrix(scope)?;
                self.other();
                return Ok(());
            }
            Tok::LeftParen => {
                if self.list()? & VALUE != 0 {
                    return self.error(Skip::ToSemicolon, "Lvalue expected");
                }
                if self.get()? != Tok::RightParen {
                    return self.error(Skip::ToSemicolon, "Missing right parenthesis");
                }
                self.matrix(scope)?;
                self.other();
                return Ok(());
            }
            Tok::LeftBracket => {}
            _ => {
                self.unget();
                return self.error(Skip::ToSemicolon, "Left-bracket expected");
            }
        }
        if self.take(&Tok::RightBracket)? {
            if self.take(&Tok::Assign)? {
                self.clear();
                self.initial()?;
                return Ok(());
            }
            if self.take(&Tok::LeftBracket)? {
                self.dimensions()?;
            }
            self.other();
            return Ok(());
        }
        self.dimensions()?;
        while self.take(&Tok::Assign)? {
            self.initial()?;
        }
        Ok(())
    }

    fn dimensions(&mut self) -> Step<()> {
        let mut count = 0;
        loop {
            if self.take(&Tok::RightBracket)? {
                self.other();
                if self.take(&Tok::LeftBracket)? {
                    self.dimensions()?;
                }
                self.other();
                return Ok(());
            }
            count += 1;
            if count > MAX_DIMENSIONS {
                let text = format!("Only {MAX_DIMENSIONS} dimensions allowed");
                return self.error(Skip::ToSemicolon, text);
            }
            self.assignment_op()?;
            let mut next = self.get()?;
            if next == Tok::Colon {
                self.assignment_op()?;
                next = self.get()?;
            }
            self.other();
            match next {
                Tok::RightBracket => self.unget(),
                Tok::Comma => {}
                _ => {
                    self.unget();
                    return self.error(Skip::ToSemicolon, "Illegal matrix definition");
                }
            }
        }
    }

    /// `{..}` after `=`.
    fn initial(&mut self) -> Step<()> {
        let mode = self.mode(false);
        if self.get()? != Tok::LeftBrace {
            let text = "Missing left brace for initialization list";
            self.error(Skip::ToSemicolon, text)?;
            self.mode(mode);
            return Ok(());
        }
        loop {
            match self.get()? {
                Tok::Comma | Tok::NewLine => continue,
                Tok::RightBrace => break,
                Tok::LeftBrace => {
                    self.unget();
                    self.other();
                    self.initial()?;
                }
                _ => {
                    self.unget();
                    self.assignment_op()?;
                }
            }
            self.other();
            match self.get()? {
                Tok::Comma | Tok::NewLine => {}
                Tok::RightBrace => break,
                _ => {
                    let text = "Missing right brace for initialization list";
                    self.error(Skip::ToSemicolon, text)?;
                    break;
                }
            }
        }
        self.mode(mode);
        Ok(())
    }

    fn object(&mut self, scope: Scope) -> Step<()> {
        let Tok::Symbol(name) = self.get()? else {
            return self.error(Skip::ToSemicolon, "Object type name missing");
        };
        if !self.take(&Tok::LeftBrace)? {
            return self.object_variables(&name, scope);
        }
        let mode = self.mode(false);
        let mut elements: Vec<String> = Vec::new();
        loop {
            match self.get()? {
                Tok::Symbol(element) => {
                    self.memory.number(&element);
                    if elements.contains(&element) {
                        let text = format!("Duplicate element name \"{element}\"");
                        self.error(Skip::ToSemicolon, text)?;
                        self.mode(mode);
                        return Ok(());
                    }
                    elements.push(element);
                    if self.take(&Tok::Comma)? {
                        continue;
                    }
                    if self.take(&Tok::RightBrace)? {
                        break;
                    }
                }
                Tok::RightBrace => break,
                _ => {}
            }
            self.error(Skip::ToSemicolon, "Bad object type definition")?;
            self.mode(mode);
            return Ok(());
        }
        self.mode(mode);
        match self.memory.objects.get(&name) {
            Some(known) if *known != elements => {
                return self.say(&format!("Object type \"{name}\" is already defined"));
            }
            Some(_) => {}
            None => {
                self.objects.push((name.clone(), elements.clone()));
                self.memory.objects.insert(name.clone(), elements);
            }
        }
        self.object_variables(&name, scope)
    }

    fn object_variables(&mut self, name: &str, scope: Scope) -> Step<()> {
        if !self.memory.objects.contains_key(name) {
            let text = format!("Object {name} has not been defined yet");
            return self.error(Skip::ToSemicolon, text);
        }
        loop {
            self.one_object(scope)?;
            if scope == Scope::Use || !self.take(&Tok::Comma)? {
                return Ok(());
            }
            self.pop();
        }
    }

    fn one_object(&mut self, scope: Scope) -> Step<()> {
        if let Tok::Symbol(name) = self.get()? {
            if scope == Scope::Use {
                self.unget();
                self.name(true, Scope::Use, true)?;
            } else {
                self.define(&name, scope);
                self.refer(&name, Scope::Use, false)?;
            }
            self.one_object(scope)?;
            self.other();
            return Ok(());
        }
        self.unget();
        self.other();
        while self.take(&Tok::Assign)? {
            self.initial()?;
        }
        Ok(())
    }

    // Statements.

    fn condition(&mut self) -> Step<()> {
        if self.get()? != Tok::LeftParen {
            let text = "Missing left parenthesis for condition";
            return self.error(Skip::ToSemicolon, text);
        }
        self.list()?;
        if self.get()? != Tok::RightParen {
            let text = "Missing right parenthesis for condition";
            return self.error(Skip::ToSemicolon, text);
        }
        Ok(())
    }

    fn jump(&mut self, word: &str, allowed: bool) -> Step<bool> {
        if !allowed {
            let text = format!("{word} not within FOR, WHILE, or DO");
            self.error(Skip::ToSemicolon, text)?;
        }
        self.other();
        Ok(allowed)
    }

    fn goto(&mut self) -> Step<bool> {
        let Tok::Symbol(name) = self.get()? else {
            self.error(Skip::ToSemicolon, "Missing label in goto")?;
            return Ok(false);
        };
        self.other();
        self.label(name, false)?;
        Ok(true)
    }

    fn statement(&mut self, within: Within) -> Step<()> {
        // `case` and `default` belong right in the braces of `switch`.
        let inner = Within {
            in_switch: false,
            ..within
        };
        let in_loop = Within {
            in_loop: true,
            can_break: true,
            in_switch: false,
        };
        match self.get()? {
            Tok::NewLine | Tok::Semicolon => return Ok(()),
            Tok::Key("global") => self.declarations(Scope::Global)?,
            Tok::Key("static") => {
                self.other();
                self.declarations(Scope::Static)?;
                self.clear();
            }
            Tok::Key("local") => self.declarations(Scope::Local)?,
            Tok::Key("undefine") => self.undefine()?,
            Tok::RightBrace => return self.say("Extraneous right brace"),
            Tok::Key("continue") => {
                if !self.jump("CONTINUE", within.in_loop)? {
                    return Ok(());
                }
            }
            Tok::Key("break") => {
                if !self.jump("BREAK", within.can_break)? {
                    return Ok(());
                }
            }
            Tok::Key("goto") => {
                if !self.goto()? {
                    return Ok(());
                }
            }
            Tok::Key("return") => match self.get()? {
                Tok::NewLine | Tok::Semicolon => {
                    self.other();
                    return Ok(());
                }
                _ => {
                    self.unget();
                    self.list()?;
                    self.other();
                }
            },
            Tok::LeftBrace => return self.body(within),
            Tok::Key("if") => return self.if_statement(inner),
            Tok::Key("for") => return self.for_statement(in_loop),
            Tok::Key("while") => {
                let mode = self.mode(false);
                self.clear();
                self.condition()?;
                self.mode(mode);
                self.other();
                if self.get()? != Tok::Semicolon {
                    self.unget();
                    self.statement(in_loop)?;
                    self.other();
                    self.clear();
                }
                return Ok(());
            }
            Tok::Key("do") => {
                let mode = self.mode(false);
                self.clear();
                self.statement(in_loop)?;
                if self.get()? != Tok::Key("while") {
                    self.mode(mode);
                    let text = "WHILE keyword expected for DO statement";
                    return self.error(Skip::ToSemicolon, text);
                }
                self.clear();
                self.condition()?;
                self.other();
                self.clear();
                self.mode(mode);
                return Ok(());
            }
            Tok::Key("switch") => {
                let mode = self.mode(false);
                self.condition()?;
                if self.get()? != Tok::LeftBrace {
                    self.mode(mode);
                    let text = "Missing left brace for switch statement";
                    return self.error(Skip::ToSemicolon, text);
                }
                self.unget();
                self.other();
                self.defaults.push(false);
                self.statement(Within {
                    can_break: true,
                    in_switch: true,
                    ..within
                })?;
                self.defaults.pop();
                self.other();
                self.clear();
                self.mode(mode);
                return Ok(());
            }
            Tok::Key("case") => {
                if !within.in_switch {
                    return self.error(Skip::ToSemicolon, "CASE not within SWITCH statement");
                }
                self.other();
                self.clear();
                self.list()?;
                if self.get()? != Tok::Colon {
                    let text = "Colon expected after CASE expression";
                    return self.error(Skip::ToSemicolon, text);
                }
                self.other();
                self.clear();
                return self.statement(within);
            }
            Tok::Key("default") => {
                if self.get()? != Tok::Colon {
                    let text = "Colon expected after DEFAULT keyword";
                    return self.error(Skip::ToSemicolon, text);
                }
                match self.defaults.last_mut().filter(|_| within.in_switch) {
                    None => {
                        let text = "DEFAULT not within SWITCH statement";
                        return self.error(Skip::ToSemicolon, text);
                    }
                    Some(true) => {
                        let text = "Multiple DEFAULT clauses in SWITCH";
                        return self.error(Skip::ToSemicolon, text);
                    }
                    Some(seen) => *seen = true,
                }
                self.clear();
                return self.statement(within);
            }
            Tok::Key("else") => {
                return self.error(Skip::ToSemicolon, "ELSE without preceding IF");
            }
            Tok::Key("show") => self.show()?,
            Tok::Key("print") => return self.print(),
            Tok::Key("quit" | "abort") => {
                if self.get()? != Tok::Str {
                    self.unget();
                }
                self.other();
            }
            Tok::Symbol(name) if self.peek() == Some(':') => {
                self.next();
                self.label(name, true)?;
                let ended = self.get()? == Tok::RightBrace;
                self.unget();
                return match ended {
                    true => Ok(()),
                    false => self.statement(inner),
                };
            }
            _ => {
                self.unget();
                self.list()?;
                if within.in_loop || within.can_break || self.in_function {
                    self.pop();
                } else {
                    self.other();
                }
            }
        }
        self.end_of_statement()
    }

    fn end_of_statement(&mut self) -> Step<()> {
        loop {
            match self.get()? {
                Tok::RightBrace | Tok::NewLine | Tok::Eof | Tok::Key("else") => {
                    self.unget();
                    return Ok(());
                }
                Tok::Semicolon => return Ok(()),
                Tok::Number(_) | Tok::Imaginary => {
                    self.add(Code::Constant);
                    self.say("Unexpected number")?;
                }
                _ => return self.say("Semicolon expected"),
            }
        }
    }

    fn if_statement(&mut self, within: Within) -> Step<()> {
        self.condition()?;
        let jumped = match self.get()? {
            Tok::Key("continue") => self.jump("CONTINUE", within.in_loop)?,
            Tok::Key("break") => self.jump("BREAK", within.can_break)?,
            Tok::Key("goto") => self.goto()?,
            _ => {
                self.other();
                self.unget();
                self.statement(within)?;
                if self.take(&Tok::Key("else"))? {
                    self.other();
                    self.clear();
                    self.statement(within)?;
                }
                self.clear();
                return Ok(());
            }
        };
        if !jumped {
            return Ok(());
        }
        self.take(&Tok::Semicolon)?;
        if self.take(&Tok::Key("else"))? {
            self.statement(within)?;
        }
        Ok(())
    }

    fn for_statement(&mut self, within: Within) -> Step<()> {
        let mode = self.mode(false);
        match self.get()? {
            Tok::LeftParen => {}
            // This port's own `for name = first, last` or `first to last`.
            Tok::Symbol(name) if self.own_loop()? => {
                self.mode(mode);
                self.bounds(&name)?;
                return self.statement(within);
            }
            _ => {
                self.mode(mode);
                return self.error(Skip::ToSemicolon, "Left parenthesis expected");
            }
        }
        for first in [true, false] {
            if self.take(&Tok::Semicolon)? {
                continue;
            }
            self.list()?;
            match first {
                true => self.pop(),
                false => self.other(),
            }
            if self.get()? != Tok::Semicolon {
                self.mode(mode);
                return self.error(Skip::ToSemicolon, "Missing semicolon");
            }
            self.clear();
        }
        if !self.take(&Tok::RightParen)? {
            self.clear();
            self.list()?;
            self.pop();
            if self.get()? != Tok::RightParen {
                self.mode(mode);
                return self.error(Skip::ToSemicolon, "Right parenthesis expected");
            }
        }
        self.clear();
        self.mode(mode);
        self.statement(within)?;
        self.other();
        self.clear();
        Ok(())
    }

    /// Whether the port's own `for name = first, last` begins here: some
    /// comma or `to` comes before the statement ends.
    fn own_loop(&mut self) -> Step<bool> {
        let start = (self.at, self.line, self.token.clone(), self.cut_off);
        let (told, errors) = (self.messages.len(), (self.errors, self.counted));
        let mut own = self.scan()? == Tok::Assign;
        let mut depth = 0;
        while own {
            match self.scan()? {
                Tok::LeftParen | Tok::LeftBracket => depth += 1,
                Tok::RightParen | Tok::RightBracket => depth -= 1,
                Tok::Comma if depth == 0 => break,
                Tok::Symbol(word) if depth == 0 && word == "to" => break,
                Tok::Semicolon | Tok::LeftBrace | Tok::RightBrace | Tok::Eof => own = false,
                _ => {}
            }
        }
        (self.at, self.line, self.token, self.cut_off) = start;
        self.messages.truncate(told);
        (self.errors, self.counted) = errors;
        Ok(own)
    }

    /// The bounds of the port's own `for`, which makes its variable.
    fn bounds(&mut self, name: &str) -> Step<()> {
        self.locals.insert(name.to_string());
        self.get()?;
        self.assignment()?;
        self.get()?;
        self.assignment()?;
        self.clear();
        Ok(())
    }

    fn print(&mut self) -> Step<()> {
        loop {
            match self.get()? {
                Tok::RightParen
                | Tok::RightBracket
                | Tok::RightBrace
                | Tok::NewLine
                | Tok::Key("else")
                | Tok::Eof => {
                    self.unget();
                    self.other();
                    return Ok(());
                }
                Tok::Semicolon => {
                    self.other();
                    return Ok(());
                }
                Tok::Comma | Tok::Colon | Tok::Str => self.other(),
                _ => {
                    self.unget();
                    self.assignment_op()?;
                    self.other();
                }
            }
        }
    }

    /// Whether a function is there that this command did not remove.
    fn is_defined(&self, name: &str) -> bool {
        let removed = |gone: &Option<String>| gone.as_deref().is_none_or(|gone| gone == name);
        (self.session.function)(name) && !self.undefined.iter().any(removed)
    }

    fn undefine(&mut self) -> Step<()> {
        loop {
            match self.get()? {
                Tok::Comma => {}
                Tok::Op("*") => self.undefined.push(None),
                Tok::Symbol(name) if arity(&name).is_some() => {
                    self.warn(format!("Cannot undefine builtin function \"{name}\""));
                }
                Tok::Symbol(name) if self.is_defined(&name) => {
                    self.undefined.push(Some(name));
                }
                Tok::Symbol(name) => {
                    let which = match self.memory.functions.contains(&name) {
                        true => "defined function",
                        false => "function named",
                    };
                    self.warn(format!("No {which} \"{name}\" to be undefined"));
                }
                Tok::Key("static") => {
                    let Tok::Symbol(name) = self.get()? else {
                        let text = "Non-identifier following \"undefine static\"";
                        return self.error(Skip::ToSemicolon, text);
                    };
                    if !self.in_function && self.known(&name) == Known::Static {
                        let beneath = match (self.session.global)(&name) {
                            true => Known::Global,
                            false => Known::Nothing,
                        };
                        self.declared.insert(name.clone(), beneath);
                        self.ended.push(name);
                    }
                }
                Tok::NewLine | Tok::Semicolon | Tok::Eof => {
                    self.unget();
                    return Ok(());
                }
                _ => return self.error(Skip::ToSemicolon, "Non-name arg for undefine"),
            }
        }
    }

    fn show(&mut self) -> Step<()> {
        let what = match self.get()? {
            Tok::Symbol(what) => what,
            Tok::Key("global" | "static") => return Ok(()),
            _ => {
                self.hint = true;
                self.unget();
                return Ok(());
            }
        };
        if what.starts_with("opco") {
            return match self.get()? {
                Tok::Symbol(_) => Ok(()),
                _ => {
                    self.unget();
                    let text = "Function name expected for show statement";
                    self.error(Skip::ToSemicolon, text)
                }
            };
        }
        if !crate::show::knows(&what) {
            self.warn("Unknown parameter for show statement");
        }
        Ok(())
    }

    // Expressions. Each tells what kind of value it is.

    fn list(&mut self) -> Step<u8> {
        let mut kind = self.assignment_op()?;
        while self.take(&Tok::Comma)? {
            self.pop();
            kind = self.assignment_op()?;
        }
        Ok(kind)
    }

    fn initials(&mut self) -> Step<()> {
        self.initial()?;
        while self.take(&Tok::Assign)? {
            self.initial()?;
        }
        Ok(())
    }

    fn assignment_op(&mut self) -> Step<u8> {
        let kind = self.assignment()?;
        if !self.take(&Tok::OpAssign)? {
            return Ok(kind);
        }
        if kind & VALUE != 0 {
            self.say("Illegal assignment")?;
            self.assignment_op()?;
            return Ok(VALUE | ASSIGNS);
        }
        loop {
            self.other();
            if self.get()? == Tok::LeftBrace {
                self.unget();
                self.initials()?;
            } else {
                self.unget();
                self.assignment()?;
            }
            self.other();
            if !self.take(&Tok::OpAssign)? {
                return Ok(ASSIGNS);
            }
        }
    }

    fn assignment(&mut self) -> Step<u8> {
        let next = self.get()?;
        self.unget();
        if matches!(
            next,
            Tok::Comma
                | Tok::Semicolon
                | Tok::NewLine
                | Tok::RightParen
                | Tok::RightBracket
                | Tok::RightBrace
                | Tok::Eof
        ) {
            self.add(Code::Undefined);
            return Ok(VALUE);
        }
        let mut kind = self.choice()?;
        match self.get()? {
            Tok::Number(_) | Tok::Imaginary => {
                self.add(Code::Constant);
                kind = VALUE;
                self.say("Missing operator")?;
                return Ok(kind);
            }
            Tok::Str
            | Tok::Symbol(_)
            | Tok::Old
            | Tok::LeftParen
            | Tok::PlusPlus
            | Tok::MinusMinus
            | Tok::Not => {
                self.say("Missing operator")?;
                return Ok(kind);
            }
            Tok::Assign => {}
            _ => {
                self.unget();
                return Ok(kind);
            }
        }
        if kind & VALUE != 0 {
            self.error(Skip::ToSemicolon, "Illegal assignment")?;
            self.assignment()?;
            return Ok(VALUE | ASSIGNS);
        }
        let braces = self.get()? == Tok::LeftBrace;
        self.unget();
        match braces {
            true => self.initials()?,
            false => {
                self.assignment()?;
                self.other();
            }
        }
        Ok(ASSIGNS)
    }

    fn choice(&mut self) -> Step<u8> {
        let kind = self.or_condition()?;
        if !self.take(&Tok::Question)? {
            return Ok(kind);
        }
        self.other();
        let kind = self.choice()?;
        if self.get()? != Tok::Colon {
            let text = "Missing colon for conditional expression";
            self.error(Skip::ToSemicolon, text)?;
            return Ok(VALUE);
        }
        self.other();
        self.clear();
        let kind = kind | self.choice()?;
        self.clear();
        Ok(kind)
    }

    fn or_condition(&mut self) -> Step<u8> {
        let mut kind = self.and_condition()?;
        while self.take(&Tok::Op("||"))? {
            self.other();
            kind |= self.and_condition()?;
            self.clear();
        }
        Ok(kind)
    }

    fn and_condition(&mut self) -> Step<u8> {
        let mut kind = self.relation()?;
        while self.take(&Tok::Op("&&"))? {
            self.other();
            kind |= self.relation()?;
            self.clear();
        }
        Ok(kind)
    }

    fn relation(&mut self) -> Step<u8> {
        let kind = self.sum()?;
        if !matches!(self.get()?, Tok::Op("==" | "!=" | "<" | ">" | "<=" | ">=")) {
            self.unget();
            return Ok(kind);
        }
        self.value();
        self.sum()?;
        self.other();
        Ok(VALUE)
    }

    fn sum(&mut self) -> Step<u8> {
        let mut kind = VALUE;
        match self.get()? {
            Tok::Op("+") => {
                self.product()?;
                self.other();
            }
            Tok::Op("-") => {
                self.product()?;
                self.negate();
            }
            _ => {
                self.unget();
                kind = self.product()?;
            }
        }
        loop {
            let Tok::Op(op @ ("+" | "-" | "#")) = self.get()? else {
                self.unget();
                return Ok(kind);
            };
            self.value();
            self.product()?;
            self.arithmetic(op);
            kind = VALUE;
        }
    }

    fn product(&mut self) -> Step<u8> {
        let mut kind = self.or_expression()?;
        loop {
            let Tok::Op(op @ ("*" | "/" | "%" | "//")) = self.get()? else {
                self.unget();
                return Ok(kind);
            };
            self.value();
            self.or_expression()?;
            self.arithmetic(op);
            kind = VALUE;
        }
    }

    fn or_expression(&mut self) -> Step<u8> {
        let mut kind = self.and_expression()?;
        while self.take(&Tok::Op("|"))? {
            self.value();
            self.and_expression()?;
            self.other();
            kind = VALUE;
        }
        Ok(kind)
    }

    fn and_expression(&mut self) -> Step<u8> {
        let mut kind = self.shift()?;
        while matches!(self.get()?, Tok::Op("&" | "~" | "\\")) {
            self.value();
            self.shift()?;
            self.other();
            kind = VALUE;
        }
        self.unget();
        Ok(kind)
    }

    fn shift(&mut self) -> Step<u8> {
        match self.get()? {
            Tok::Op("-") => {
                self.shift()?;
                self.negate();
                return Ok(VALUE);
            }
            Tok::Op("+" | "/" | "\\" | "~" | "#") | Tok::Not => {
                self.shift()?;
                self.other();
                return Ok(VALUE);
            }
            _ => self.unget(),
        }
        let kind = self.reference()?;
        let Tok::Op(op @ ("^" | "<<" | ">>")) = self.get()? else {
            self.unget();
            return Ok(kind);
        };
        self.value();
        self.shift()?;
        self.arithmetic(op);
        Ok(VALUE)
    }

    fn reference(&mut self) -> Step<u8> {
        match self.get()? {
            Tok::Op(op @ ("&&" | "&")) => {
                if op == "&&" {
                    self.say("&& used as prefix operator")?;
                }
                self.reference()?;
                self.other();
                Ok(VALUE)
            }
            Tok::Op("*" | "^") => {
                self.reference()?;
                self.other();
                Ok(0)
            }
            _ => {
                self.unget();
                self.stepped()
            }
        }
    }

    fn stepped(&mut self) -> Step<u8> {
        let mut kind = self.term()?;
        if matches!(self.get()?, Tok::PlusPlus | Tok::MinusMinus) {
            if kind & VALUE != 0 {
                self.say("Bad ++ usage")?;
            }
            while matches!(self.get()?, Tok::PlusPlus | Tok::MinusMinus) {}
            self.other();
            kind = VALUE | ASSIGNS;
        }
        if self.token == Tok::Not {
            self.other();
            self.get()?;
            kind = VALUE;
        }
        self.unget();
        Ok(kind)
    }

    fn term(&mut self) -> Step<u8> {
        let token = self.get()?;
        let mut kind = 0;
        match token {
            Tok::Number(n) => {
                self.add(Code::Number(n));
                kind = VALUE;
            }
            Tok::Imaginary | Tok::Str => {
                self.add(Code::Constant);
                kind = VALUE;
            }
            Tok::Old => self.other(),
            Tok::PlusPlus | Tok::MinusMinus => {
                if self.term()? & VALUE != 0 {
                    self.say(match token {
                        Tok::PlusPlus => "Bad ++ usage",
                        _ => "Bad -- usage",
                    })?;
                }
                self.other();
                kind = ASSIGNS;
            }
            Tok::LeftParen => {
                let mode = self.mode(false);
                kind = self.list()?;
                if self.get()? != Tok::RightParen {
                    self.error(Skip::ToSemicolon, "Missing right parenthesis")?;
                }
                self.mode(mode);
            }
            Tok::Key("mat") => {
                self.matrix(Scope::Use)?;
                kind = ASSIGNS;
            }
            Tok::Key("obj") => {
                self.object(Scope::Use)?;
                kind = ASSIGNS;
            }
            Tok::Symbol(_) => {
                self.unget();
                kind = self.name(true, Scope::Use, false)?;
            }
            Tok::Op("*" | "^") => {
                self.term()?;
                self.other();
            }
            Tok::Key(word @ ("global" | "local" | "static")) => {
                if matches!(self.get()?, Tok::Symbol(_)) {
                    self.unget();
                    let scope = match word {
                        "global" => Scope::Global,
                        "local" => Scope::Local,
                        _ => Scope::Static,
                    };
                    kind = self.name(true, scope, false)?;
                } else {
                    self.say(&format!("No identifier after {word} specifier"))?;
                }
            }
            Tok::LeftBracket => self.say("Left bracket with no preceding lvalue")?,
            Tok::Period => self.say("Period with no preceding lvalue")?,
            _ => {
                self.unget();
                self.error(Skip::ToComma, "Missing expression")?;
            }
        }
        if kind == 0 {
            self.selectors(false, true)?;
        }
        Ok(kind)
    }

    /// The `[..]` and `.name` after a value.
    fn selectors(&mut self, arrows: bool, indices: bool) -> Step<()> {
        loop {
            match self.get()? {
                Tok::LeftBracket if indices => self.indices()?,
                Tok::Period => self.element()?,
                Tok::Arrow if arrows => {
                    self.other();
                    self.element()?;
                }
                Tok::LeftParen => {
                    self.say("Function calls not allowed as expressions")?;
                    self.unget();
                    return Ok(());
                }
                _ => {
                    self.unget();
                    return Ok(());
                }
            }
        }
    }

    fn name(&mut self, indices: bool, scope: Scope, defines: bool) -> Step<u8> {
        let Some(name) = self.identifier()? else {
            return Ok(0);
        };
        if self.take(&Tok::LeftParen)? {
            let mode = self.mode(false);
            self.arguments(&name)?;
            self.mode(mode);
        } else {
            let assigned = self.get()? == Tok::Assign;
            self.unget();
            self.refer(&name, scope, defines || assigned)?;
        }
        self.selectors(true, indices)?;
        Ok(0)
    }

    fn arguments(&mut self, name: &str) -> Step<()> {
        let builtin = arity(name);
        if builtin.is_none() {
            self.memory.functions.insert(name.to_string());
        }
        let mut count = 0;
        if self.take(&Tok::RightParen)? {
            return self.called(name, count);
        }
        loop {
            count += 1;
            if self.take(&Tok::RightParen)? {
                return self.called(name, count);
            }
            if self.take(&Tok::Comma)? {
                self.other();
                continue;
            }
            self.take(&Tok::Backquote)?;
            self.assignment_op()?;
            self.other();
            match self.get()? {
                Tok::RightParen => return self.called(name, count),
                Tok::Comma => {}
                _ => {
                    let text = "Missing right parenthesis in function call";
                    return self.error(Skip::ToSemicolon, text);
                }
            }
        }
    }

    fn called(&mut self, name: &str, count: usize) -> Step<()> {
        if let Some((fewest, most)) = arity(name) {
            let few = count < fewest;
            if (few || count > most) && !(self.session.accepts)(name, count) {
                let which = if few { "few" } else { "many" };
                self.say(&format!(
                    "Too {which} arguments for builtin function \"{name}\""
                ))?;
            }
        }
        self.other();
        Ok(())
    }

    fn indices(&mut self) -> Step<()> {
        if self.take(&Tok::LeftBracket)? {
            self.assignment_op()?;
            self.other();
            if self.get()? != Tok::RightBracket || self.get()? != Tok::RightBracket {
                return self.say("Bad fast index usage");
            }
            return Ok(());
        }
        if self.take(&Tok::RightBracket)? {
            self.other();
            return Ok(());
        }
        loop {
            self.assignment_op()?;
            self.other();
            match self.get()? {
                Tok::RightBracket => return Ok(()),
                Tok::Comma => {}
                _ => {
                    self.unget();
                    return self.say("Missing right bracket in array reference");
                }
            }
        }
    }

    fn element(&mut self) -> Step<()> {
        let Some(name) = self.identifier()? else {
            return Ok(());
        };
        if !self.memory.elements.contains_key(&name) {
            return self.say(&format!("Element \"{name}\" is undefined"));
        }
        self.add(Code::Other);
        Ok(())
    }

    fn identifier(&mut self) -> Step<Option<String>> {
        match self.get()? {
            Tok::Symbol(name) => return Ok(Some(name)),
            Tok::Key(_) => self.say("Reserved keyword used as symbol name")?,
            _ => {
                self.unget();
                self.say("Symbol name expected")?;
            }
        }
        Ok(None)
    }
}

/// How many characters of `text` make a number, or `None` if what follows
/// them cannot. The empty text is one.
fn length(text: &[u8]) -> Option<usize> {
    let byte = |at: usize| text.get(at).copied().unwrap_or(0);
    let run = |mut at: usize, digit: fn(u8) -> bool| {
        while digit(byte(at)) {
            at += 1;
        }
        at
    };
    let decimal: fn(u8) -> bool = |c| c.is_ascii_digit();
    let mut at = match (byte(0), byte(1)) {
        (b'0', b'x' | b'X') => run(2, |c| c.is_ascii_hexdigit()),
        (b'0', b'b' | b'B') => run(2, |c| matches!(c, b'0' | b'1')),
        (b'0', b'0'..=b'9') => run(0, |c| matches!(c, b'0'..=b'7')),
        _ => {
            let mut at = run(0, decimal);
            if byte(at) == b'.' {
                at = run(at + 1, decimal);
            }
            if matches!(byte(at), b'e' | b'E') {
                at += 1;
                if matches!(byte(at), b'+' | b'-') {
                    at += 1;
                }
                if matches!(byte(at), b'+' | b'-') {
                    return None;
                }
                at = run(at, decimal);
            }
            at
        }
    };
    if matches!(byte(at), b'i' | b'I') {
        at += 1;
    }
    match byte(at) == b'.' || byte(at).is_ascii_alphanumeric() {
        true => None,
        false => Some(at),
    }
}
