//! Runs the upstream `calc` test suite (see `tests/upstream/README.md`).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, OnceLock};
use std::time::{Duration, Instant};

use num_traits::One;
use torustcalcmcp::eval::Interp;
use torustcalcmcp::value::Value;

/// Time allowed for a single statement before it is abandoned.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Builtins that must never run here: they spawn a shell, block on stdin, or
/// move the working directory out of the temporary sandbox.
const BLOCKED: &[&str] = &[
    "system", "command", "getline", "input", "scan", "scanf", "cd",
];

struct Stmt {
    code: String,
    /// `Some(id)` for a `vrfy` assertion, `None` for setup.
    case: Option<String>,
}

#[derive(Clone, PartialEq)]
enum Outcome {
    Pass,
    /// Passed, but too close to the timeout to be relied on in the baseline.
    SlowPass,
    Skip,
    Fail(String),
}

/// Length of the `{ ... }` block at the start of `src`, if it holds no `vrfy`.
fn plain_block(src: &str) -> Option<usize> {
    let (mut depth, mut quote, mut escaped, mut comment) = (0usize, None, false, false);
    let mut prev = ' ';
    for (i, c) in src.char_indices() {
        if comment {
            comment = !(prev == '*' && c == '/');
        } else if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else {
            match c {
                '"' | '\'' => quote = Some(c),
                '*' if prev == '/' => comment = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let block = &src[..=i];
                        return (!block.contains("vrfy(")).then_some(block.len());
                    }
                }
                _ => {}
            }
        }
        prev = c;
    }
    None
}

/// Split source into statements at `;`, `{` and `}` outside brackets and
/// strings, dropping comments and line continuations. A block without any
/// `vrfy` stays whole, so loops, branches and helper functions run as written.
fn split(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let (mut cur, mut line, mut start, mut depth) = (String::new(), 1, 1, 0usize);
    let mut chars = src.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == '\n' {
            line += 1;
        }
        match c {
            '/' if chars.peek().is_some_and(|&(_, d)| d == '*') => {
                chars.next();
                let mut prev = ' ';
                for (_, d) in chars.by_ref() {
                    if d == '\n' {
                        line += 1;
                    }
                    if prev == '*' && d == '/' {
                        break;
                    }
                    prev = d;
                }
                cur.push(' ');
            }
            '\\' if chars.peek().is_some_and(|&(_, d)| d == '\n') => {}
            '"' | '\'' => {
                cur.push(c);
                while let Some((_, d)) = chars.next() {
                    cur.push(d);
                    if d == '\n' {
                        line += 1;
                    }
                    if d == '\\' {
                        cur.extend(chars.next().map(|(_, e)| e));
                    } else if d == c {
                        break;
                    }
                }
            }
            '{' if depth == 0 && plain_block(&src[at..]).is_some() => {
                let end = at + plain_block(&src[at..]).unwrap_or(1);
                cur.push(c);
                while let Some((_, d)) = chars.next_if(|&(i, _)| i < end) {
                    if d == '\n' {
                        line += 1;
                    }
                    cur.push(d);
                }
                // Comments inside are dropped by a second pass over the block.
                if !src[end..].trim_start().starts_with("else") {
                    out.push((start, strip_comments(cur.trim())));
                    cur.clear();
                }
            }
            ';' | '{' | '}' if depth == 0 => {
                if !cur.trim().is_empty() {
                    out.push((start, cur.trim().to_string()));
                }
                cur.clear();
            }
            _ => {
                match c {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth = depth.saturating_sub(1),
                    _ => {}
                }
                if cur.trim().is_empty() {
                    start = line;
                }
                cur.push(c);
            }
        }
    }
    out
}

fn strip_comments(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(open) = rest.find("/*") {
        out.push_str(&rest[..open]);
        rest = rest[open..]
            .find("*/")
            .map_or("", |end| &rest[open + end + 2..]);
    }
    out + rest
}

/// If `stmt` contains a `vrfy(expr, label)` call, return `expr` and the label.
fn parse_vrfy(stmt: &str) -> Option<(String, String)> {
    if stmt.starts_with("define ") {
        return None;
    }
    let body = &stmt[stmt.find("vrfy(")? + 5..];
    let (mut depth, mut quote, mut comma, mut escaped) = (0usize, None, None, false);
    for (i, c) in body.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '[' => depth += 1,
            ')' if depth == 0 => {
                let at = comma?;
                return Some((body[..at].trim().into(), body[at + 1..i].trim().into()));
            }
            ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => comma = Some(i),
            _ => {}
        }
    }
    None
}

/// Load every upstream file as a list of per-function statement groups.
fn load(dir: &Path) -> Vec<Vec<Stmt>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("tests/upstream/cal")
        .map(|e| e.expect("dir entry").path())
        .collect();
    files.sort();
    let mut groups = Vec::new();
    let mut seen = BTreeMap::<String, usize>::new();
    for path in files {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let src = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let mut group: Vec<Stmt> = Vec::new();
        // calc runs a file in one interpreter, so functions and globals made
        // by earlier sections are in scope. Each section starts with them.
        let mut earlier: Vec<String> = Vec::new();
        for (line, code) in split(&src) {
            if code.starts_with("define ") && !group.is_empty() {
                // What was read just before a function is part of its setup.
                let reads: Vec<Stmt> = group
                    .iter()
                    .rev()
                    .take_while(|s| s.case.is_none() && !s.code.starts_with("define "))
                    .filter(|s| s.code.starts_with("read "))
                    .map(|s| Stmt {
                        code: s.code.clone(),
                        case: None,
                    })
                    .collect();
                groups.push(std::mem::take(&mut group));
                group.extend(earlier.iter().map(|code| Stmt {
                    code: code.clone(),
                    case: None,
                }));
                group.extend(reads.into_iter().rev());
            }
            let Some((expr, label)) = parse_vrfy(&code) else {
                if is_declaration(&code) {
                    earlier.push(code.clone());
                }
                group.push(Stmt { code, case: None });
                continue;
            };
            // Identify a case by its label number, which survives line shifts.
            let number: String = label
                .trim_start_matches(['\'', '"'])
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            let mut id = if number.is_empty() {
                format!("{file}:L{line}")
            } else {
                format!("{file}:{number}")
            };
            let n = seen.entry(id.clone()).or_default();
            *n += 1;
            if *n > 1 {
                id = format!("{id}#{n}");
            }
            group.push(Stmt {
                // As inside `vrfy(...)`: `#x` must not start the line.
                code: format!("({expr})"),
                case: Some(id),
            });
        }
        groups.push(group);
    }
    groups
}

/// A whole function definition or a `global` statement.
fn is_declaration(code: &str) -> bool {
    let whole_function = code.starts_with("define ") && (code.ends_with('}') || code.contains('='));
    whole_function || code.starts_with("global ")
}

fn is_blocked(code: &str) -> bool {
    let words: Vec<&str> = code
        .split_inclusive('(')
        .filter_map(|s| s.strip_suffix('('))
        .collect();
    words.iter().any(|before| {
        let name = before
            .rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        BLOCKED.contains(&name)
    })
}

fn run_stmt(it: &mut Interp, stmt: &Stmt) -> Outcome {
    if is_blocked(&stmt.code) {
        return Outcome::Skip;
    }
    match it.eval_str(&stmt.code) {
        Ok(Value::Number(n)) if n.is_one() => Outcome::Pass,
        Ok(_) => Outcome::Fail("result is not 1".into()),
        Err(e) => Outcome::Fail(e.replace(['\n', '\t'], " ")),
    }
}

/// Run one group on a worker thread. A statement that hangs or panics is
/// recorded, skipped, and the group is replayed with a fresh interpreter.
fn run_group(group: Arc<Vec<Stmt>>, results: &mut BTreeMap<String, Outcome>) {
    let mut bad = HashSet::new();
    loop {
        let (tx, rx) = mpsc::channel();
        let (work, skip) = (group.clone(), bad.clone());
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let mut it = Interp::new();
                for (i, stmt) in work.iter().enumerate() {
                    if skip.contains(&i) {
                        continue;
                    }
                    if tx.send((i, None)).is_err() {
                        return;
                    }
                    let started = Instant::now();
                    let mut outcome = run_stmt(&mut it, stmt);
                    if outcome == Outcome::Pass && started.elapsed() > TIMEOUT / 5 {
                        outcome = Outcome::SlowPass;
                    }
                    if tx.send((i, Some(outcome))).is_err() {
                        return;
                    }
                }
            })
            .expect("spawn worker");
        let mut current = None;
        let why = loop {
            match rx.recv_timeout(TIMEOUT) {
                Ok((i, None)) => current = Some(i),
                Ok((i, Some(outcome))) => {
                    current = None;
                    if let Some(id) = &group[i].case {
                        results.insert(id.clone(), outcome);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => break "timed out",
                Err(mpsc::RecvTimeoutError::Disconnected) => break "panicked",
            }
        };
        let Some(i) = current else { return };
        if let Some(id) = &group[i].case {
            results.insert(id.clone(), Outcome::Fail(why.into()));
        }
        bad.insert(i);
    }
}

/// Run the whole suite once per test process.
fn results() -> &'static BTreeMap<String, Outcome> {
    static RESULTS: OnceLock<BTreeMap<String, Outcome>> = OnceLock::new();
    RESULTS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let groups = load(&root.join("tests/upstream/cal"));
        let sandbox = std::env::temp_dir().join(format!("rcalc-upstream-{}", std::process::id()));
        std::fs::create_dir_all(&sandbox).expect("sandbox");
        std::env::set_current_dir(&sandbox).expect("enter sandbox");
        // `read` may only find the vendored files, never an installed calc's.
        let upstream = root.join("tests/upstream");
        std::env::set_var(
            "CALCPATH",
            std::env::join_paths([upstream.join("lib"), upstream.join("cal")]).expect("CALCPATH"),
        );
        let mut results = BTreeMap::new();
        for group in groups {
            run_group(Arc::new(group), &mut results);
        }
        std::env::set_current_dir(root).expect("leave sandbox");
        let _ = std::fs::remove_dir_all(&sandbox);

        let report: String = results
            .iter()
            .filter_map(|(id, o)| match o {
                Outcome::Pass | Outcome::SlowPass => None,
                Outcome::Skip => Some(format!("{id}\tskipped\n")),
                Outcome::Fail(why) => Some(format!("{id}\t{why}\n")),
            })
            .collect();
        let _ = std::fs::write(root.join("target/upstream_failures.tsv"), report);
        results
    })
}

fn passed(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Pass | Outcome::SlowPass)
}

fn summary(results: &BTreeMap<String, Outcome>) -> String {
    let pass = results.values().filter(|o| passed(o)).count();
    let skip = results.values().filter(|o| **o == Outcome::Skip).count();
    format!(
        "upstream calc: {} cases, {pass} passed, {} failed, {skip} skipped",
        results.len(),
        results.len() - pass - skip
    )
}

#[test]
fn upstream_cases_in_baseline_still_pass() {
    let results = results();
    println!("{}", summary(results));
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/upstream/passing.txt");
    let passing: BTreeSet<&str> = results
        .iter()
        .filter(|(_, o)| passed(o))
        .map(|(id, _)| id.as_str())
        .collect();
    if std::env::var_os("UPDATE_UPSTREAM_BASELINE").is_some() {
        let text: String = passing
            .iter()
            .filter(|id| results[**id] == Outcome::Pass)
            .map(|id| format!("{id}\n"))
            .collect();
        std::fs::write(&path, text).expect("write baseline");
        return;
    }
    let text = std::fs::read_to_string(&path).expect("tests/upstream/passing.txt");
    let mut baseline: BTreeSet<&str> = text.lines().collect();
    // calc's script runs these only if it can open /dev/full, which macOS
    // lacks; each case runs on its own here, so the guard has to be repeated.
    if !Path::new("/dev/full").exists() {
        baseline.remove("regress.cal:7133");
        baseline.remove("regress.cal:7134");
    }
    let regressed: Vec<_> = baseline.difference(&passing).collect();
    let gained = passing
        .difference(&baseline)
        .filter(|id| results[**id] == Outcome::Pass)
        .count();
    if gained > 0 {
        println!("{gained} newly passing; update the baseline (see README)");
    }
    assert!(regressed.is_empty(), "no longer passing: {regressed:?}");
}

#[test]
#[ignore = "full upstream parity is not reached yet"]
fn upstream_full_parity() {
    let results = results();
    assert!(results.values().all(passed), "{}", summary(results));
}
