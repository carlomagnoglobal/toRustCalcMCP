//! What a session on the command line reads: the commands it runs, checked as
//! calc checks them, and standard input, which commands and functions share.

use std::io::{BufRead, IsTerminal, Seek};

use crate::builtins;
use crate::calc::syntax::{self, Known};
use crate::eval::{Halt, Interp};
use crate::number::Num;
use crate::parser::StaticNames;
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
            if let Some(topics) = crate::help::asked(&text) {
                self.help(&topics);
                continue;
            }
            let result = crate::parser::parse_within(&text, names)
                // A command is one line, even if it goes on after a `return`.
                .and_then(|lines| self.run_file_lines(&[lines.concat()]));
            match result {
                Err(e) if self.halted.is_none() && self.goes_on() => eprintln!("{e}\n"),
                other => other?,
            }
        }
    }

    /// Show calc's help on each topic, through `$PAGER` on a terminal.
    pub(crate) fn help(&mut self, topics: &[String]) {
        for topic in topics {
            match crate::help::find(topic) {
                Ok(text) => self.show_help(&text),
                Err(e) => eprintln!("{e}"),
            }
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
