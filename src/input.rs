//! What a session on the command line reads: the commands it runs, checked as
//! calc checks them, and standard input, which commands and functions share.

use std::io::{BufRead, IsTerminal, Seek};

use crate::builtins;
use crate::calc::syntax::{self, Known};
use crate::eval::{Halt, Interp};
use crate::number::Num;
use crate::parser::{Expr, StaticNames};
use crate::value::Value;

/// Text that is being run, command by command.
#[derive(Default)]
pub struct Source {
    pub text: String,
    /// Where the next command begins, and on which line.
    at: usize,
    line: usize,
    /// The file it comes from, as errors name it.
    name: Option<String>,
    /// Whether more may follow what is there.
    open: bool,
}

impl Source {
    /// Text that is all there.
    pub fn whole(text: String, name: Option<String>) -> Self {
        Source {
            text,
            line: 1,
            name,
            ..Source::default()
        }
    }

    /// Input that comes line by line.
    pub fn lines() -> Self {
        Source {
            line: 1,
            open: true,
            ..Source::default()
        }
    }

    /// Add a line, or with `None` say that there are no more.
    pub fn add(&mut self, line: Option<&str>) {
        self.text.drain(..self.at);
        self.at = 0;
        match line {
            Some(line) => self.text.push_str(line),
            None => self.open = false,
        }
    }

    /// The next line, for a function that reads what is being run.
    fn take_line(&mut self) -> Option<String> {
        let rest = &self.text[self.at..];
        let line = rest.split_inclusive('\n').next()?.to_string();
        self.at += line.len();
        self.line += usize::from(line.ends_with('\n'));
        Some(line.trim_end_matches('\n').to_string())
    }
}

/// A file or topic as a command names it.
struct FileName {
    name: String,
    /// In quotes a `$` does not stand for a variable's value.
    quoted: bool,
    /// Where it ends in the command.
    end: usize,
}

/// The command and the names after it, if `text` is a command that takes them.
/// `variable` tells whether there is one called `rhelp`.
fn named(text: &str, variable: bool) -> Option<(&'static str, Vec<FileName>)> {
    let begun = text.trim_start_matches(|c: char| c.is_whitespace() || c == ';');
    let size = begun
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(begun.len());
    let (word, rest) = begun.split_at(size);
    let word = match word {
        "help" | "man" => "help",
        "rhelp" if crate::help::asks_own(rest, variable) => "rhelp",
        "read" => "read",
        "write" => "write",
        "cd" => "cd",
        _ => return None,
    };
    let mut rest = rest.trim_start_matches([' ', '\t']);
    // In this port the others are also names for variables.
    let names_file = |c: char| c.is_alphanumeric() || "_\"'-/.$~".contains(c);
    if !word.ends_with("help") && !rest.starts_with(names_file) {
        return None;
    }
    let mut files: Vec<FileName> = Vec::new();
    while !rest.is_empty() && !rest.starts_with(['\n', ';']) {
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
        let (name, after) = match quote {
            Some(quote) => {
                let inner = &rest[1..];
                inner.split_once(quote).unwrap_or((inner, ""))
            }
            None => {
                let ends = |c: char| c.is_whitespace() || c == ';';
                rest.split_at(rest.find(ends).unwrap_or(rest.len()))
            }
        };
        let end = text.len() - after.len();
        match files.last_mut() {
            // As everywhere, strings side by side are one.
            Some(last) if last.quoted && quote.is_some() => {
                last.name.push_str(name);
                last.end = end;
            }
            _ => files.push(FileName {
                name: name.to_string(),
                quoted: quote.is_some(),
                end,
            }),
        }
        rest = after.trim_start_matches([' ', '\t']);
    }
    if files.is_empty() {
        files.push(FileName {
            name: if word == "help" { "help" } else { "" }.to_string(),
            quoted: true,
            end: text.len(),
        });
    }
    Some((word, files))
}

/// Whether reading ends at an octet.
pub enum Octet {
    /// No, go on.
    More,
    /// It is the last one.
    Last,
    /// It is left for the next reader.
    Before,
}

impl Interp {
    /// Whether an error leaves the rest of the input to be run.
    pub(crate) fn goes_on(&self) -> bool {
        self.stop_on_error < 0 || (self.stop_on_error == 0 && self.keep_going)
    }

    /// Run the commands of `source`. True if the last one is not complete and
    /// more may follow.
    pub fn run_source(&mut self, source: Source) -> (Source, Result<bool, String>) {
        self.halted = None;
        let mut names = std::mem::take(&mut self.static_names);
        self.sources.push(source);
        let result = self.run_commands(&mut names);
        self.static_names = names;
        (self.sources.pop().unwrap_or_default(), result)
    }

    /// Run a whole file, whose `static` names are its own.
    pub(crate) fn run_named(&mut self, text: String, name: String) -> Result<(), String> {
        self.sources.push(Source::whole(text, Some(name)));
        let result = self.run_commands(&mut StaticNames::default());
        self.sources.pop();
        result.map(|_| ())
    }

    fn run_commands(&mut self, names: &mut StaticNames) -> Result<bool, String> {
        loop {
            let Some(mut source) = self.sources.last_mut().map(std::mem::take) else {
                return Ok(false);
            };
            let checked = self.check(&source, names, false);
            let start = source.at;
            let incomplete = checked
                .as_ref()
                .is_some_and(|command| command.cut_off && source.open);
            if let (Some(command), false) = (&checked, incomplete) {
                (source.at, source.line) = (command.end, command.line);
            }
            let mut text = source.text[start..source.at].to_string();
            if let Some(quote) = checked.as_ref().and_then(|command| command.quote) {
                let end = text.trim_end_matches('\n').len();
                text.insert(end, quote);
            }
            if let Some(slot) = self.sources.last_mut() {
                *slot = source;
            }
            let Some(command) = checked else {
                return Ok(false);
            };
            if incomplete {
                return Ok(true);
            }
            self.report(&command);
            if command.errors > 0 {
                self.declare_failed(command, names);
                if self.goes_on() {
                    continue;
                }
                self.halted = Some(Halt::Reported);
                return Err("the input is not correct".to_string());
            }
            let result = match named(&text, self.global_vars.contains_key(&names.name("rhelp"))) {
                Some((word, files)) => self.on_files(word, &files, names).map_err(|(e, end)| {
                    // As in calc, what follows the variable is run next.
                    if let Some(source) = self.sources.last_mut() {
                        source.at = start + end;
                    }
                    e
                }),
                None => crate::parser::parse_within(&text, names)
                    // A command is one line, even if it goes on after a `return`.
                    .and_then(|lines| self.run_file_lines(&[lines.concat()])),
            };
            match result {
                Err(e) if self.halted.is_none() && self.goes_on() => eprintln!("{e}\n"),
                other => other?,
            }
        }
    }

    /// Show calc's help on each topic, through `$PAGER` on a terminal.
    /// Run `help`, `rhelp`, `read`, `write` or `cd`. An error that ends the command tells
    /// where in it.
    fn on_files(
        &mut self,
        word: &str,
        files: &[FileName],
        names: &StaticNames,
    ) -> Result<(), (String, usize)> {
        let mut once = false;
        for file in files {
            let variable = file.name.strip_prefix('$');
            let name = match variable.filter(|_| !file.quoted && word != "cd") {
                Some(variable) => self.file_in(variable, names).map_err(|e| (e, file.end))?,
                None => file.name.clone(),
            };
            let run = match word {
                "help" if name.is_empty() => continue,
                "help" | "rhelp" => {
                    let text = match word {
                        "help" => crate::help::find(&name),
                        _ => crate::help::own(&name),
                    };
                    match text {
                        Ok(text) => self.show_help(&text),
                        Err(e) => eprintln!("{e}"),
                    }
                    continue;
                }
                "read" if name == "-once" && !once => {
                    once = true;
                    continue;
                }
                "read" => Expr::Read(Box::new(Expr::Str(name)), std::mem::take(&mut once)),
                "write" => Expr::WriteGlobals(name),
                _ => Expr::ChangeDir(Some(name)),
            };
            let wrote = match &run {
                Expr::WriteGlobals(name) => Some(format!("Error writing \"{name}\"\n")),
                _ => None,
            };
            let done = self.run_file_lines(&[vec![run]]);
            match done.map_err(|e| wrote.unwrap_or(e)) {
                // The other files are read all the same.
                Err(e) if word == "read" && self.halted.is_none() && self.goes_on() => {
                    eprintln!("{e}\n");
                }
                Err(e) => return Err((e, file.end)),
                Ok(()) => {}
            }
        }
        Ok(())
    }

    /// The answer to `src`, if it is nothing but a `help` or `rhelp` command.
    pub(crate) fn help_asked(&self, src: &str) -> Option<Result<String, String>> {
        let src = src.trim();
        let variable = |name: &str| self.global_vars.contains_key(name);
        if src.contains(['\n', ';']) {
            return None;
        }
        let (word, topics) = named(src, variable("rhelp"))?;
        // Here `help` may be a variable, unlike on the command line.
        let rest = src.trim_start_matches(char::is_alphabetic).trim_start();
        let assigns = rest.starts_with('=') && rest.len() > 1;
        if !word.ends_with("help") || variable("help") || assigns {
            return None;
        }
        let names = &self.static_names;
        let texts = topics.iter().map(|topic| {
            let name = match topic.name.strip_prefix('$').filter(|_| !topic.quoted) {
                Some(variable) => self.file_in(variable, names)?,
                None => topic.name.clone(),
            };
            match word {
                "help" => crate::help::find(&name),
                _ => crate::help::own(&name),
            }
        });
        Some(texts.collect::<Result<Vec<_>, _>>().map(|t| t.concat()))
    }

    /// The name in a variable, for `$variable` in the place of a file's name.
    fn file_in(&self, variable: &str, names: &StaticNames) -> Result<String, String> {
        match self.global_vars.get(&names.name(variable)) {
            Some(Value::Str(name)) => Ok(name.to_string()),
            Some(_) => Err("a filename variable must be a string".to_string()),
            None => Err("no such global variable".to_string()),
        }
    }

    pub(crate) fn show_help(&mut self, text: &str) {
        match self.console && std::io::stdout().is_terminal() {
            true => crate::help::page(text),
            false => self.emit(text),
        }
    }

    /// Check a string for `eval` and say what is wrong with it. True if it can
    /// be run.
    pub(crate) fn check_text(&mut self, text: &str) -> bool {
        let source = Source::whole(text.to_string(), None);
        let names = self.static_names.clone();
        let checked = self.check(&source, &names, true);
        checked.is_none_or(|command| {
            self.report(&command);
            if command.errors == 0 {
                return true;
            }
            self.declare_failed(command, &mut StaticNames::default());
            false
        })
    }

    fn check(
        &mut self,
        source: &Source,
        names: &StaticNames,
        nested: bool,
    ) -> Option<syntax::Command> {
        let mut memory = std::mem::take(&mut self.compiled);
        let setting = |name| builtins::config_number(self, name);
        let session = syntax::Session {
            variable: &|name| match (names.hides(name), self.global_vars.contains_key(name)) {
                (true, _) => Known::Static,
                (false, true) => Known::Global,
                (false, false) => Known::Nothing,
            },
            global: &|name| self.global_vars.contains_key(name),
            function: &|name| self.function(name).is_some(),
            accepts: &builtins::accepts,
            redeclared: setting("redecl_warn") != 0,
            duplicated: setting("dupvar_warn") != 0,
            // In a string for `eval`, every error is told.
            goes_on: nested || self.goes_on(),
            most_errors: usize::try_from(setting("maxscan")).unwrap_or(0),
            nested,
        };
        let command = syntax::command(
            &source.text,
            source.at,
            source.line,
            source.name.as_deref(),
            &session,
            &mut memory,
        );
        self.compiled = memory;
        command
    }

    /// Show errors and warnings, and make the variables that are new.
    fn report(&mut self, command: &syntax::Command) {
        for (warning, text) in &command.messages {
            match warning {
                true => eprintln!("{}", crate::octets::display(text)),
                // As in calc, a blank line follows an error.
                false => eprintln!("{}\n", crate::octets::display(text)),
            }
        }
        // A line without errors shows it when it runs.
        if command.hint && command.errors > 0 {
            self.emit(crate::show::HINT);
        }
        for gone in &command.undefined {
            match gone {
                Some(name) => {
                    self.undefine_functions(std::slice::from_ref(name));
                    self.announce(&format!("{name}() undefined"));
                }
                None => self.undefine_functions(&[]),
            }
        }
        for name in &command.new {
            self.global_vars
                .entry(name.clone())
                .or_insert_with(|| Value::Number(Num::from_integer(0.into())));
        }
    }

    /// An error in the file that is being run, with its name and line.
    pub(crate) fn placed(&self, text: &str) -> String {
        match self.sources.last() {
            Some(Source {
                name: Some(name),
                line,
                ..
            }) => format!("\"{name}\", line {line}: {text}"),
            _ => text.to_string(),
        }
    }

    /// The next line of what is being run, as calc's `scan` reads it.
    pub(crate) fn next_line(&mut self, name: &str) -> Result<Option<String>, String> {
        if let Some(line) = self.sources.last_mut().and_then(Source::take_line) {
            return Ok(Some(line));
        }
        match self.sources.last() {
            Some(source) if !source.open => Ok(None),
            _ => self.read_terminal(name, ""),
        }
    }

    /// Read another line of standard input into `typed`; false at its end.
    fn type_line(&mut self) -> std::io::Result<bool> {
        // Not held between lines, so that programs run here can read on.
        let read = std::io::stdin().lock().read_until(b'\n', &mut self.typed)?;
        Ok(read > 0)
    }

    /// The next line of standard input with its newline; `None` at the end.
    pub fn input_line(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        if !self.typed.contains(&b'\n') {
            self.type_line()?;
        }
        let ends = self.typed.iter().position(|c| *c == b'\n');
        let line: Vec<u8> = self
            .typed
            .drain(..ends.map_or(self.typed.len(), |at| at + 1))
            .collect();
        Ok((!line.is_empty()).then_some(line))
    }

    /// Read standard input as far as `each` says; empty at the end of it.
    pub(crate) fn take_typed(
        &mut self,
        name: &str,
        mut each: impl FnMut(u8) -> Octet,
    ) -> Result<Vec<u8>, String> {
        if !self.console {
            return Err(format!("{name}: this session has no terminal to read from"));
        }
        let mut at = 0;
        loop {
            while let Some(octet) = self.typed.get(at) {
                match each(*octet) {
                    Octet::More => at += 1,
                    Octet::Last => return Ok(self.typed.drain(..=at).collect()),
                    Octet::Before => return Ok(self.typed.drain(..at).collect()),
                }
            }
            if !self.type_line().map_err(|e| format!("{name}: {e}"))? {
                return Ok(std::mem::take(&mut self.typed));
            }
        }
    }

    /// Scan standard input, which goes on being read while `scan` wants more.
    /// `scan` gives its result, how far it came, and whether it is content.
    pub(crate) fn scan_typed<T>(
        &mut self,
        name: &str,
        mut scan: impl FnMut(&[u8]) -> (T, usize, bool),
    ) -> Result<Option<T>, String> {
        if !self.console {
            return Err(format!("{name}: this session has no terminal to read from"));
        }
        if self.typed.is_empty() && !self.type_line().map_err(|e| format!("{name}: {e}"))? {
            return Ok(None);
        }
        loop {
            let (result, reached, content) = scan(&self.typed);
            let done = content || reached < self.typed.len();
            if done || !self.type_line().map_err(|e| format!("{name}: {e}"))? {
                self.typed.drain(..reached.min(self.typed.len()));
                return Ok(Some(result));
            }
        }
    }

    /// Where one of the three standard streams is, if it has a position.
    pub(crate) fn stream_position(&self, fd: i64) -> Option<u64> {
        let mut stream = standard_stream(fd)?;
        let at = stream.stream_position().ok()?;
        let ahead = match fd {
            // What was read but not used yet does not count.
            0 => self.typed.len() + std::io::stdin().lock().fill_buf().map_or(0, <[u8]>::len),
            _ => 0,
        };
        // Reading ahead may have moved it.
        let at = stream.stream_position().unwrap_or(at);
        Some(at.saturating_sub(ahead as u64))
    }
}

/// A standard stream as a file, which shares its position.
#[cfg(unix)]
fn standard_stream(fd: i64) -> Option<std::fs::File> {
    use std::io::Write;
    use std::os::fd::AsFd;
    let copy = match fd {
        0 => std::io::stdin().as_fd().try_clone_to_owned(),
        1 => {
            let _ = std::io::stdout().flush();
            std::io::stdout().as_fd().try_clone_to_owned()
        }
        2 => std::io::stderr().as_fd().try_clone_to_owned(),
        _ => return None,
    };
    copy.ok().map(std::fs::File::from)
}

#[cfg(not(unix))]
fn standard_stream(_fd: i64) -> Option<std::fs::File> {
    None
}
