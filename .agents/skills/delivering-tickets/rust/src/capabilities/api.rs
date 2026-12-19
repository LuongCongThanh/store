//! Compact client for the shared environment's API. Any method other than GET / HEAD is refused unless its label is in
//! `state.approvedMutations` (approved at G1), and each write is logged. The token is never printed.
use crate::{
    http::{self, READ_METHODS},
    project::Ticket,
    read_json, scope,
    state::{items, word, SECRET_PATTERNS},
    workflow, Args, Output, Value,
};
use regex::Regex;
use serde_json::{json, Map};
use std::{collections::HashMap, fs, io::Write, path::Path};

const REFUSED: u8 = 3;
const DEFAULT_MAX: usize = 3000;

fn parse_dotenv(text: &str) -> HashMap<String, String> {
    let entry = Regex::new(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\s*=\s*(.*)$").unwrap();
    let note = Regex::new(r"\s+#.*$").unwrap();
    let mut values = HashMap::new();
    for found in text.lines().filter_map(|l| entry.captures(l)) {
        let value = found[2].trim_end();
        let inner = ['"', '\'']
            .iter()
            .find_map(|q| value.strip_prefix(*q)?.strip_suffix(*q));
        let value = inner.map_or_else(|| note.replace(value, "").into_owned(), String::from);
        values.insert(found[1].into(), value);
    }
    values
}
/// A variable from the process, else from the first env file that has it.
struct Env(Vec<HashMap<String, String>>);
impl Env {
    fn load(options: &Value) -> Self {
        let files: Vec<_> = match &options["envFiles"] {
            Value::Null => vec![".env.local", ".env"],
            files => items(files).iter().filter_map(Value::as_str).collect(),
        };
        let read = |f: &&str| parse_dotenv(&fs::read_to_string(f).unwrap_or_default());
        Self(files.iter().map(read).collect())
    }
    fn get(&self, name: &str) -> Option<String> {
        std::env::var(name)
            .ok()
            .or_else(|| self.0.iter().find_map(|file| file.get(name).cloned()))
            .filter(|v| !v.is_empty())
    }
}

/// Playwright storage state: a localStorage entry or a cookie named `key`, whose value may be JSON around the token.
fn stored_token(state: &Value, key: &str) -> Option<String> {
    let named = |list: &Value| {
        let entry = items(list).iter().find(|e| e["name"] == key)?;
        entry["value"].as_str().map(String::from)
    };
    let value = items(&state["origins"])
        .iter()
        .find_map(|origin| named(&origin["localStorage"]))
        .or_else(|| named(&state["cookies"]))?;
    match serde_json::from_str::<Value>(&value) {
        Ok(Value::String(token)) => Some(token),
        Ok(v) if v.is_object() => ["accessToken", "access_token", "token"]
            .iter()
            .find_map(|k| v[*k].as_str().map(String::from)),
        _ => Some(value),
    }
}
fn auth(options: &Value, role: &str, env: &Env) -> Result<Option<(String, String)>, String> {
    let mut auth = options["auth"].as_object().cloned().unwrap_or_default();
    if !role.is_empty() {
        let roles = options["roles"].as_object();
        let Some(own) = roles.and_then(|r| r.get(role)).and_then(Value::as_object) else {
            let names: Vec<_> = roles.into_iter().flat_map(|r| r.keys().cloned()).collect();
            let names = if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            };
            return Err(format!("unknown role {role}; roles: {names}"));
        };
        // why: a role names its own token source; the default tokenEnv must not win over a role's storage state.
        for source in ["tokenEnv", "storageState", "storageKey"] {
            auth.remove(source);
        }
        auth.extend(own.clone());
    }
    let auth = Value::Object(auth);
    let (variable, storage) = (word(&auth["tokenEnv"]), word(&auth["storageState"]));
    let mut token = if variable.is_empty() {
        None
    } else {
        env.get(variable)
    };
    if token.is_none() && !storage.is_empty() {
        let state = read_json(Path::new(storage))?.unwrap_or(Value::Null);
        token = stored_token(&state, auth["storageKey"].as_str().unwrap_or("token"));
    }
    let Some(token) = token else {
        if variable.is_empty() && storage.is_empty() {
            return Ok(None);
        }
        let from = [
            if variable.is_empty() {
                String::new()
            } else {
                format!("env {variable}")
            },
            storage.into(),
        ];
        let from: Vec<_> = from.into_iter().filter(|s| !s.is_empty()).collect();
        return Err(format!("NO TOKEN: no token ({})", from.join(" or ")));
    };
    let scheme = auth["scheme"].as_str().unwrap_or("Bearer");
    let header = auth["header"].as_str().unwrap_or("Authorization");
    Ok(Some((
        header.into(),
        if scheme.is_empty() {
            token
        } else {
            format!("{scheme} {token}")
        },
    )))
}

/// Keep `fields` (dotted paths) of each record: a list, or the list under `data` or `items`.
fn pick(data: Value, fields: &[&str]) -> Value {
    if fields.is_empty() {
        return data;
    }
    let step = |node: &Value, part: &str| match part.parse::<usize>() {
        Ok(i) if node.is_array() => node.get(i).cloned(),
        _ => node.get(part).cloned(),
    };
    let one = |item: &Value| {
        let value = |f: &&str| {
            f.split('.')
                .try_fold(item.clone(), |node, part| step(&node, part))
        };
        Value::Object(
            fields
                .iter()
                .filter_map(|f| Some((f.to_string(), value(f)?)))
                .collect::<Map<_, _>>(),
        )
    };
    if let Some(list) = data.as_array() {
        return list.iter().map(one).collect();
    }
    for name in ["data", "items"] {
        if let Some(list) = data[name].as_array() {
            let mut out = data.clone();
            out[name] = list.iter().map(one).collect();
            return out;
        }
    }
    one(&data)
}
/// A response can echo a token or a long signed URL; neither belongs in an agent's context or in committed logs.
fn redact(text: &str) -> String {
    let long_url = Regex::new(r#"(https?://[^\s"']+?)\?[^\s"']{60,}"#).unwrap();
    let mut out = long_url.replace_all(text, "$1?…").into_owned();
    for pattern in SECRET_PATTERNS {
        out = Regex::new(pattern)
            .unwrap()
            .replace_all(&out, "[redacted]")
            .into_owned();
    }
    out
}

pub fn run(cfg: &Value, a: &Args, usage: &str) -> Output {
    let words: Vec<_> = a.words.iter().map(String::as_str).collect();
    let (method, route, body) = match words.as_slice() {
        ["get", route] => ("GET".to_string(), *route, None),
        ["req", method, route] => (method.to_uppercase(), *route, None),
        ["req", method, route, body] => (method.to_uppercase(), *route, Some(*body)),
        _ => return Err(usage.into()),
    };
    let options = &cfg["capabilities"]["real-api"];
    if options["enabled"] != true {
        return Err("capability real-api is off".into());
    }
    let env = Env::load(options);
    let variable = options["apiBaseUrlEnv"].as_str();
    let base = options["apiBaseUrl"]
        .as_str()
        .map(String::from)
        .or_else(|| env.get(variable?));
    let base = base.ok_or_else(|| {
        format!(
            "no API base URL (capabilities.real-api.apiBaseUrl or env {})",
            variable.unwrap_or("<apiBaseUrlEnv>")
        )
    })?;
    let (key, label) = (a.get("key"), a.get("approved"));
    let writes = !READ_METHODS.contains(&method.as_str());
    if writes {
        if key.is_empty() || label.is_empty() {
            return Err(format!(
                r#"REFUSED {method}: a write needs --key <KEY> --approved "<label approved at G1>""#
            ));
        }
        let state = Ticket::load(key, cfg)?.data;
        if !items(&state["approvedMutations"])
            .iter()
            .any(|m| m == label)
        {
            return Ok((
                REFUSED,
                format!(
                    r#"REFUSED {method} {route}: "{label}" is not in state.approvedMutations of {key}"#
                ),
            ));
        }
    }
    let auth = auth(options, a.get("role"), &env)?;
    let base = url::Url::parse(&format!("{}/", base.trim_end_matches('/')))
        .map_err(|e| format!("API base URL: {e}"))?;
    let url = base
        .join(route.strip_prefix('/').unwrap_or(route))
        .map_err(|e| format!("{route}: {e}"))?;
    if url.origin() != base.origin() {
        return Err(format!("REFUSED {route}: it points to another origin than the API base URL, which must not get the token"));
    }
    let mut headers = vec![("Accept".to_string(), "application/json".to_string())];
    headers.extend(auth);
    if let Some(body) = body {
        serde_json::from_str::<Value>(body).map_err(|_| "body must be JSON")?;
        headers.push(("Content-Type".into(), "application/json".into()));
    }
    let max = match a.get("max") {
        "" => DEFAULT_MAX,
        n => n.parse().map_err(|_| "--max must be a whole number")?,
    };
    let response = http::send(&http::Request {
        method: &method,
        url: url.as_str(),
        headers: &headers,
        body,
    })?;
    let path = url.path();
    let query = url.query().map_or(String::new(), |q| format!("?{q}"));
    let mut lines = vec![format!("HTTP {} {method} {path}{query}", response.status)];
    let fields: Vec<_> = a
        .get("fields")
        .split(',')
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .collect();
    let shown = match serde_json::from_str(&response.body) {
        Ok(data) => {
            serde_json::to_string_pretty(&pick(data, &fields)).map_err(|e| e.to_string())?
        }
        Err(_) => response.body.clone(),
    };
    let shown = redact(&shown);
    let length = shown.chars().count();
    if length > max {
        let cut: String = shown.chars().take(max).collect();
        lines.push(format!(
            "{cut}\n… ({} more chars; --fields or --max)",
            length - max
        ))
    } else if length > 0 {
        lines.push(shown)
    }
    if writes {
        let role = Some(a.get("role")).filter(|r| !r.is_empty());
        let entry = json!({"at": workflow::now(), "method": method, "path": path, "status": response.status, "label": label, "role": role});
        let dir = format!("{}logs", scope::directories(cfg, key)[1]);
        fs::create_dir_all(&dir)
            .and_then(|()| {
                fs::File::options()
                    .create(true)
                    .append(true)
                    .open(format!("{dir}/real-api-writes.jsonl"))
            })
            .and_then(|mut log| writeln!(log, "{entry}"))
            .map_err(|e| {
                format!(
                    "{method} {path} was sent (HTTP {}) but not logged: {e}",
                    response.status
                )
            })?;
        lines.push(format!("WRITE LOGGED {label}: record the created / changed record in state.devRecords (set-state --push)"))
    }
    Ok(((!response.ok()).into(), lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dotenv_values() {
        let env = parse_dotenv(
            "A=1 \nexport B=\"two words\"\r\nC=3 # note\n# D=4\nbad line\nE='x#y'\nF=",
        );
        let want = [
            ("A", "1"),
            ("B", "two words"),
            ("C", "3"),
            ("E", "x#y"),
            ("F", ""),
        ];
        assert_eq!(
            env,
            want.map(|(k, v)| (k.to_string(), v.to_string())).into()
        );
        let env = Env(vec![env, parse_dotenv("A=2\nDT_UNSET_G=7")]);
        assert_eq!(env.get("DT_UNSET_G").as_deref(), Some("7"));
        assert_eq!(env.get("DT_UNSET_H"), None);
    }

    #[test]
    fn tokens_in_a_storage_state() {
        let state = json!({"origins":[{"localStorage":[{"name":"auth","value":"{\"access_token\":\"tok-1\"}"},{"name":"plain","value":"tok-2"},{"name":"text","value":"\"tok-4\""},{"name":"none","value":"{}"}]}],"cookies":[{"name":"sid","value":"tok-3"}]});
        let token = |key: &str| stored_token(&state, key);
        assert_eq!(
            ["auth", "plain", "sid", "text"].map(|k| token(k).unwrap()),
            ["tok-1", "tok-2", "tok-3", "tok-4"]
        );
        assert_eq!((token("none"), token("missing")), (None, None));
    }

    #[test]
    fn fields_of_records() {
        assert_eq!(
            pick(json!([{"a":1,"b":{"c":2},"d":3}]), &["a", "b.c", "b.x.y"]),
            json!([{"a":1,"b.c":2}])
        );
        assert_eq!(
            pick(json!({"data":[{"a":1,"z":0}],"total":1}), &["a"]),
            json!({"data":[{"a":1}],"total":1})
        );
        assert_eq!(
            pick(json!({"items":[{"a":[5,6]}]}), &["a.1"]),
            json!({"items":[{"a.1":6}]})
        );
        assert_eq!(pick(json!({"a":1,"z":0}), &[]), json!({"a":1,"z":0}));
        assert_eq!(pick(json!({"a":1,"z":0}), &["z"]), json!({"z":0}));
    }

    #[test]
    fn secrets_and_signed_urls_are_redacted() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        let text = format!(
            "url https://s3.example.com/f.csv?{} token {jwt} and {jwt}",
            "X".repeat(70)
        );
        assert_eq!(
            redact(&text),
            "url https://s3.example.com/f.csv?… token [redacted] and [redacted]"
        );
    }
}
