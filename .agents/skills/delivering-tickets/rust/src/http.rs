//! HTTP through the system `curl`, which brings the user's certificates and proxy settings without a TLS stack here.
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub body: Option<&'a str>,
}
pub struct Response {
    pub status: u16,
    pub body: String,
}
impl Response {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}
pub const READ_METHODS: [&str; 2] = ["GET", "HEAD"];

/// A quoted value of a curl config file.
fn quoted(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn config(r: &Request) -> Result<String, String> {
    let mut lines = vec![
        "silent".to_string(),
        "show-error".into(),
        "globoff".into(),
        "max-time = 300".into(),
        "proto = \"=http,https\"".into(),
        format!("url = {}", quoted(r.url)),
        "write-out = \"\\n%{http_code}\"".into(),
    ];
    match r.method {
        "GET" => {}
        "HEAD" => lines.push("head".into()),
        method => lines.push(format!("request = {}", quoted(method))),
    }
    for (name, value) in r.headers {
        if format!("{name}{value}").contains(['\r', '\n', '\0']) {
            return Err(format!("the value of header {name:?} has a line break"));
        }
        lines.push(format!("header = {}", quoted(&format!("{name}: {value}"))));
    }
    if let Some(body) = r.body {
        lines.push(format!("data-raw = {}", quoted(body)));
    }
    // why: on a redirect to another host curl drops only `Authorization`, so any other credential header must not follow.
    let safe = |name: &str| {
        ["accept", "content-type", "authorization"].contains(&name.to_lowercase().as_str())
    };
    if READ_METHODS.contains(&r.method) && r.headers.iter().all(|(name, _)| safe(name)) {
        lines.push("location".into());
        lines.push("proto-redir = \"=http,https\"".into());
    }
    Ok(lines.join("\n") + "\n")
}

/// The request goes in on stdin: a token in the arguments would show in the process list.
pub fn send(r: &Request) -> Result<Response, String> {
    let config = config(r)?;
    let mut child = Command::new("curl")
        .args(["-q", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    let written = child.stdin.take().unwrap().write_all(config.as_bytes());
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let error = String::from_utf8_lossy(&out.stderr);
        return Err(format!("request to {} failed: {}", r.url, error.trim()));
    }
    written.map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').ok_or("curl gave no status")?;
    Ok(Response {
        status: status.trim().parse().map_err(|_| "curl gave no status")?,
        body: if r.method == "HEAD" {
            String::new()
        } else {
            body.into()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request<'a>(method: &'a str, headers: &'a [(String, String)]) -> Request<'a> {
        Request {
            method,
            url: "http://x/a",
            headers,
            body: None,
        }
    }
    fn header(name: &str, value: &str) -> Vec<(String, String)> {
        vec![(name.into(), value.into())]
    }

    #[test]
    fn values_are_quoted_for_the_config_file() {
        assert_eq!(quoted("a\"b\\c\nd\te\r"), r#""a\"b\\c\nd\te\r""#);
        let body = Some("{\"a\":\"x\"}\nurl = evil");
        let c = config(&Request {
            body,
            ..request("POST", &[])
        })
        .unwrap();
        assert!(c.contains(r#"data-raw = "{\"a\":\"x\"}\nurl = evil""#));
        assert!(c.contains("request = \"POST\""));
    }

    #[test]
    fn only_a_read_with_a_strippable_credential_follows_redirects() {
        let follows = |method, name| {
            config(&request(method, &header(name, "x")))
                .unwrap()
                .contains("\nlocation\n")
        };
        assert!(follows("GET", "Authorization"));
        assert!(follows("HEAD", "accept"));
        assert!(!follows("GET", "X-Api-Key"));
        assert!(!follows("POST", "Authorization"));
    }

    #[test]
    fn a_line_break_in_a_header_is_refused_without_showing_the_value() {
        let error = config(&request("GET", &header("X-Key", "secret\r\nX: 1"))).unwrap_err();
        assert!(!error.contains("secret"));
    }
}
