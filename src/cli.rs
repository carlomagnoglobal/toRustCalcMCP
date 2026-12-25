//! The command line: calc's options, startup files, commands, piped input and
//! the interactive session.

use crate::config::Mode;
use crate::eval::{Halt, Interp, Permissions};
use rustyline::DefaultEditor;
use std::io::{self, IsTerminal};

/// The startup files read when `CALCRC` does not name others.
const DEFAULT_CALCRC: &str = "~/.calcrc:./.calcinit";

#[derive(Default)]
pub struct CliConfig {
    /// `-p`: read commands from standard input, without a prompt.
    pub pipe: bool,
    /// `-q`: skip the startup files.
    pub no_startup: bool,
    /// `-c`: go on after an error.
    pub keep_going: bool,
    /// `-i`: turn to standard input once the commands are done.
    pub interactive: bool,
    /// `-e`: take no notice of the environment.
    pub no_environment: bool,
    /// `-C`: allow `custom()`.
    pub custom: bool,
    /// `-O`: start with calc's old settings.
    pub old_settings: bool,
    /// `-d`: no messages about resource files and libraries.
    pub no_messages: bool,
    /// `-D`: the `calc`, `resource` and `user` debug levels.
    pub debug: Vec<Option<i64>>,
    /// `-m` with a word, the port's own: how numbers are shown.
    pub mode: Option<Mode>,
    /// `-m` with a digit.
    pub permissions: Option<Permissions>,
    /// `-f`: the file to run, and whether only if not read before.
    pub file: Option<(String, bool)>,
    /// `-s`: the arguments are for the file, not commands.
    pub script: bool,
}

/// Read the options, which end at the first other argument. The rest are
/// commands or, with `-s`, what the script finds in `argv()`.
pub fn parse_args(args: &[String]) -> Result<(CliConfig, Vec<String>), String> {
    let mut cfg = CliConfig::default();
    let mut at = 0;
    while let Some(arg) = args.get(at) {
        let Some(letters) = arg.strip_prefix('-') else {
            break;
        };
        // An expression can begin with a sign.
        let expression = letters.starts_with(|c: char| c.is_ascii_digit() || "(.".contains(c));
        if letters.is_empty() || expression {
            break;
        }
        at += 1;
        match letters {
            "-" => break,
            "-help" => {
                print_help();
                std::process::exit(0);
            }
            "-version" => {
                print_version();
                std::process::exit(0);
            }
            _ => {}
        }
        let mut rest = letters;
        while let Some(letter) = rest.chars().next() {
            rest = &rest[letter.len_utf8()..];
            match letter {
                'c' => cfg.keep_going = true,
                'C' => cfg.custom = true,
                'd' => cfg.no_messages = true,
                'e' => cfg.no_environment = true,
                'i' => cfg.interactive = true,
                'O' => cfg.old_settings = true,
                'p' => cfg.pipe = true,
                'q' => cfg.no_startup = true,
                's' => cfg.script = true,
                // Output is never held back, and `-n` means nothing any more.
                'n' | 'u' => {}
                'h' => {
                    print_help();
                    std::process::exit(0);
                }
                'v' => {
                    print_version();
                    std::process::exit(0);
                }
                'm' | 'D' | 'f' => {
                    let mut value = std::mem::take(&mut rest).to_string();
                    if value.is_empty() {
                        let next = args.get(at).ok_or(format!("-{letter} needs an argument"))?;
                        value.clone_from(next);
                        at += 1;
                    }
                    match letter {
                        'm' => set_mode(&mut cfg, &value)?,
                        'D' => cfg.debug = debug_levels(&value)?,
                        _ => {
                            let once = value == "-once";
                            if once {
                                value = args.get(at).ok_or("-f -once needs a file")?.clone();
                                at += 1;
                            }
                            cfg.file = Some((value, once));
                        }
                    }
                }
                _ => return Err(format!("unknown option: -{letter}\n{USAGE}")),
            }
        }
        if cfg.file.is_some() {
            // As in calc, what follows the file is not read as options, but
            // for a script marked by `-s` first, which is common after it.
            if args.get(at).is_some_and(|a| a == "-s") {
                cfg.script = true;
            }
            break;
        }
    }
    Ok((cfg, args[at..].to_vec()))
}

fn set_mode(cfg: &mut CliConfig, value: &str) -> Result<(), String> {
    match value.parse::<u8>() {
        Ok(bits @ 0..=7) => {
            cfg.permissions = Some(Permissions {
                read: bits & 4 != 0,
                write: bits & 2 != 0,
                execute: bits & 1 != 0,
            });
        }
        _ => {
            let mode = Mode::parse(value);
            cfg.mode = Some(mode.ok_or("-m needs a digit from 0 to 7, or an output mode")?);
        }
    }
    Ok(())
}

/// `calc:resource:user`, each of which may be left out.
fn debug_levels(value: &str) -> Result<Vec<Option<i64>>, String> {
    let level = |part: &str| match part {
        "" => Ok(None),
        _ => part.parse().map(Some).map_err(|_| "-D needs integers"),
    };
    let levels: Result<Vec<_>, _> = value.split(':').map(level).collect();
    Ok(levels.map(|l| l.into_iter().take(3).collect())?)
}

const USAGE: &str =
    "usage: rcalc [-cCdehiOpqsuv] [-m mode] [-D levels] [-f file] [--] [commands ...]";

fn print_version() {
    println!("rcalc (toRustCalcMCP) {}", crate::RCALC_VERSION);
}

fn print_help() {
    println!("{USAGE}");
    println!("options:");
    println!("  -c          go on after an error");
    println!("  -C          allow custom()");
    println!("  -d          no messages about resource files and libraries");
    println!("  -D c:r:u    set the calc, resource and user debug levels");
    println!("  -e          ignore CALCRC, CALCPATH and other settings in the environment");
    println!("  -f file     run a file");
    println!("  -h          this help");
    println!("  -i          read standard input after the commands");
    println!("  -m 0..7     what is allowed: 4 reading, 2 writing, 1 running programs");
    println!("  -m MODE     show numbers as real, frac, int, hex, oct, bin, sci or eng");
    println!("  -O          start with calc's old settings");
    println!("  -p          read commands from standard input, without a prompt");
    println!("  -q          skip the startup files");
    println!("  -s          the arguments after the file are for its argv()");
    println!("  -u          accepted; output is never held back");
    println!("  -v          the version");
}

/// Whether the session goes on.
#[derive(PartialEq)]
enum Next {
    More,
    /// `quit` ended the input being read.
    EndInput,
    /// An error or `abort` ended the program, with this status.
    Exit(i32),
}

struct Session {
    it: Interp,
    keep_going: bool,
}

impl Session {
    /// Run some statements, reporting an error.
    fn run(&mut self, src: &str) -> Next {
        let result = self.it.eval_console(src);
        self.after(result)
    }

    fn after(&mut self, result: Result<(), String>) -> Next {
        let Err(message) = result else {
            return Next::More;
        };
        match self.it.halted.take() {
            Some(Halt::Line) => return Next::More,
            Some(Halt::Input) => return Next::EndInput,
            Some(Halt::Everything) => return Next::Exit(0),
            // As in calc, a blank line follows.
            None => eprintln!("{message}\n"),
        }
        match self.it.stop_on_error {
            0 if self.keep_going => Next::More,
            ..=-1 => Next::More,
            _ => Next::Exit(1),
        }
    }

    /// Run lines as they come, each once what it begins is complete.
    fn run_lines(&mut self, mut next: impl FnMut() -> io::Result<Option<String>>) -> Next {
        let mut pending = String::new();
        loop {
            let line = match next() {
                Ok(line) => line,
                Err(e) => {
                    eprintln!("error: {e}");
                    return Next::Exit(1);
                }
            };
            let ended = line.is_none();
            pending.push_str(&line.unwrap_or_default());
            if !ended && crate::lexer::unfinished(&pending) {
                continue;
            }
            let after = self.run(&std::mem::take(&mut pending));
            if ended || after != Next::More {
                return after;
            }
        }
    }

    fn run_input(&mut self) -> Next {
        self.run_lines(|| {
            // Not held between lines: `prompt()` reads the same input.
            let mut line = Vec::new();
            let read = io::BufRead::read_until(&mut io::stdin().lock(), b'\n', &mut line)?;
            Ok((read > 0).then(|| String::from_utf8_lossy(&line).into_owned()))
        })
    }

    fn run_file(&mut self, name: &str, once: bool) -> Next {
        let source = self
            .it
            .find_file(name)
            .ok_or(format!("read: cannot find {name}"))
            .and_then(|path| std::fs::read(path).map_err(|e| format!("{name}: {e}")));
        let source = match source {
            Ok(source) if self.it.allowed.read => String::from_utf8_lossy(&source).into_owned(),
            Ok(_) => return self.after(Err("read: not allowed by -m".to_string())),
            Err(e) => return self.after(Err(e)),
        };
        // Read line by line, a file runs up to what is wrong in it, and past
        // that if errors do not end the program.
        if !self.keep_going && crate::parser::parse(&source).is_ok() {
            let result = self.it.read_file(name, once);
            return self.after(result);
        }
        self.it.begin_file();
        let mut lines = source.split_inclusive('\n').map(String::from);
        let after = self.run_lines(|| Ok(lines.next()));
        self.it.end_file();
        match after {
            Next::EndInput => Next::More,
            other => other,
        }
    }

    fn run_startup_files(&mut self) -> Next {
        let files = std::env::var("CALCRC").unwrap_or_else(|_| DEFAULT_CALCRC.to_string());
        for name in files.split(':').filter(|name| !name.is_empty()) {
            let path = match (name.strip_prefix("~/"), dirs_home()) {
                (Some(rest), Some(home)) => format!("{home}/{rest}"),
                _ => name.to_string(),
            };
            if std::path::Path::new(&path).is_file() {
                if let after @ Next::Exit(_) = self.run_file(&path, false) {
                    return after;
                }
            }
        }
        Next::More
    }

    /// The commands given as arguments: one text, as in calc, or if that is
    /// not one, each argument by itself.
    fn run_commands(&mut self, commands: &[String]) -> Next {
        let whole = commands.join(" ");
        let parses = |text: &str| crate::parser::parse(text).is_ok();
        if parses(&whole) || !commands.iter().all(|c| parses(c)) {
            return self.run(&whole);
        }
        for command in commands {
            let after = self.run(command);
            if after != Next::More {
                return after;
            }
        }
        Next::More
    }
}

/// Run what the arguments ask for and give the exit status.
pub fn run(cfg: CliConfig, args: Vec<String>) -> Result<i32, String> {
    if cfg.no_environment {
        for name in [
            "CALCRC",
            "CALCPATH",
            "CALCHELP",
            "CALCPAGER",
            "CALCBINDINGS",
        ] {
            std::env::remove_var(name);
        }
    }
    let mut it = Interp::new();
    it.console = true;
    it.cfg.framed = true;
    // calc's own limit; elsewhere a session has none.
    it.error_max = 20;
    // Results are set off by a tab, except in a pipe.
    it.debug_levels
        .insert("tab".to_string(), i64::from(!cfg.pipe));
    it.allow_custom = cfg.custom;
    it.keep_going = cfg.keep_going;
    if cfg.old_settings {
        it.eval_str("config(\"all\", \"oldstd\");")?;
    }
    if let Some(mode) = cfg.mode {
        it.cfg.mode = mode;
    }
    it.allowed = cfg.permissions.unwrap_or(it.allowed);
    let names = ["calc_debug", "resource_debug", "user_debug"];
    for (name, level) in names.iter().zip(&cfg.debug) {
        if let Some(level) = level {
            it.debug_levels.insert(name.to_string(), *level);
            if *name == "resource_debug" {
                it.debug_levels.insert("lib_debug".to_string(), *level);
            }
        }
    }
    if cfg.no_messages {
        it.eval_str("config(\"tilde\", 0);")?;
        for name in ["resource_debug", "lib_debug"] {
            it.debug_levels.insert(name.to_string(), 0);
        }
    }
    let name = cfg.file.as_ref().map_or("rcalc", |(name, _)| name);
    it.argv_vec = std::iter::once(name.to_string())
        .chain(args.iter().cloned())
        .collect();
    let mut session = Session {
        it,
        keep_going: cfg.keep_going,
    };
    let commands: &[String] = if cfg.script { &[] } else { &args };

    if !cfg.no_startup {
        if let Next::Exit(status) = session.run_startup_files() {
            return Ok(status);
        }
    }
    let given = cfg.file.is_some() || !commands.is_empty();
    if let Some((name, once)) = &cfg.file {
        if let Next::Exit(status) = session.run_file(name, *once) {
            return Ok(status);
        }
    }
    if !commands.is_empty() {
        match session.run_commands(commands) {
            Next::More => {}
            Next::EndInput => return Ok(0),
            Next::Exit(status) => return Ok(status),
        }
    }
    if given && !cfg.interactive {
        return Ok(0);
    }
    if cfg.pipe || !io::stdin().is_terminal() {
        return Ok(match session.run_input() {
            Next::Exit(status) => status,
            _ => 0,
        });
    }
    repl(&mut session)
}

fn repl(session: &mut Session) -> Result<i32, String> {
    let mut rl = DefaultEditor::new().map_err(|e| format!("failed to create editor: {}", e))?;
    let history_file = dirs_home().map(|home| format!("{}/.rcalc_history", home));
    if let Some(ref hf) = history_file {
        let _ = rl.load_history(hf);
    }
    let mut pending = String::new();
    let mut status = 0;
    loop {
        let setting = |name: &str| session.it.config_strings.get(name).cloned();
        let prompt = match pending.is_empty() {
            true => setting("prompt").unwrap_or_else(|| "; ".to_string()),
            false => setting("more").unwrap_or_else(|| ";; ".to_string()),
        };
        let line = match rl.readline(&prompt) {
            Ok(line) => line,
            Err(rustyline::error::ReadlineError::Interrupted) if !pending.is_empty() => {
                pending.clear();
                continue;
            }
            Err(
                rustyline::error::ReadlineError::Interrupted | rustyline::error::ReadlineError::Eof,
            ) => break,
            Err(e) => return Err(format!("readline error: {}", e)),
        };
        if line.trim().is_empty() && pending.is_empty() {
            continue;
        }
        let _ = rl.add_history_entry(line.trim());
        if pending.is_empty() {
            let mut words = line.trim().splitn(2, char::is_whitespace);
            if matches!(words.next(), Some("help" | "man" | "?")) {
                print_function_help(words.next().map(str::trim));
                continue;
            }
        }
        // `!command` runs a command of the system.
        if let (true, Some(command)) = (pending.is_empty(), line.trim_start().strip_prefix('!')) {
            let command = match command.trim() {
                "" => std::env::var("SHELL").unwrap_or_else(|_| "sh".to_string()),
                command => command.to_string(),
            };
            match session.it.allowed.execute {
                true => drop(crate::number::system(&command).map_err(|e| eprintln!("{e}"))),
                false => eprintln!("error: commands are not allowed by -m"),
            }
            continue;
        }
        pending.push_str(&line);
        pending.push('\n');
        if crate::lexer::unfinished(&pending) {
            continue;
        }
        match session.run(&std::mem::take(&mut pending)) {
            Next::EndInput => break,
            // Only `stoponerror` and `abort` end a session on a terminal.
            Next::Exit(1) if session.it.stop_on_error <= 0 => {}
            Next::Exit(code) => {
                status = code;
                break;
            }
            Next::More => {}
        }
    }
    if let Some(hf) = history_file {
        let _ = rl.save_history(&hf);
    }
    Ok(status)
}

fn dirs_home() -> Option<String> {
    if let Ok(home) = std::env::var("HOME") {
        return Some(home);
    }
    #[cfg(windows)]
    if let Ok(home) = std::env::var("USERPROFILE") {
        return Some(home);
    }
    None
}

fn print_function_help(filter: Option<&str>) {
    // No argument: show topic list and full catalog
    let Some(f) = filter else {
        println!("\nHelp topics: {}", crate::help::TOPICS.join("  "));
        println!("\nUsage:");
        println!("  help <topic>  — show topic documentation (e.g. help intro)");
        println!("  help <name>   — search functions by name (e.g. help sin)");
        println!(
            "\nAvailable functions ({} total):\n",
            crate::builtins::catalog().len()
        );
        println!("{:<20} {:<40} Description", "Function", "Signature");
        println!("{}", "─".repeat(100));
        for (name, sig, desc) in crate::builtins::catalog() {
            println!("{:<20} {:<40} {}", name, sig, desc);
        }
        println!();
        return;
    };

    // Check if it's a known topic first
    if let Some(text) = crate::help::topic(f) {
        println!("{}", text);
        return;
    }

    // Not a topic, search functions
    let filter_lower = f.to_ascii_lowercase();
    let mut matches = Vec::new();
    for (name, sig, desc) in crate::builtins::catalog() {
        if name.contains(filter_lower.as_str())
            || sig.contains(filter_lower.as_str())
            || desc.to_ascii_lowercase().contains(filter_lower.as_str())
        {
            matches.push((name, sig, desc));
        }
    }

    if matches.is_empty() {
        println!("\n❌ No topic or functions found matching '{}'", f);
        println!("\n💡 Try one of these topics:");
        println!("  help intro    — introduction and basic usage");
        println!("  help usage    — command-line options");
        println!("  help builtin  — about builtin functions");
        println!("  help define   — user-defined functions");
        println!("  help operator — operator table");
        println!("  help list     — list operations");
        println!("  help string   — string operations");
        println!("\nOr search functions: help sin, help list, help string, etc.\n");
        return;
    }

    let title = format!("📚 Functions matching '{}' ({} found)", f, matches.len());
    println!("\n{}\n", title);
    println!("{:<20} {:<40} Description", "Function", "Signature");
    println!("{}", "─".repeat(100));

    for (name, sig, desc) in &matches {
        println!("{:<20} {:<40} {}", name, sig, desc);
    }
    println!();
}
