//! Runs the upstream `calc` test suite (see `tests/upstream/README.md`).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use num_traits::One;
use torustcalcmcp::eval::Interp;
use torustcalcmcp::value::Value;

/// Time allowed for a single statement before it is abandoned.
const TIMEOUT: Duration = Duration::from_secs(20);
/// Setup that takes longer than this is not repeated.
const SLOW: Duration = Duration::from_secs(1);
/// Time allowed for the trigonometric identity checks of test9500, which
/// each work through about a thousand values.
const LONG_TIMEOUT: Duration = Duration::from_secs(60);

/// Builtins that must never run here: they spawn a shell, block on stdin, or
/// move the working directory out of the temporary sandbox.
const BLOCKED: &[&str] = &[
    "system", "command", "getline", "input", "scan", "scanf", "cd",
];

/// The condition of an enclosing `if`, and the value that enters the branch.
type Gate = (String, bool);

#[derive(Clone)]
struct Stmt {
    /// The `if`s around the statement, outermost first.
    gates: Vec<Gate>,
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

/// Whether a `{ ... }` block after `head` closes the statement.
fn ends_statement(head: &str) -> bool {
    head.is_empty()
        || head.ends_with(')')
        || head.ends_with("else")
        || head == "do"
        || head.starts_with("define ")
}

/// Split source into statements at `;`, `{` and `}` outside brackets and
/// strings, dropping comments and line continuations. A block without any
/// `vrfy` stays whole, so loops, branches and helper functions run as written.
struct Split {
    /// A function to define whole, as later cases check what it did.
    whole: bool,
    /// Marks the closing brace of a function's body.
    ends_function: bool,
    line: usize,
    code: String,
    /// Outside every function and block.
    top: bool,
    gates: Vec<Gate>,
}

/// Functions of `regress.cal` whose effects cases outside them check. They
/// are also run whole where the file calls them.
const RUN_WHOLE: [&str; 3] = ["test_newsyn", "test_assign", "test3400"];

/// Whether a statement being collected is a `do` loop.
fn starts_do(cur: &str) -> bool {
    cur.trim_start()
        .strip_prefix("do")
        .is_some_and(|rest| rest.chars().next().is_none_or(char::is_whitespace))
}

/// The length of the `while (..);` at the start of `rest`, or zero.
fn do_tail(rest: &str) -> usize {
    let Some(after) = rest.trim_start().strip_prefix("while") else {
        return 0;
    };
    let mut depth = 0usize;
    for (at, c) in after.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 1 => {
                let tail = &after[at + 1..];
                let semicolon = tail.trim_start().strip_prefix(';');
                let left = semicolon.unwrap_or(tail).len();
                return rest.len() - left;
            }
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    0
}

fn split(src: &str) -> Vec<Split> {
    let mut out = Vec::new();
    let (mut cur, mut line, mut start, mut depth) = (String::new(), 1, 1, 0usize);
    // The gate of each open brace, and the condition an `else` would negate.
    let mut braces: Vec<Option<Gate>> = Vec::new();
    let mut closed: Option<String> = None;
    // The names to restore after each open brace of a bare block.
    let mut blocks: Vec<Option<Vec<String>>> = Vec::new();
    // What runs inside bare blocks is top-level code too.
    let piece =
        |line, code: String, braces: &[Option<Gate>], blocks: &[Option<Vec<String>>]| Split {
            whole: false,
            ends_function: false,
            line,
            // A line break inside braces is only spacing, and must stay so when
            // the statement is run on its own.
            code: match braces.is_empty() {
                true => code,
                false => code.replace('\n', " "),
            },
            top: blocks.iter().take(braces.len()).all(Option::is_some),
            gates: braces.iter().flatten().cloned().collect(),
        };
    // Where each open brace that begins a function's body had its `define`.
    let mut functions: Vec<Option<usize>> = Vec::new();
    // Where the statement being collected starts.
    let mut from = 0;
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
                // An initialiser's brace does not end the statement.
                let ends = ends_statement(cur.trim());
                cur.push(c);
                while let Some((_, d)) = chars.next_if(|&(i, _)| i < end) {
                    if d == '\n' {
                        line += 1;
                    }
                    cur.push(d);
                }
                let mut ends = ends;
                if starts_do(&cur) {
                    let tail = end + do_tail(&src[end..]);
                    while let Some((_, d)) = chars.next_if(|&(i, _)| i < tail) {
                        line += usize::from(d == '\n');
                        cur.push(d);
                    }
                    ends = tail > end;
                }
                // Comments inside are dropped by a second pass over the block.
                if ends && !src[end..].trim_start().starts_with("else") {
                    out.push(piece(start, strip_comments(cur.trim()), &braces, &blocks));
                    cur.clear();
                }
            }
            ';' if depth == 0 && starts_do(&cur) => {
                cur.push(c);
                let end = at + 1 + do_tail(&src[at + 1..]);
                while let Some((_, d)) = chars.next_if(|&(i, _)| i < end) {
                    line += usize::from(d == '\n');
                    cur.push(d);
                }
                out.push(piece(start, cur.trim().to_string(), &braces, &blocks));
                cur.clear();
            }
            ';' | '{' | '}' if depth == 0 => {
                if let (Some(Some(saved)), Some(name)) =
                    (blocks.last_mut(), cur.trim().strip_prefix("local "))
                {
                    let name = name.trim().to_string();
                    let save = format!("saved_{name} = {name}");
                    saved.push(name);
                    out.push(piece(start, save, &braces, &blocks));
                    cur.clear();
                }
                if !cur.trim().is_empty() {
                    out.push(piece(start, cur.trim().to_string(), &braces, &blocks));
                }
                match c {
                    '{' => {
                        let head = cur.trim();
                        blocks.push((head.is_empty() && braces.is_empty()).then(Vec::new));
                        let gate = match head.strip_prefix("if") {
                            Some(cond) if cond.trim_start().starts_with('(') => {
                                Some((cond.trim().to_string(), true))
                            }
                            _ if head == "else" => closed.take().map(|cond| (cond, false)),
                            _ => None,
                        };
                        braces.push(gate);
                        let defines = head.starts_with("define ");
                        functions.push(defines.then_some(from));
                    }
                    '}' => {
                        // What a bare block declared `local` ends with it.
                        for name in blocks.pop().flatten().unwrap_or_default() {
                            out.push(piece(
                                line,
                                format!("{name} = saved_{name}"),
                                &braces,
                                &blocks,
                            ));
                        }
                        closed = braces.pop().flatten().map(|(cond, _)| cond);
                        if let Some(Some(begin)) = functions.pop() {
                            let source = &src[begin..=at];
                            if RUN_WHOLE.iter().any(|name| {
                                source
                                    .strip_prefix("define ")
                                    .and_then(|rest| rest.trim_start().strip_prefix(name))
                                    .is_some_and(|rest| rest.starts_with('('))
                            }) {
                                out.push(Split {
                                    whole: true,
                                    ..piece(line, strip_comments(source), &braces, &blocks)
                                });
                            }
                            out.push(Split {
                                ends_function: true,
                                ..piece(line, String::new(), &braces, &blocks)
                            });
                        }
                    }
                    _ => {}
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
                    from = at;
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
        // calc runs a file in one interpreter, so whatever earlier sections
        // did at the top level is in scope. Each section starts by redoing it.
        let mut earlier: Vec<(String, Vec<Gate>)> = Vec::new();
        let reseed = |earlier: &[(String, Vec<Gate>)]| {
            let again = earlier.iter().map(|(code, gates)| Stmt {
                gates: gates.clone(),
                code: code.clone(),
                case: None,
            });
            again.collect::<Vec<_>>()
        };
        // The line, and group, of the last statement that was not a case.
        let mut at_line = (0, 0);
        for Split {
            whole,
            ends_function,
            line,
            code,
            top,
            gates,
        } in split(&src)
        {
            if whole {
                // Stand-ins for what `regress.cal` defines itself.
                for code in [
                    "define vrfy(test, label) { if (test != 1) ecnt++; }",
                    "define prob(label) { ecnt++; }",
                    &code,
                ] {
                    earlier.push((code.to_string(), Vec::new()));
                }
                continue;
            }
            // What follows a function does not see what its body did.
            if ends_function || (code.starts_with("define ") && !group.is_empty()) {
                groups.push(std::mem::take(&mut group));
                group = reseed(&earlier);
                if ends_function {
                    continue;
                }
            }
            let Some((expr, label)) = parse_vrfy(&code) else {
                // Named blocks outlive the function that makes them.
                let names_block = code.contains("blk(\"") || code.starts_with("blkfree(\"");
                let carried = if top {
                    !code.starts_with("print ")
                } else {
                    is_declaration(&code) || names_block
                };
                if carried {
                    earlier.push((code.clone(), gates.clone()));
                }
                // As in calc, `.` changes once per line, so a line that
                // assigns several things is run whole.
                let simple = |c: &str| c.contains('=') && !c.contains(['{', '}']);
                match group.last_mut() {
                    Some(last)
                        if top
                            && at_line == (line, groups.len())
                            && last.case.is_none()
                            && last.gates.is_empty()
                            && gates.is_empty()
                            && simple(&last.code)
                            && (simple(&code) || code == "null()") =>
                    {
                        last.code = format!("{}; {code}", last.code);
                    }
                    _ => group.push(Stmt {
                        gates,
                        code,
                        case: None,
                    }),
                }
                at_line = (line, groups.len());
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
            // Some top-level checks change what later ones see.
            if top && (expr.starts_with("config(") || expr.contains('`')) {
                earlier.push((format!("({expr})"), gates.clone()));
            }
            group.push(Stmt {
                gates,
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
    // Debug builds are too slow for the identity checks to be worth it.
    let too_slow = cfg!(debug_assertions) && stmt.code.contains("verify_");
    if too_slow || is_blocked(&stmt.code) {
        return Outcome::Skip;
    }
    // Setup in a branch that is not taken is not run. Its cases are still
    // checked, against what the taken branch left.
    let mut untaken = |(cond, wanted): &Gate| {
        let code = format!("!!{cond}");
        // A condition on a parameter, which the runner does not bind, takes
        // the `if` side.
        let entered = match it.eval_str(&code) {
            _ if is_blocked(&code) => return false,
            Ok(Value::Number(n)) => n.is_one(),
            _ => true,
        };
        entered != *wanted
    };
    if stmt.case.is_none() && stmt.gates.iter().any(&mut untaken) {
        return Outcome::Pass;
    }
    // A call to `vrfy` returns null, so it leaves `.` alone.
    let dot = stmt
        .case
        .as_ref()
        .and_then(|_| it.global_vars.get(".").cloned());
    let result = it.eval_str(&stmt.code);
    // `vrfy` itself takes errors it did not expect into `ecnt`.
    if stmt.case.is_some() {
        let _ = it.eval_str("if (errcount() > ecnt) ecnt = errcount();");
    }
    if let Some(dot) = dot {
        it.global_vars.insert(".".into(), dot);
        // What the condition itself assigns to `.` stays.
        let first = stmt.code.trim_start_matches('(').split(',').next();
        if let Some(assignment) = first.filter(|a| a.starts_with(". +=")) {
            let _ = it.eval_str(assignment);
        }
    }
    match result {
        Ok(Value::Number(n)) if n.is_one() => Outcome::Pass,
        Ok(_) => Outcome::Fail("result is not 1".into()),
        Err(e) => Outcome::Fail(e.replace(['\n', '\t'], " ")),
    }
}

/// Run one group on a worker thread. A statement that hangs or panics is
/// recorded, skipped, and the group is replayed with a fresh interpreter.
/// Setup in `slow` took long in an earlier group and is not repeated: what a
/// long test run leaves behind is rarely what a later section checks.
fn run_group(
    group: Arc<Vec<Stmt>>,
    slow: &mut HashSet<String>,
    results: &mut BTreeMap<String, Outcome>,
) {
    let repeated = |(_, stmt): &(usize, &Stmt)| stmt.case.is_none() && slow.contains(&stmt.code);
    let mut bad: HashSet<usize> = group
        .iter()
        .enumerate()
        .filter(repeated)
        .map(|(i, _)| i)
        .collect();
    // Collected apart, so that this group still runs what it has found slow.
    let mut found = Vec::new();
    loop {
        let (tx, rx) = mpsc::channel();
        let (work, skip) = (group.clone(), bad.clone());
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let mut it = Interp::new();
                // calc runs these as a file being read.
                it.begin_file();
                for (i, stmt) in work.iter().enumerate() {
                    if skip.contains(&i) {
                        continue;
                    }
                    if tx.send((i, None)).is_err() {
                        return;
                    }
                    let started = Instant::now();
                    let mut outcome = run_stmt(&mut it, stmt);
                    if outcome == Outcome::Pass && started.elapsed() > SLOW {
                        outcome = Outcome::SlowPass;
                    }
                    if tx.send((i, Some(outcome))).is_err() {
                        return;
                    }
                }
            })
            .expect("spawn worker");
        let mut current = None;
        let mut began = Instant::now();
        let why = loop {
            // The statement now running is the last one announced.
            let long = current.is_some_and(|i: usize| group[i].code.contains("verify_"));
            match rx.recv_timeout(if long { LONG_TIMEOUT } else { TIMEOUT }) {
                Ok((i, None)) => {
                    current = Some(i);
                    began = Instant::now();
                }
                Ok((i, Some(outcome))) => {
                    current = None;
                    if let Some(id) = &group[i].case {
                        results.insert(id.clone(), outcome);
                    } else if began.elapsed() > SLOW {
                        found.push(i);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => break "timed out",
                Err(mpsc::RecvTimeoutError::Disconnected) => break "panicked",
            }
        };
        let Some(i) = current else { break };
        if let Some(id) = &group[i].case {
            results.insert(id.clone(), Outcome::Fail(why.into()));
        } else {
            found.push(i);
        }
        bad.insert(i);
    }
    slow.extend(found.iter().map(|&i| group[i].code.clone()));
}

/// Names the groups a worker process runs, and the file it reports to.
const WORK: &str = "UPSTREAM_WORK";
const REPORT: &str = "UPSTREAM_REPORT";
/// Groups given to one worker process. Neighbours stay together, as a later
/// one may read a file an earlier one wrote.
const BATCH: usize = 4;

/// What each worker process runs: group numbers, and for an identity check of
/// test9500, which takes seconds, the only such check to run.
fn batches(groups: &[Vec<Stmt>]) -> Vec<String> {
    let slow = |s: &Stmt| s.case.is_some() && s.code.contains("verify_");
    let mut out = Vec::new();
    for (chunk, some) in groups.chunks(BATCH).enumerate() {
        let numbers = (0..some.len()).map(|i| (chunk * BATCH + i).to_string());
        out.push(numbers.collect::<Vec<_>>().join(","));
    }
    for (g, group) in groups.iter().enumerate() {
        let checks = group.iter().enumerate().filter(|(_, s)| slow(s));
        // These come first, so that the longest work starts first.
        out.splice(0..0, checks.map(|(i, _)| format!("{g}:{i}")));
    }
    out
}

/// Setup that runs a whole test file and takes seconds. Only the first group
/// that has it runs it: what it leaves behind is not what later ones check.
const LONG_SETUP: [&str; 5] = [
    "test_2700()",
    "test_frem()",
    "test_redc()",
    "test8900(",
    "\"test8500.divmod\"",
];

/// The long setup statements that some group before `group` has.
fn done_before(groups: &[Vec<Stmt>], group: usize) -> HashSet<String> {
    let codes = groups[..group]
        .iter()
        .flatten()
        .filter(|s| s.case.is_none());
    codes
        .filter(|s| !s.code.starts_with("define "))
        .filter(|s| LONG_SETUP.iter().any(|call| s.code.contains(call)))
        .map(|s| s.code.clone())
        .collect()
}

/// Runs the groups named by `UPSTREAM_WORK` in the current directory.
#[test]
#[ignore = "started by the other tests, as a separate process"]
fn upstream_worker() {
    let (Ok(work), Some(report)) = (std::env::var(WORK), std::env::var_os(REPORT)) else {
        return;
    };
    let cal = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/upstream/cal");
    let groups = load(&cal);
    let mut results = BTreeMap::new();
    let mut slow = HashSet::new();
    for unit in work.split(',') {
        let (group, only) = match unit.split_once(':') {
            Some((group, only)) => (group, only.parse::<usize>().ok()),
            None => (unit, None),
        };
        let number = group.parse::<usize>().unwrap();
        slow.extend(done_before(&groups, number));
        let mut group = groups[number].clone();
        let mut at = 0;
        group.retain(|s| {
            at += 1;
            let check = s.case.is_some() && s.code.contains("verify_");
            match only {
                Some(only) => s.case.is_none() || only == at - 1,
                // The others run on their own, except where they are skipped.
                None => !check || cfg!(debug_assertions),
            }
        });
        run_group(Arc::new(group), &mut slow, &mut results);
    }
    let text: String = results
        .iter()
        .map(|(id, outcome)| match outcome {
            Outcome::Pass => format!("{id}\tpass\t\n"),
            Outcome::SlowPass => format!("{id}\tslow\t\n"),
            Outcome::Skip => format!("{id}\tskip\t\n"),
            Outcome::Fail(why) => format!("{id}\tfail\t{why}\n"),
        })
        .collect();
    std::fs::write(report, text).expect("write report");
}

/// Run the whole suite once per test process, spread over worker processes:
/// each has a sandbox directory of its own.
fn results() -> &'static BTreeMap<String, Outcome> {
    static RESULTS: OnceLock<BTreeMap<String, Outcome>> = OnceLock::new();
    RESULTS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut work = batches(&load(&root.join("tests/upstream/cal")));
        if cfg!(debug_assertions) {
            work.retain(|unit| !unit.contains(':'));
        }
        let sandbox = std::env::temp_dir().join(format!("rcalc-upstream-{}", std::process::id()));
        // `read` may only find the vendored files, never an installed calc's.
        let upstream = root.join("tests/upstream");
        let calcpath = std::env::join_paths([upstream.join("lib"), upstream.join("cal")]);
        let calcpath = calcpath.expect("CALCPATH");
        let exe = std::env::current_exe().expect("test program");
        // Half the processors, so that the time limits stay fair.
        let workers =
            std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 12));
        let next = AtomicUsize::new(0);
        let results = Mutex::new(BTreeMap::new());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(unit) = work.get(at) else { break };
                    let own = sandbox.join(at.to_string());
                    let report = sandbox.join(format!("{at}.tsv"));
                    std::fs::create_dir_all(&own).expect("sandbox");
                    let output = Command::new(&exe)
                        .args(["upstream_worker", "--exact", "--ignored"])
                        .current_dir(&own)
                        .env(WORK, unit)
                        .env(REPORT, &report)
                        .env("CALCPATH", &calcpath)
                        .stdin(Stdio::null())
                        .output()
                        .expect("start worker");
                    let text = std::fs::read_to_string(&report).unwrap_or_else(|_| {
                        let log = String::from_utf8_lossy(&output.stderr);
                        panic!("worker for {unit} failed: {log}")
                    });
                    let mut results = results.lock().unwrap();
                    for line in text.lines() {
                        let mut fields = line.splitn(3, '\t');
                        let mut field = || fields.next().unwrap_or_default().to_string();
                        let (id, outcome, why) = (field(), field(), field());
                        let outcome = match outcome.as_str() {
                            "pass" => Outcome::Pass,
                            "slow" => Outcome::SlowPass,
                            "skip" => Outcome::Skip,
                            _ => Outcome::Fail(why),
                        };
                        results.insert(id, outcome);
                    }
                });
            }
        });
        let _ = std::fs::remove_dir_all(&sandbox);
        let results = results.into_inner().unwrap();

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
