//! The manuals of the three programs, as manual pages, HTML and Markdown.
//!
//! Each is made of the same parts, so that the forms cannot differ.
//! `tests/reference.rs` writes them to `docs/man`, and `rcalc-web` serves the
//! HTML at `/manual/`.

use crate::help;
use crate::reference::Entry;

/// A part of a section.
enum Block {
    /// A paragraph.
    Text(String),
    /// Lines to be shown as they are.
    Lines(String),
    /// A command, function or tool: how to use it, what it does, an example.
    Item {
        usages: Vec<(String, String)>,
        example: String,
    },
}

struct Section {
    title: String,
    blocks: Vec<Block>,
}

pub struct Manual {
    pub name: &'static str,
    about: &'static str,
    synopsis: &'static str,
    sections: Vec<Section>,
    see: &'static [&'static str],
}

const HOME: &str = "https://github.com/carlomagnoglobal/toRustCalcMCP";

/// The manuals of `rcalc`, `rcalc-web` and `toRustCalcMCP`.
pub fn all(entries: &[Entry]) -> [Manual; 3] {
    [rcalc(entries), web(), mcp()]
}

fn text(text: &str) -> Block {
    Block::Text(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn lines(lines: &str) -> Block {
    Block::Lines(lines.trim_matches('\n').to_string())
}

fn item(usage: &str, about: &str) -> Block {
    Block::Item {
        usages: vec![(usage.to_string(), about.to_string())],
        example: String::new(),
    }
}

fn section(title: &str, blocks: Vec<Block>) -> Section {
    Section {
        title: title.to_string(),
        blocks,
    }
}

/// A topic of `rhelp`, under its own title unless another is given.
fn topic(name: &str, title: Option<&str>) -> Section {
    let text = help::topic(name).unwrap_or_default().trim_start();
    let (own, body) = text.split_once('\n').unwrap_or((text, ""));
    section(title.unwrap_or(own), vec![lines(body)])
}

fn rcalc(entries: &[Entry]) -> Manual {
    let list = |title: &str, commands: bool| {
        let mut listed: Vec<&Entry> = entries.iter().filter(|e| e.command == commands).collect();
        if !commands {
            listed.sort_by(|a, b| a.name.cmp(&b.name));
        }
        let blocks = listed.iter().map(|entry| Block::Item {
            usages: entry.usages.clone(),
            example: entry.session("> ", ""),
        });
        section(title, blocks.collect())
    };
    let mut sections = vec![
        topic("intro", Some("DESCRIPTION")),
        topic("usage", Some("OPTIONS")),
        list("COMMANDS", true),
    ];
    let elsewhere = [
        "intro",
        "usage",
        "command",
        "builtin",
        "environment",
        "credit",
        "mcp",
    ];
    let topics = help::TOPICS.iter();
    sections.extend(
        topics
            .filter(|name| !elsewhere.contains(name))
            .map(|name| topic(name, None)),
    );
    sections.push(list("FUNCTIONS", false));
    sections.push(topic("environment", Some("ENVIRONMENT")));
    sections.push(topic("credit", Some("AUTHORS")));
    Manual {
        name: "rcalc",
        about: "arbitrary-precision calculator, a Rust port of calc",
        synopsis: "rcalc [options] [--] [commands ...]",
        sections,
        see: &["rcalc-web", "toRustCalcMCP"],
    }
}

fn web() -> Manual {
    Manual {
        name: "rcalc-web",
        about: "the calculator rcalc in a web browser",
        synopsis: "rcalc-web",
        sections: vec![
            section(
                "DESCRIPTION",
                vec![
                    text(
                        "rcalc-web starts a small web server on this computer and serves a page \
                         where calc's language can be typed, with the engine of rcalc behind it. \
                         Open http://localhost:8888 in a browser. Ctrl-C stops the server.",
                    ),
                    text(
                        "It takes no options and reads no startup files. If port 8888 is in use \
                         it stops with an error.",
                    ),
                    text(
                        "There is one session: every page that is open shares its variables, \
                         functions and settings, and they last until the server stops.",
                    ),
                ],
            ),
            section(
                "THE PAGE",
                vec![
                    item("Enter", "run what is typed"),
                    item("Shift-Enter", "start a new line, as for a function"),
                    item(
                        "Tab",
                        "complete the name being typed; the names that fit are shown above, and \
                         the arrows choose among them",
                    ),
                    item(
                        "Up, Down",
                        "go through what was run before, also on earlier visits",
                    ),
                    item("Ctrl-L", "clear what is shown; variables stay"),
                    item(
                        "Edit, Copy",
                        "beside each line: type it again, or copy its result",
                    ),
                    item(
                        "Numbers",
                        "show numbers as decimals, fractions, in another base and so on, and \
                         with how many decimal places; results are worked out as closely",
                    ),
                    item(
                        "Functions and commands",
                        "all of them, with a box to find one; a click shows its help",
                    ),
                    item(
                        "Help",
                        "the topics of rhelp, calc's own help and the three manuals; rhelp, help \
                         and ? may also be typed",
                    ),
                ],
            ),
            section(
                "APPEARANCE",
                vec![
                    text(
                        "At the top are the language of the page, its colours and its width. The \
                         browser keeps these choices.",
                    ),
                    item(
                        "Language",
                        "English, French, Spanish, Portuguese, Italian, German or Hebrew, at \
                         first that of the browser; help and error texts are in English",
                    ),
                    item("Colours", "those of the system, light, or dark"),
                    item("Width", "a column of limited width, or the whole screen"),
                ],
            ),
            section(
                "ADDRESSES",
                vec![
                    item("GET /", "the page"),
                    item(
                        "GET /api/functions",
                        "the functions and commands as JSON, with name, usage and about",
                    ),
                    item("GET /manual/", "the manual of rcalc"),
                    item(
                        "GET /manual/NAME.html",
                        "the manual of rcalc, rcalc-web or toRustCalcMCP",
                    ),
                    Block::Item {
                        usages: vec![(
                            "POST /api/calc".to_string(),
                            "run an expression, given as JSON; the answer has success, \
                             expression, and result or error"
                                .to_string(),
                        )],
                        example: "$ curl -d '{\"expression\": \"2^100\"}' \
                                  http://localhost:8888/api/calc\n\
                                  {\"expression\":\"2^100\",\
                                  \"result\":\"1267650600228229401496703205376\",\
                                  \"success\":true}\n"
                            .to_string(),
                    },
                ],
            ),
            section(
                "SECURITY",
                vec![
                    text(
                        "The server listens on 127.0.0.1 only, so other computers cannot reach \
                         it. It asks for no password, and calc's language can read and write \
                         files and run programs with the rights of whoever started it.",
                    ),
                    text(
                        "It answers only its own page and programs on this computer. A request \
                         that a browser sends for another web site is refused with status 403, \
                         and so is one for a name other than localhost, 127.0.0.1 or [::1]. Any \
                         program or user of this computer can still use it, so stop the server \
                         when it is not in use.",
                    ),
                ],
            ),
            topic("credit", Some("AUTHORS")),
        ],
        see: &["rcalc", "toRustCalcMCP"],
    }
}

fn mcp() -> Manual {
    let tools = crate::mcp::tools_list_result();
    let word = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    let mut blocks = Vec::new();
    for tool in tools["tools"].as_array().into_iter().flatten() {
        let schema = &tool["inputSchema"];
        let needed: Vec<String> = schema["required"]
            .as_array()
            .map(|names| names.iter().map(word).collect())
            .unwrap_or_default();
        let mut usages = vec![(word(&tool["name"]), word(&tool["description"]))];
        for (name, about) in schema["properties"].as_object().into_iter().flatten() {
            // What is told of a setting once holds for the other tools.
            let first = &tools["tools"][0]["inputSchema"]["properties"][name];
            let known = [about, first].map(|property| word(&property["description"]));
            let mut told: Vec<String> = known
                .into_iter()
                .find(|t| !t.is_empty())
                .into_iter()
                .collect();
            if let Some(values) = about["enum"].as_array() {
                let values: Vec<String> = values.iter().map(word).collect();
                told.push(format!("one of {}", values.join(", ")));
            } else if let (Some(least), Some(most)) =
                (about["minimum"].as_i64(), about["maximum"].as_i64())
            {
                told.push(format!("{least} to {most}"));
            }
            if needed.contains(name) {
                told.push("required".to_string());
            }
            usages.push((format!("    {name}"), told.join("; ")));
        }
        blocks.push(Block::Item {
            usages,
            example: String::new(),
        });
    }
    Manual {
        name: "toRustCalcMCP",
        about: "arbitrary-precision calculator as an MCP server",
        synopsis: "toRustCalcMCP --mcp\ntoRustCalcMCP [options] [--] [commands ...]",
        sections: vec![
            section(
                "DESCRIPTION",
                vec![
                    text(
                        "With --mcp, toRustCalcMCP is a server of the Model Context Protocol: a \
                         program such as an AI assistant starts it and uses the calculator \
                         through its tools. The engine is that of rcalc, with exact integers \
                         and fractions and calc's language.",
                    ),
                    text(
                        "It keeps its variables, functions and settings from one call to the \
                         next, until calc_session resets it or it stops.",
                    ),
                ],
            ),
            section(
                "OPTIONS",
                vec![
                    item(
                        "--mcp, mcp",
                        "serve MCP on standard input and output until the input ends; other \
                         arguments are ignored",
                    ),
                    item(
                        "anything else",
                        "act as rcalc, with the options described in rcalc(1)",
                    ),
                ],
            ),
            section("TOOLS", blocks),
            section(
                "SETTING UP A CLIENT",
                vec![
                    text(
                        "Most clients read a JSON file that says how to start each server. Give \
                         the full path if the program is not in PATH:",
                    ),
                    lines(
                        "{\n  \"mcpServers\": {\n    \"calc\": {\n      \
                         \"command\": \"toRustCalcMCP\",\n      \"args\": [\"--mcp\"]\n    }\n  }\n}",
                    ),
                ],
            ),
            section(
                "PROTOCOL",
                vec![
                    text(
                        "Messages are JSON-RPC 2.0, one to a line. The methods are initialize, \
                         ping, tools/list and tools/call. A message without an id gets no \
                         answer, and an unknown method gives error -32601.",
                    ),
                    text(
                        "A result has the text and the same as structuredContent. A mistake in \
                         an expression is not an error of the protocol: the result has isError \
                         set and the text says what is wrong.",
                    ),
                ],
            ),
            section(
                "EXAMPLE",
                vec![lines(
                    "$ echo '{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":\n  \
                     {\"name\":\"calc_eval\",\"arguments\":{\"expression\":\"2^100\"}}}' |\n  \
                     tr -d '\\n' | toRustCalcMCP --mcp",
                )],
            ),
            section(
                "SECURITY",
                vec![text(
                    "calc's language can read and write files and run programs, and so can \
                     whoever calls calc_eval, with the rights of the user who runs the server. \
                     Connect only clients that may do that.",
                )],
            ),
            topic("credit", Some("AUTHORS")),
        ],
        see: &["rcalc", "rcalc-web"],
    }
}

const MADE: &str = "Made by tests/reference.rs; do not edit.";

impl Manual {
    /// As a manual page for `man`.
    pub fn roff(&self) -> String {
        let name = roff_words(self.name);
        let mut page = format!(
            ".\\\" {MADE}\n.TH {} 1 \"\" \"toRustCalcMCP {}\" \"User Commands\"\n\
             .SH NAME\n{name} \\- {}\n.SH SYNOPSIS\n.nf\n{}.fi\n",
            name.to_uppercase(),
            env!("CARGO_PKG_VERSION"),
            roff_words(self.about),
            roff_lines(self.synopsis),
        );
        for section in &self.sections {
            page.push_str(&format!(".SH \"{}\"\n", section.title));
            for block in &section.blocks {
                match block {
                    Block::Text(text) => page.push_str(&format!(".PP\n{}", roff_lines(text))),
                    Block::Lines(lines) => {
                        page.push_str(&format!(".PP\n.nf\n{}.fi\n", roff_lines(lines)));
                    }
                    Block::Item { usages, example } => {
                        for (usage, about) in usages {
                            let (inner, usage) = match usage.strip_prefix("    ") {
                                Some(usage) => (true, usage),
                                None => (false, usage.as_str()),
                            };
                            let item =
                                format!(".TP\n.B {}{}", roff_lines(usage), roff_lines(about));
                            page.push_str(&match inner {
                                true => format!(".RS\n{item}.RE\n"),
                                false => item,
                            });
                        }
                        if !example.is_empty() {
                            let example = roff_lines(example);
                            page.push_str(&format!(".RS\n.PP\n.nf\n{example}.fi\n.RE\n"));
                        }
                    }
                }
            }
        }
        page.push_str(".SH \"SEE ALSO\"\n");
        for other in self.see {
            page.push_str(&format!(".BR {} (1),\n", roff_words(other)));
        }
        page.push_str(&format!(".BR calc (1)\n.PP\n{HOME}\n"));
        page
    }

    /// In Markdown.
    pub fn markdown(&self) -> String {
        let mut page = format!(
            "<!-- {MADE} -->\n\n# {}\n\n{}\n\n```text\n{}\n```\n\n",
            self.name,
            plain(self.about),
            self.synopsis
        );
        for section in &self.sections {
            let title = capital(&section.title);
            page.push_str(&format!("- [{title}](#{})\n", anchor(&title)));
        }
        for section in &self.sections {
            page.push_str(&format!("\n## {}\n", capital(&section.title)));
            for block in &section.blocks {
                match block {
                    Block::Text(text) => page.push_str(&format!("\n{}\n", plain(text))),
                    Block::Lines(lines) => {
                        page.push_str(&format!("\n```text\n{}\n```\n", lines.trim_end()));
                    }
                    Block::Item { usages, example } => {
                        for (at, (usage, about)) in usages.iter().enumerate() {
                            let about = plain(about);
                            page.push_str(&match (at, usage.strip_prefix("    ")) {
                                (0, _) => format!("\n### `{usage}`\n\n{about}\n\n"),
                                (_, Some(usage)) => format!("- `{usage}`: {about}\n"),
                                (_, None) => format!("`{usage}`: {about}\n\n"),
                            });
                        }
                        if !example.is_empty() {
                            page.push_str(&format!("```text\n{example}```\n"));
                        }
                    }
                }
            }
        }
        page.push_str("\n## See also\n\n");
        for other in self.see {
            page.push_str(&format!("- [{other}]({other}.md)\n"));
        }
        page.push_str(&format!("- <{HOME}>\n"));
        // No more than one blank line, and none at the end of a list.
        while page.contains("\n\n\n#") {
            page = page.replace("\n\n\n#", "\n\n#");
        }
        page
    }

    /// As a page of its own for a browser.
    pub fn html(&self) -> String {
        let mut index = String::new();
        let mut body = String::new();
        for section in &self.sections {
            let title = html(&capital(&section.title));
            let id = anchor(&title);
            index.push_str(&format!("<li><a href=\"#{id}\">{title}</a></li>\n"));
            body.push_str(&format!("<section id=\"{id}\">\n<h2>{title}</h2>\n"));
            for block in &section.blocks {
                match block {
                    Block::Text(text) => body.push_str(&format!("<p>{}</p>\n", html(text))),
                    Block::Lines(lines) => {
                        body.push_str(&format!("<pre>{}</pre>\n", html(lines)));
                    }
                    Block::Item { usages, example } => {
                        body.push_str("<article>\n");
                        for (usage, about) in usages {
                            let class = match usage.starts_with(' ') {
                                true => " class=\"inner\"",
                                false => "",
                            };
                            body.push_str(&format!(
                                "<h3{class}><code>{}</code></h3>\n<p{class}>{}</p>\n",
                                html(usage.trim()),
                                html(about)
                            ));
                        }
                        if !example.is_empty() {
                            body.push_str(&format!("<pre>{}</pre>\n", html(example)));
                        }
                        body.push_str("</article>\n");
                    }
                }
            }
            body.push_str("</section>\n");
        }
        let programs = ["rcalc", "rcalc-web", "toRustCalcMCP"].map(|name| {
            let here = match name == self.name {
                true => " aria-current=\"page\"",
                false => "",
            };
            format!("<a href=\"{name}.html\"{here}>{name}</a>\n")
        });
        include_str!("manual.html")
            .replace("{made}", MADE)
            .replace("{name}", self.name)
            .replace("{about}", &html(self.about))
            .replace("{version}", env!("CARGO_PKG_VERSION"))
            .replace("{synopsis}", &html(self.synopsis))
            .replace("{home}", HOME)
            .replace("{programs}", &programs.concat())
            .replace("{index}", &index)
            .replace("{body}", &body)
    }
}

/// `THE PAGE` as `The page`.
fn capital(title: &str) -> String {
    let lower = title.to_lowercase().replace("mcp", "MCP");
    let mut letters = lower.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

/// The name of a section in a link, as GitHub makes it.
fn anchor(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}

fn html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Text in Markdown that no sign in it changes.
fn plain(text: &str) -> String {
    let mut plain = String::new();
    for c in text.chars() {
        if "\\`*_<>[]|".contains(c) {
            plain.push('\\');
        }
        plain.push(c);
    }
    plain
}

fn roff_words(text: &str) -> String {
    text.replace('\\', "\\e").replace('-', "\\-")
}

/// Lines for `roff`, to be shown as they are.
fn roff_lines(text: &str) -> String {
    let line = |line: &str| {
        let guard = if line.starts_with(['.', '\'']) {
            "\\&"
        } else {
            ""
        };
        format!("{guard}{}\n", roff_words(line.trim_end()))
    };
    text.lines().map(line).collect()
}
