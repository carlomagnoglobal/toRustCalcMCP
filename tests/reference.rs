//! Runs the examples of `src/examples.txt`, and checks that the pages made from
//! them are up to date. `UPDATE_REFERENCE=1 cargo test --test reference` writes
//! the results and the pages again.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use torustcalcmcp::reference::{self, Entry};

/// What each example of an entry shows, on a session of their own.
fn run(entry: &Entry, folder: &Path, complaints: &mut Vec<String>) -> Vec<String> {
    let mut input = String::new();
    for example in &entry.examples {
        let line = match example.varies {
            true => "",
            false => example.input.as_str(),
        };
        input.push_str(&format!("{line}\nprint \"\\n~~~\"\n"));
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_rcalc"))
        .args(["-q", "-p", "-c"])
        .current_dir(folder)
        .env_remove("CALCPATH")
        .env_remove("CALCRC")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start rcalc");
    let mut typed = child.stdin.take().unwrap();
    typed.write_all(input.as_bytes()).unwrap();
    drop(typed);
    let output = child.wait_with_output().unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    if !errors.trim().is_empty() {
        complaints.push(format!("{}: {}", entry.name, errors.trim()));
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut shown: Vec<String> = text.split("\n~~~\n").map(str::to_string).collect();
    shown.pop();
    let ends = |text: &String| match text.is_empty() || text.ends_with('\n') {
        true => text.clone(),
        false => format!("{text}\n"),
    };
    shown.iter().map(ends).collect()
}

#[test]
fn test_examples_and_their_pages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let update = std::env::var_os("UPDATE_REFERENCE").is_some();
    let file = root.join("src/examples.txt");
    let mut entries = reference::parse(&std::fs::read_to_string(&file).unwrap());

    let folder = std::env::temp_dir().join(format!("rcalc-examples-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let mut wrong = Vec::new();
    let mut complaints = Vec::new();
    for entry in &mut entries {
        let shown = run(entry, &folder, &mut complaints);
        assert_eq!(shown.len(), entry.examples.len(), "{}", entry.name);
        for (example, shown) in entry.examples.iter_mut().zip(shown) {
            if !example.varies && example.shown != shown {
                wrong.push(format!("{}\n{shown}", example.input));
                example.shown = shown;
            }
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();

    // Not even an update accepts an example that is not right.
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));

    let mut pages: BTreeMap<PathBuf, String> = BTreeMap::new();
    pages.insert(file, reference::source(&entries));
    for manual in torustcalcmcp::manual::all(&entries) {
        let path = |kind: &str| root.join(format!("docs/man/{}.{kind}", manual.name));
        pages.insert(path("1"), manual.roff());
        pages.insert(path("md"), manual.markdown());
        pages.insert(path("html"), manual.html());
    }
    for commands in [true, false] {
        let folder = root.join(if commands {
            "docs/commands"
        } else {
            "docs/functions"
        });
        pages.insert(
            folder.join("README.md"),
            reference::index(&entries, commands),
        );
        for entry in entries.iter().filter(|entry| entry.command == commands) {
            pages.insert(folder.join(entry.file()), entry.page());
        }
    }
    for (path, text) in &pages {
        if update {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        } else if std::fs::read_to_string(path).ok().as_ref() != Some(text) {
            wrong.push(format!("{} is out of date", path.display()));
        }
    }
    let advice = "UPDATE_REFERENCE=1 cargo test --test reference brings them up to date";
    assert!(update || wrong.is_empty(), "{}\n{advice}", wrong.join("\n"));
}

#[test]
fn test_every_function_has_an_example() {
    let entries = reference::entries();
    let has = |name: &str, command: bool| {
        let mut entries = entries.iter();
        entries.any(|e| e.name == name && e.command == command && !e.examples.is_empty())
    };
    for (name, ..) in torustcalcmcp::builtins::catalog() {
        assert!(
            has(name, false),
            "{name} has no example in src/examples.txt"
        );
    }
    for entry in entries {
        assert!(
            !entry.usages.is_empty(),
            "{} is not in the catalog",
            entry.name
        );
        let text = torustcalcmcp::help::own(&entry.name).unwrap();
        assert!(text.contains(&entry.text()), "{}", entry.name);
    }
}
