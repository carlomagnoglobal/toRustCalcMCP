//! Every command and function with its usage and examples. `rhelp` shows them,
//! and `docs/functions`, `docs/commands` and `docs/man/rcalc.1` are made from
//! them.
//!
//! The examples are in `examples.txt`. `= name` begins a function, whose usage
//! is in `builtins::catalog()`, and `= name | usage | about` a command. `> `
//! begins a line of input and `|` a line of what it shows; `~ ` begins input
//! whose result varies. `tests/reference.rs` runs them all.

use std::sync::OnceLock;

use crate::help;

/// A command or a function.
pub struct Entry {
    pub name: String,
    pub command: bool,
    /// Each way to use it, and what that does.
    pub usages: Vec<(String, String)>,
    pub examples: Vec<Example>,
}

/// A line of input and what it shows.
pub struct Example {
    pub input: String,
    pub shown: String,
    /// The result is not always the same, so it is not told.
    pub varies: bool,
}

/// All of them, the commands first.
pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| parse(include_str!("examples.txt")))
}

/// Read the text of `examples.txt`.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("= ") {
            let mut parts = head.splitn(3, " | ");
            let name = parts.next().unwrap_or_default().to_string();
            let told = parts.next().zip(parts.next());
            let usages = match told {
                Some((usage, about)) => vec![(usage.to_string(), about.to_string())],
                None => crate::builtins::catalog()
                    .iter()
                    .filter(|(known, ..)| *known == name)
                    .map(|(_, usage, about)| (usage.to_string(), about.to_string()))
                    .collect(),
            };
            entries.push(Entry {
                name,
                command: told.is_some(),
                usages,
                examples: Vec::new(),
            });
            continue;
        }
        let Some(entry) = entries.last_mut() else {
            continue;
        };
        if let Some(shown) = line.strip_prefix('|') {
            if let Some(example) = entry.examples.last_mut() {
                example.shown.push_str(shown);
                example.shown.push('\n');
            }
        } else if let Some((mark, input)) = line.split_once(' ') {
            entry.examples.push(Example {
                input: input.to_string(),
                shown: String::new(),
                varies: mark == "~",
            });
        }
    }
    entries
}

/// The text of `examples.txt` again.
pub fn source(entries: &[Entry]) -> String {
    let mut text = String::new();
    for entry in entries {
        text.push_str(&format!("= {}", entry.name));
        if let (true, Some((usage, about))) = (entry.command, entry.usages.first()) {
            text.push_str(&format!(" | {usage} | {about}"));
        }
        text.push('\n');
        for example in &entry.examples {
            let mark = if example.varies { '~' } else { '>' };
            text.push_str(&format!("{mark} {}\n", example.input));
            for line in example.shown.lines() {
                text.push_str(&format!("|{line}\n"));
            }
        }
    }
    text
}

impl Entry {
    /// The usage in short.
    pub fn brief(&self) -> String {
        let usages = self.usages.iter();
        usages
            .map(|(usage, about)| format!("{usage}\n    {about}\n"))
            .collect()
    }

    /// The usage and the examples, as `rhelp` shows them.
    pub fn text(&self) -> String {
        format!("{}\n{}", self.brief(), self.session("  > ", "  "))
    }

    fn session(&self, prompt: &str, margin: &str) -> String {
        let mut text = String::new();
        for example in &self.examples {
            text.push_str(&format!("{prompt}{}\n", example.input));
            for line in example.shown.lines() {
                text.push_str(format!("{margin}{line}").trim_end());
                text.push('\n');
            }
            if example.varies && !self.command {
                text.push_str(&format!("{margin}(varies)\n"));
            }
        }
        text
    }

    /// The name of its page.
    pub fn file(&self) -> String {
        let name = match self.name.as_str() {
            "!" => "shell",
            "?" => "question-mark",
            name => name,
        };
        format!("{name}.md")
    }

    /// Its page in Markdown.
    pub fn page(&self) -> String {
        let mut text = format!("# {}\n", self.name);
        for (usage, about) in &self.usages {
            text.push_str(&format!(
                "\n```text\n{usage}\n```\n\n{}.\n",
                sentence(about)
            ));
        }
        text.push_str(&format!(
            "\n## Example\n\n```text\n{}```\n",
            self.session("> ", "")
        ));
        let same = crate::calc::help::topic(&self.name).is_ok();
        let calc = match same {
            true => format!("; `help {}` shows calc's own text", self.name),
            false => String::new(),
        };
        let quoted = match self.name.starts_with(|c: char| c.is_alphabetic()) {
            true => self.name.clone(),
            false => format!("\"{}\"", self.name),
        };
        text.push_str(&format!(
            "\n`rhelp {quoted}` shows this in `rcalc`{calc}.\n\n[All of them](README.md)\n"
        ));
        text
    }
}

/// With a capital, unless it begins with something like `e^x`.
fn sentence(about: &str) -> String {
    let word: &str = about.split(' ').next().unwrap_or_default();
    let mut letters = about.chars();
    match letters.next() {
        Some(first) if word.len() > 1 && word.chars().all(|c| c.is_ascii_lowercase()) => {
            first.to_uppercase().chain(letters).collect()
        }
        _ => about.to_string(),
    }
}

/// The page that lists the commands or the functions.
pub fn index(entries: &[Entry], commands: bool) -> String {
    let mut listed: Vec<&Entry> = entries.iter().filter(|e| e.command == commands).collect();
    if !commands {
        listed.sort_by(|a, b| a.name.cmp(&b.name));
    }
    let (title, other) = match commands {
        true => ("Commands", "[Functions](../functions/README.md)"),
        false => ("Functions", "[Commands](../commands/README.md)"),
    };
    let mut text = format!(
        "# {title}\n\n{} in all, each with an example. {other}.\n\n\
         Made by `tests/reference.rs`; do not edit.\n\n| Usage | What it does |\n|---|---|\n",
        listed.len()
    );
    let cell = |text: &str| text.replace('|', "\\|");
    for entry in listed {
        for (usage, about) in &entry.usages {
            let (usage, about) = (cell(usage), cell(about));
            text.push_str(&format!("| [`{usage}`]({}) | {about} |\n", entry.file()));
        }
    }
    text
}

/// The manual page `rcalc(1)`.
pub fn man(entries: &[Entry]) -> String {
    let mut text = format!(
        ".\\\" Made by tests/reference.rs; do not edit.\n\
         .TH RCALC 1 \"\" \"toRustCalcMCP {}\" \"User Commands\"\n\
         .SH NAME\nrcalc \\- arbitrary\\-precision calculator, a Rust port of calc\n\
         .SH SYNOPSIS\n.B rcalc\n[options] [\\-\\-] [commands ...]\n",
        env!("CARGO_PKG_VERSION")
    );
    let section = |name: &str, heading: &str| {
        let topic = help::topic(name).unwrap_or_default().trim_start();
        let body = topic.split_once('\n').map_or("", |(_, body)| body);
        let body: String = body.trim().lines().map(roff_line).collect();
        format!(".SH {heading}\n.nf\n{body}.fi\n")
    };
    text.push_str(&section("intro", "DESCRIPTION"));
    text.push_str(&section("usage", "OPTIONS"));
    for commands in [true, false] {
        let heading = if commands { "COMMANDS" } else { "FUNCTIONS" };
        text.push_str(&format!(".SH {heading}\n"));
        let mut listed: Vec<&Entry> = entries.iter().filter(|e| e.command == commands).collect();
        if !commands {
            listed.sort_by(|a, b| a.name.cmp(&b.name));
        }
        for entry in listed {
            for (usage, about) in &entry.usages {
                let (usage, about) = (roff_line(usage), roff_line(about));
                text.push_str(&format!(".TP\n.B {usage}{about}"));
            }
            let session: String = entry.session("> ", "").lines().map(roff_line).collect();
            text.push_str(&format!(".RS\n.PP\n.nf\n{session}.fi\n.RE\n"));
        }
    }
    let told = [
        "intro",
        "usage",
        "command",
        "builtin",
        "environment",
        "credit",
    ];
    for name in help::TOPICS.iter().filter(|name| !told.contains(name)) {
        let topic = help::topic(name).unwrap_or_default().trim_start();
        text.push_str(&section(name, topic.lines().next().unwrap_or_default()));
    }
    text.push_str(&section("environment", "ENVIRONMENT"));
    text.push_str(&section("credit", "AUTHORS"));
    text.push_str(
        ".SH SEE ALSO\n.BR calc (1),\n.BR bc (1),\n.BR dc (1)\n.PP\n\
         https://github.com/carlomagnoglobal/toRustCalcMCP\n",
    );
    text
}

/// A line of text for `roff`, to be shown as it is.
fn roff_line(line: &str) -> String {
    let line = line.trim_end().replace('\\', "\\e").replace('-', "\\-");
    let guard = if line.starts_with(['.', '\'']) {
        "\\&"
    } else {
        ""
    };
    format!("{guard}{line}\n")
}
