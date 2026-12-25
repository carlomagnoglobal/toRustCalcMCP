//! Web-based REPL for rcalc.

use serde_json::{json, Value as J};
use std::cell::RefCell;
use std::rc::Rc;
use tiny_http::{Header, Request, Response, Server};
use torustcalcmcp::eval::Interp;

fn main() {
    torustcalcmcp::with_deep_stack(serve)
}

fn serve() {
    let port = 8888;
    let server = Server::http(format!("127.0.0.1:{}", port)).expect("Failed to bind to port");

    println!("rcalc web interface running at: http://localhost:{}", port);
    println!("Manual: http://localhost:{}/manual/", port);
    println!("Press Ctrl+C to stop.\n");

    let interp = Rc::new(RefCell::new(Interp::new()));

    for request in server.incoming_requests() {
        let interp = Rc::clone(&interp);
        handle_request(request, &interp);
    }
}

/// The manual at `/manual/NAME.html`.
fn manual(path: &str) -> Option<String> {
    let name = path.strip_prefix("/manual/")?.strip_suffix(".html")?;
    let manuals = torustcalcmcp::manual::all(torustcalcmcp::reference::entries());
    let manual = manuals.iter().find(|manual| manual.name == name)?;
    Some(manual.html())
}

/// `lang.json` as a script, so that the page has it before it is drawn.
fn languages() -> String {
    let texts = include_str!("../web/lang.json").trim();
    format!("const LANGUAGES = {texts};\n")
}

/// The functions and commands, each with how to use it and what it does.
fn functions() -> String {
    let mut listed: Vec<_> = torustcalcmcp::reference::entries().iter().collect();
    listed.sort_by(|a, b| a.name.cmp(&b.name));
    let rows = listed.iter().flat_map(|entry| {
        let usages = entry.usages.iter();
        usages.map(|(usage, about)| json!({"name": entry.name, "usage": usage, "about": about}))
    });
    J::Array(rows.collect()).to_string()
}

const HTML: &str = "text/html; charset=utf-8";
const SCRIPT: &str = "application/javascript; charset=utf-8";
const JSON: &str = "application/json";

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("a valid header")
}

fn send(request: Request, status: u16, kind: &str, body: String) {
    let response = Response::from_string(body)
        .with_status_code(status)
        .with_header(header("Content-Type", kind));
    let _ = request.respond(response);
}

fn handle_request(mut request: Request, interp: &Rc<RefCell<Interp>>) {
    let path = request.url().to_string();
    let file = |text: &str| text.to_string();
    match (request.method().as_str(), path.as_str()) {
        ("GET", "/") => send(request, 200, HTML, file(include_str!("../web/index.html"))),
        ("GET", "/style.css") => {
            let css = file(include_str!("../web/style.css"));
            send(request, 200, "text/css; charset=utf-8", css);
        }
        ("GET", "/app.js") => send(request, 200, SCRIPT, file(include_str!("../web/app.js"))),
        ("GET", "/settings.js") => {
            let script = file(include_str!("../web/settings.js"));
            send(request, 200, SCRIPT, script);
        }
        ("GET", "/lang.js") => send(request, 200, SCRIPT, languages()),
        ("GET", "/api/functions") => send(request, 200, JSON, functions()),
        ("GET", "/manual" | "/manual/") => {
            let response = Response::from_string("").with_status_code(302);
            let to = header("Location", "/manual/rcalc.html");
            let _ = request.respond(response.with_header(to));
        }
        ("POST", "/api/calc") => {
            let mut body = String::new();
            let read = request.as_reader().read_to_string(&mut body).is_ok();
            let body: Option<J> = read.then(|| serde_json::from_str(&body).ok()).flatten();
            let expression = body.as_ref().and_then(|body| body["expression"].as_str());
            let Some(expression) = expression else {
                let wrong = json!({"success": false, "error": "Invalid request"});
                return send(request, 400, JSON, wrong.to_string());
            };
            let answer = match interp.borrow_mut().eval_render(expression) {
                Ok(text) => json!({"success": true, "result": text, "expression": expression}),
                Err(e) => json!({"success": false, "error": e, "expression": expression}),
            };
            let response = Response::from_string(answer.to_string())
                .with_header(header("Content-Type", JSON))
                .with_header(header("Access-Control-Allow-Origin", "*"));
            let _ = request.respond(response);
        }
        ("GET", path) => match manual(path) {
            Some(page) => send(request, 200, HTML, page),
            None => send(request, 404, "text/plain", file("Not found")),
        },
        _ => send(request, 404, "text/plain", file("Not found")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text of the page is there in every language.
    #[test]
    fn test_languages_are_complete() {
        let languages: J = serde_json::from_str(include_str!("../web/lang.json")).unwrap();
        let languages = languages.as_object().unwrap();
        let names: Vec<&String> = languages.keys().collect();
        assert_eq!(names, ["de", "en", "es", "fr", "he", "it", "pt"]);
        let english: Vec<&String> = languages["en"].as_object().unwrap().keys().collect();
        for (name, texts) in languages {
            let texts = texts.as_object().unwrap();
            assert_eq!(texts.keys().collect::<Vec<_>>(), english, "{name}");
            for (key, text) in texts {
                assert!(
                    text.as_str().is_some_and(|t| !t.is_empty()),
                    "{name}: {key}"
                );
            }
            assert!(texts["found"].as_str().unwrap().contains("{n}"), "{name}");
        }
        let page = include_str!("../web/index.html");
        for mark in ["data-text=\"", "data-label=\"", "data-placeholder=\""] {
            for part in page.split(mark).skip(1) {
                let key = part.split('"').next().unwrap();
                assert!(languages["en"].get(key).is_some(), "no text for {key}");
            }
        }
    }

    #[test]
    fn test_functions_and_manuals_are_served() {
        let functions: J = serde_json::from_str(&functions()).unwrap();
        assert!(functions.as_array().unwrap().len() > 500);
        assert!(manual("/manual/rcalc-web.html").is_some());
        assert!(manual("/manual/../secret.html").is_none());
    }
}
