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
        .with_header(header("Content-Type", kind))
        // No other site may show the page inside its own.
        .with_header(header("Content-Security-Policy", "frame-ancestors 'none'"));
    let _ = request.respond(response);
}

/// Whether `host`, as a browser or `curl` gives it, is this computer. A site can
/// make its own name lead to this server, and is then known by that name.
fn is_local(host: &str) -> bool {
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    ["localhost", "127.0.0.1", "[::1]"]
        .iter()
        .any(|local| name.eq_ignore_ascii_case(local))
}

/// Whether to answer a request. The language can read and write files, so only
/// the server's own page and programs on this computer may use it. A browser
/// says in `Origin` which site sends a `POST`; other programs leave it out.
fn is_allowed(hosts: &[&str], origins: &[&str]) -> bool {
    let [host] = hosts else {
        return false;
    };
    let own = |origin: &&str| {
        let from = origin.strip_prefix("http://");
        from.is_some_and(|from| from.eq_ignore_ascii_case(host))
    };
    is_local(host) && origins.iter().all(own)
}

/// The values of a header of a request.
fn values<'a>(request: &'a Request, name: &'static str) -> Vec<&'a str> {
    let headers = request.headers().iter();
    headers
        .filter(|header| header.field.equiv(name))
        .map(|header| header.value.as_str())
        .collect()
}

fn handle_request(mut request: Request, interp: &Rc<RefCell<Interp>>) {
    if !is_allowed(&values(&request, "Host"), &values(&request, "Origin")) {
        let wrong = json!({"success": false, "error": "request from another site refused"});
        return send(request, 403, JSON, wrong.to_string());
    }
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
            send(request, 200, JSON, answer.to_string());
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
    fn test_only_this_computer_is_answered() {
        let own = "localhost:8888";
        for host in [
            own,
            "127.0.0.1:8888",
            "[::1]:8888",
            "LOCALHOST",
            "localhost:9000",
        ] {
            assert!(is_allowed(&[host], &[]), "{host}");
            assert!(is_allowed(&[host], &[&format!("http://{host}")]), "{host}");
        }
        // A name of another site that leads here.
        for host in [
            "",
            "evil.example",
            "evil.example:8888",
            "localhost.evil.example:8888",
        ] {
            assert!(!is_allowed(&[host], &[]), "{host}");
            assert!(!is_allowed(&[host], &[&format!("http://{host}")]), "{host}");
        }
        // Another site, another server of this computer, and a page without a name.
        for origin in [
            "http://evil.example",
            "https://localhost:8888",
            "http://localhost:3000",
            "http://localhost:8888.evil.example",
            "http://127.0.0.1:8888",
            "null",
            "",
        ] {
            assert!(!is_allowed(&[own], &[origin]), "{origin}");
        }
        assert!(!is_allowed(
            &[own],
            &["http://localhost:8888", "http://evil.example"]
        ));
        assert!(!is_allowed(&[], &[]));
        assert!(!is_allowed(&[own, "evil.example"], &[]));
    }

    #[test]
    fn test_functions_and_manuals_are_served() {
        let functions: J = serde_json::from_str(&functions()).unwrap();
        assert!(functions.as_array().unwrap().len() > 500);
        assert!(manual("/manual/rcalc-web.html").is_some());
        assert!(manual("/manual/../secret.html").is_none());
    }
}
