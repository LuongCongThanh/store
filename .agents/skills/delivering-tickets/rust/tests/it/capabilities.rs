//! Capability commands. The pure parsers behind them are tested next to their code.
use crate::common::*;
use crate::server::Server;
use serde_json::{json, Value};

fn keyed<'a>(command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    [&[command], &KEY[..], rest].concat()
}
/// A shell command that prints a project file, then exits with `code`.
fn print_and_exit(file: &str, code: u8) -> String {
    if cfg!(windows) {
        format!("type {} & exit {code}", file.replace('/', "\\"))
    } else {
        format!("cat {file}; exit {code}")
    }
}

// --- api-contract

fn openapi(qty: &str, example: u8) -> String {
    pretty(&json!({
        "openapi": "3.0.0",
        "paths": {
            "/orders": {"get": {"responses": {"404": {"description": "x"}, "200": {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/Order"}}}}}}},
            "/orders/{id}": {"get": {"parameters": [{"name": "id", "in": "path"}]}},
            "/users": {"get": {"responses": {"200": {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/User"}}}}}}}
        },
        "components": {"schemas": {
            "Order": {"type": "object", "properties": {"items": {"type": "array", "items": {"$ref": "#/components/schemas/Item"}}}},
            "Item": {"type": "object", "properties": {"qty": {"type": qty, "example": example, "maximum": 1.5, "minimum": 1.0}}},
            "User": {"type": "object"}
        }}
    }))
}
fn contract_project() -> Project {
    Project::new(
        json!({"capabilities": {"api-contract": {"enabled": true, "source": "api.json"}}}),
        &[
            ("api.json", &openapi("integer", 1)),
            (STATE, &state(json!({}))),
        ],
    )
}

#[test]
fn check_contract() {
    let p = contract_project();
    golden(
        "check-contract/needs a pattern",
        &p,
        &keyed("check-contract", &[]),
    );
    golden(
        "check-contract/new",
        &p,
        &keyed("check-contract", &["--pattern", "^/orders"]),
    );
    golden(
        "check-contract/accept",
        &p,
        &keyed("check-contract", &["--pattern", "^/orders", "--accept"]),
    );
    p.write("api.json", openapi("integer", 99));
    golden("check-contract/same", &p, &keyed("check-contract", &[]));
    p.write("api.json", openapi("string", 1));
    golden("check-contract/changed", &p, &keyed("check-contract", &[]));
    golden(
        "check-contract/accept change",
        &p,
        &keyed("check-contract", &["--accept"]),
    );
    golden(
        "check-contract/no path",
        &p,
        &keyed("check-contract", &["--pattern", "^/nothing"]),
    );
    golden(
        "check-contract/missing file",
        &p,
        &keyed("check-contract", &["--source", "missing.json"]),
    );
    p.write("api.yaml", "openapi: 3.0.0");
    golden(
        "check-contract/yaml",
        &p,
        &keyed("check-contract", &["--source", "api.yaml"]),
    );
    golden(
        "check-contract/no state",
        &p,
        &["check-contract", "--key", "PROJ-2"],
    );
    golden("check-contract/usage", &p, &["check-contract"]);
}

#[test]
fn check_contract_reads_swagger_2_and_lists_many_changes() {
    let swagger = |n: usize, kind: &str| {
        let fields: serde_json::Map<String, Value> = (0..n)
            .map(|i| (format!("f{i}"), json!({"type": kind})))
            .collect();
        json!({"swagger":"2.0","paths":{"/a":{"get":{"schema":{"$ref":"#/definitions/A"}}}},"definitions":{"A":{"properties":fields},"B":{}}}).to_string()
    };
    let p = contract_project();
    p.write("api.json", swagger(45, "string"));
    golden(
        "check-contract/swagger accept",
        &p,
        &keyed("check-contract", &["--pattern", "^/a", "--accept"]),
    );
    p.write("api.json", swagger(45, "number"));
    golden(
        "check-contract/many changes",
        &p,
        &keyed("check-contract", &[]),
    );
}

#[test]
fn check_contract_over_http() {
    let p = contract_project();
    let server = Server::start();
    server.route("/docs.json", 200, openapi("integer", 1));
    server.route("/down.json", 503, "busy");
    let url = |path: &str| format!("{}{path}", server.url());
    p.write(
        "delivery.config.json",
        r#"{"capabilities":{"api-contract":{"enabled":true,"headers":{"X-Api-Key":"k1"}}}}"#,
    );
    p.dt(&keyed(
        "check-contract",
        &[
            "--source",
            &url("/docs.json"),
            "--pattern",
            "^/orders",
            "--accept",
        ],
    ))
    .code(0)
    .has("CONTRACT NEW");
    assert_eq!(server.last().header("x-api-key"), Some("k1"));
    assert_eq!(server.last().header("accept"), Some("application/json"));
    p.dt(&keyed("check-contract", &[]))
        .code(0)
        .has("CONTRACT SAME");
    p.dt(&keyed("check-contract", &["--source", &url("/down.json")]))
        .code(2)
        .has(&format!("CONTRACT RED: HTTP 503 for {}", url("/down.json")));
    p.dt(&keyed(
        "check-contract",
        &["--source", "http://127.0.0.1:1/x.json"],
    ))
    .code(2)
    .has("CONTRACT RED: ");
}

// --- boundaries

fn rules() -> Value {
    json!([
        {"name": "feature isolation", "from": "^src/features/(?<f>[^/]+)/", "forbid": ["^@features/(?!$<f>/)"]},
        {"from": "/components/", "except": [r"\.test\.tsx$"], "forbid": ["/api/"]}
    ])
}

#[test]
fn check_boundaries() {
    let p = Project::new(
        json!({"capabilities":{"boundaries":{"enabled":true,"rules":rules()}}}),
        &[("src/features/cart/a.ts", "export const a = 1;\n")],
    );
    p.git(&["switch", "-q", "-c", "feat/PROJ-1-x"]);
    let source = "import { a } from '@features/cart/a';\n/* import z from '@features/z'; */\nimport { b } from '@features/user/b';\nimport { c } from '../api/c.service';\n";
    p.write(
        "src/features/cart/b.ts",
        "import { u } from '@features/user/u';\n",
    );
    p.commit("PROJ-1: b");
    p.write(
        "src/features/cart/ok.ts",
        "import { a } from '@features/cart/a';\n",
    );
    p.write("src/features/cart/components/List.tsx", source);
    p.write("src/features/cart/components/List.test.tsx", source);
    p.write("src/shared/x.ts", source);
    p.write("notes.md", "import x from '@features/user/u'");
    golden("check-boundaries/changed files", &p, &["check-boundaries"]);
    golden(
        "check-boundaries/since",
        &p,
        &["check-boundaries", "--since", "HEAD"],
    );
    golden(
        "check-boundaries/one file",
        &p,
        &["check-boundaries", "src/features/cart/ok.ts", "src/gone.ts"],
    );
    p.write("delivery.config.json", r#"{"capabilities":{"boundaries":{"rules":[{"name":"bad","from":"x","forbid":[]},{"from":"x"}]}}}"#);
    golden("check-boundaries/bad rules", &p, &["check-boundaries"]);
    p.write(
        "delivery.config.json",
        r#"{"capabilities":{"boundaries":{"rules":[{"from":"(","forbid":["x"]}]}}}"#,
    );
    p.dt(&["check-boundaries"])
        .code(1)
        .has("FAIL rule: rules[0]: bad regex (")
        .line("BOUNDARIES RED");
    p.write("delivery.config.json", "{}");
    golden("check-boundaries/no rules", &p, &["check-boundaries"]);
    std::fs::remove_file(p.path("delivery.config.json")).unwrap();
    golden("check-boundaries/no config", &p, &["check-boundaries"]);
}

// --- design-assets

const MOCKUP: &[u8] = include_bytes!("fixtures/mockup.png");

#[test]
fn sample_px() {
    let p = Project::bare(&[("text.png", "nope")]);
    p.write("mockup.png", MOCKUP);
    golden(
        "sample-px/ink",
        &p,
        &[
            "sample-px",
            "mockup.png",
            "1,1,4,4",
            "0,0,2,2",
            "--ink",
            "#292929",
        ],
    );
    golden(
        "sample-px/no ink",
        &p,
        &["sample-px", "mockup.png", "1,1,4,4"],
    );
    golden(
        "sample-px/bad ink",
        &p,
        &["sample-px", "mockup.png", "1,1,1,1", "--ink", "red"],
    );
    golden("sample-px/usage", &p, &["sample-px", "mockup.png"]);
    for (region, message) in [
        ("9,9,1,1", "region 9,9,1,1 is outside the 6x6 image"),
        ("0,0,0,1", "whole numbers"),
        ("1,2", "whole numbers"),
        ("a,b,c,d", "whole numbers"),
    ] {
        p.dt(&["sample-px", "mockup.png", region])
            .code(2)
            .has(message);
    }
    p.dt(&["sample-px", "text.png", "0,0,1,1"])
        .code(2)
        .has("not a PNG file");
    p.dt(&["sample-px", "none.png", "0,0,1,1"]).code(2);
}

#[test]
fn match_icon() {
    let p = Project::bare(&[
        (
            "icons/rotate.svg",
            r#"<svg viewBox="0 0 24 24"><path d="M12 2 L1 1"/><path d="M4 4"/></svg>"#,
        ),
        (
            "icons/sub/half.svg",
            r#"<svg viewBox="0 0 24 24"><path d="M12 2"/><path d="M20 20"/><path d="M1 1"/></svg>"#,
        ),
        (
            "icons/sub/b.svg",
            r#"<svg viewBox="0 0 24 24"><path d="M12 2"/></svg>"#,
        ),
        (
            "icons/a.svg",
            r#"<svg viewBox="0 0 24 24"><path d="M12 2"/></svg>"#,
        ),
        (
            "icons/other.svg",
            r#"<svg viewBox="0 0 24 24"><path d="M3 3"/></svg>"#,
        ),
        ("icons/readme.txt", "M12 2"),
        (
            "design.svg",
            r#"<svg viewBox="0 0 48 48"><path d="M24 4 L30 30"/><path d="M8 8 l1 1"/></svg>"#,
        ),
        (
            "alone.svg",
            r#"<svg width="10" height="10"><path d="M7,9"/></svg>"#,
        ),
        (
            "empty.svg",
            r#"<svg viewBox="0 0 24 24"><path d="m1 1"/></svg>"#,
        ),
    ]);
    golden(
        "match-icon/ranked",
        &p,
        &["match-icon", "design.svg", "--dir", "icons"],
    );
    golden(
        "match-icon/top",
        &p,
        &["match-icon", "design.svg", "--dir", "icons", "--top", "1"],
    );
    golden(
        "match-icon/no match",
        &p,
        &["match-icon", "alone.svg", "--dir", "icons"],
    );
    golden(
        "match-icon/no moveto",
        &p,
        &["match-icon", "empty.svg", "--dir", "icons"],
    );
    golden("match-icon/no folder", &p, &["match-icon", "design.svg"]);
    golden(
        "match-icon/missing folder",
        &p,
        &["match-icon", "design.svg", "--dir", "none"],
    );
    golden("match-icon/usage", &p, &["match-icon"]);
    p.write(
        "delivery.config.json",
        r#"{"capabilities":{"design-assets":{"enabled":true,"iconDir":"icons/sub"}}}"#,
    );
    golden(
        "match-icon/configured folder",
        &p,
        &["match-icon", "design.svg"],
    );
}

// --- doc-source

#[test]
fn save_snapshot() {
    let p = Project::new(
        json!({}),
        &[
            (STATE, &state(json!({"sources":{"ticket":{"version":1}}}))),
            ("tmp/spec.md", "# Spec\r\n\r\nAC1: total   \r\n"),
        ],
    );
    let save = |name: &str, rest: &[&str]| {
        golden(
            &format!("save-snapshot/{name}"),
            &p,
            &keyed("save-snapshot", rest),
        )
    };
    save(
        "new",
        &[
            "--name",
            "spec",
            "--kind",
            "confluence",
            "--from",
            "tmp/spec.md",
            "--version",
            "7",
            "--url",
            "https://wiki/x",
        ],
    );
    save(
        "same",
        &["--name", "spec", "--from", "tmp/spec.md", "--check"],
    );
    p.write(
        "tmp/spec.md",
        "# Spec\n\nAC1: total with VAT\n\nAC1: total with VAT\n",
    );
    save(
        "changed",
        &[
            "--name",
            "spec",
            "--from",
            "tmp/spec.md",
            "--version",
            "8",
            "--check",
        ],
    );
    save(
        "saved again",
        &["--name", "spec", "--from", "tmp/spec.md", "--version", "8"],
    );
    // Respec compares the two versions, so the old text stays.
    let sources = ".delivery/proj-1/sources";
    assert!(p
        .read(&format!("{sources}/spec.md"))
        .contains("AC1: total\n"));
    // Another text under the same version, and a text without a version, replace nothing either.
    p.write("tmp/other.md", "AC1: other\n");
    let other = ["--name", "spec", "--from", "tmp/other.md", "--version", "8"];
    p.dt(&keyed("save-snapshot", &other)).code(0);
    assert!(p.read(&format!("{sources}/spec-8.md")).contains("with VAT"));
    p.dt(&keyed(
        "save-snapshot",
        &["--name", "spec", "--from", "tmp/spec.md", "--version", "8"],
    ))
    .code(0)
    .has("SAVED .delivery/proj-1/sources/spec-8.md");
    save("defaults", &["--name", "design", "--from", "tmp/spec.md"]);
    save("bad name", &["--name", "bad name", "--from", "tmp/spec.md"]);
    save("no file", &["--name", "spec", "--from", "tmp/none.md"]);
    save("usage", &[]);
    golden(
        "save-snapshot/no state",
        &p,
        &[
            "save-snapshot",
            "--key",
            "PROJ-9",
            "--name",
            "spec",
            "--from",
            "tmp/spec.md",
        ],
    );
    p.write(
        "tmp/long.md",
        (0..60).map(|i| format!("line {i}\n")).collect::<String>(),
    );
    save(
        "long change",
        &["--name", "spec", "--from", "tmp/long.md", "--check"],
    );
}

// --- i18n

#[test]
fn check_i18n_keys() {
    let p = Project::new(
        json!({"localePaths": ["lang/en.json", "lang/fr.json"]}),
        &[
            (
                "lang/en.json",
                r#"{"home":{"title":"Home"},"legacy":"Only EN"}"#,
            ),
            ("lang/fr.json", r#"{"home":{"title":"Accueil"}}"#),
        ],
    );
    p.git(&["switch", "-q", "-c", "feat/PROJ-1-cart"]);
    golden("check-i18n-keys/nothing added", &p, &["check-i18n-keys"]);
    p.write("lang/en.json", r#"{"home":{"title":"Home"},"legacy":"Only EN","cart":{"total":"Total","empty":"","count":3,"tags":["x"]}}"#);
    p.write(
        "lang/fr.json",
        r#"{"home":{"title":"Accueil"},"cart":{"empty":"Vide","count":"3","tags":"y"}}"#,
    );
    p.commit("PROJ-1: cart keys");
    golden("check-i18n-keys/problems", &p, &["check-i18n-keys"]);
    golden(
        "check-i18n-keys/since",
        &p,
        &["check-i18n-keys", "--since", "HEAD"],
    );
    p.write("delivery.config.json", r#"{"localePaths":["x.po"],"capabilities":{"i18n":{"enabled":true,"files":["lang/fr.json","lang/new.json"]}}}"#);
    golden("check-i18n-keys/own files", &p, &["check-i18n-keys"]);
    p.write("delivery.config.json", r#"{"localePaths":["lang/en.po"]}"#);
    golden("check-i18n-keys/unsupported", &p, &["check-i18n-keys"]);
    p.write("delivery.config.json", "{}");
    golden("check-i18n-keys/no files", &p, &["check-i18n-keys"]);
    p.write(
        "delivery.config.json",
        r#"{"localePaths":["lang/en.json"]}"#,
    );
    p.write("lang/en.json", "{");
    p.dt(&["check-i18n-keys"])
        .code(2)
        .has("Invalid JSON in lang/en.json");
}

#[test]
fn the_ticket_base_is_the_merge_base_then_head_then_nothing() {
    let locale = [("en.json", r#"{"a":"A"}"#)];
    let p = Project::new(json!({"localePaths":["en.json"]}), &locale);
    let base = p.git(&["rev-parse", "HEAD"]);
    p.git(&["switch", "-q", "-c", "feat/x"]);
    p.write("en.json", r#"{"a":"A","b":"B"}"#);
    p.commit("work");
    let check = |p: &Project| p.dt(&["check-i18n-keys"]).code(0).stdout.clone();
    assert_eq!(
        check(&p),
        format!("I18N OK (1 keys added since {base} · 1 locale files)\n")
    );
    p.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(
        check(&p).starts_with("I18N OK (0 keys added since "),
        "the remote base branch wins"
    );
    p.write(
        "delivery.config.json",
        r#"{"localePaths":["en.json"],"git":{"baseBranch":"develop"}}"#,
    );
    assert!(check(&p).contains("since HEAD"));
    assert!(check(&Project::uncommitted(
        json!({"localePaths":["en.json"]}),
        &locale
    ))
    .contains("1 keys added since nothing"));
}

// --- real-api

const SCHEDULE: &str = ".delivery/proj-1/real-api-schedule.json";

#[test]
fn check_schedule() {
    let p = Project::bare(&[("delivery.config.json", "{}")]);
    for (name, tests) in [
        (
            "ordered",
            json!({"tests":[{"id":"T3","consumes":["run"],"dependsOn":["T2"],"mutates":true,"retries":0},{"id":"T1","needs":["run"]},{"id":"T2","needs":["run"],"dependsOn":["T1"]}]}),
        ),
        (
            "every problem",
            json!([{"id":"A","consumes":["r"],"mutates":true},{"id":"B","consumes":["r"],"dependsOn":["B","Z"],"mutates":true,"retries":0},{"id":"C","needs":["r"]},{"id":"D","dependsOn":["E"]},{"id":"E","dependsOn":["D"]}]),
        ),
        ("empty", json!([])),
        ("not a list", json!({"nope":1})),
    ] {
        p.write(SCHEDULE, tests.to_string());
        golden(
            &format!("check-schedule/{name}"),
            &p,
            &keyed("check-schedule", &[]),
        );
    }
    golden(
        "check-schedule/missing",
        &p,
        &["check-schedule", "--key", "PROJ-2"],
    );
    golden("check-schedule/usage", &p, &["check-schedule"]);
    p.write(SCHEDULE, r#"[{"id":"A"},{"id":"A"},{"dependsOn":["A"]}]"#);
    p.dt(&keyed("check-schedule", &[]))
        .code(1)
        .line("FAIL schedule: test ids must be unique")
        .line("FAIL schedule: tests[2].id must be a non-empty string");
}

fn api_config(over: Value) -> Value {
    let mut options = json!({
        "enabled": true, "apiBaseUrlEnv": "API_BASE", "auth": {"tokenEnv": "API_TOKEN"},
        "roles": {"admin": {"storageState": "auth/admin.json", "storageKey": "accessToken"}}
    });
    merge(&mut options, over);
    json!({"capabilities": {"real-api": options}})
}
fn api_project(server: &Server) -> Project {
    server.route(
        "/api/orders",
        200,
        json!({"data":[{"id":1,"total":5,"owner":{"name":"A"},"token":JWT}]}).to_string(),
    );
    server.route("/api/missing", 404, r#"{"message":"not found"}"#);
    server.route("/api/text", 200, "plain text");
    Project::new(
        api_config(json!({})),
        &[
            (
                STATE,
                &state(json!({"approvedMutations":["create order for demo"]})),
            ),
            (
                ".env.local",
                &format!(
                    "export API_BASE=\"{}/api\"\nAPI_TOKEN=from-file # note",
                    server.url()
                ),
            ),
            (".env", "API_BASE=http://127.0.0.1:1\n"),
            (
                "auth/admin.json",
                r#"{"origins":[{"localStorage":[{"name":"accessToken","value":"{\"accessToken\":\"admin-token\"}"}]}]}"#,
            ),
        ],
    )
}
const TOKEN: [(&str, &str); 1] = [("API_TOKEN", "user-secret")];

#[test]
fn api_reads() {
    let server = Server::start();
    let p = api_project(&server);
    let read = |name: &str, rest: &[&str]| {
        golden_env(
            &format!("api/{name}"),
            &p,
            &[&["api", "get"], rest].concat(),
            &TOKEN,
            "",
        )
    };
    read(
        "fields",
        &["/orders?page=1", "--fields", "id,owner.name,none"],
    );
    assert_eq!(server.last().target, "/api/orders?page=1");
    assert_eq!(
        server.last().header("authorization"),
        Some("Bearer user-secret")
    );
    read("redacted", &["orders"]);
    read("cut", &["orders", "--max", "10"]);
    read("not found", &["missing"]);
    read("text", &["text"]);
    read("role", &["orders", "--role", "admin", "--fields", "id"]);
    assert_eq!(
        server.last().header("authorization"),
        Some("Bearer admin-token")
    );
    read("unknown role", &["orders", "--role", "viewer"]);
    p.dt(&["api", "get", "orders"]).code(0);
    assert_eq!(
        server.last().header("authorization"),
        Some("Bearer from-file"),
        ".env.local fills what the environment leaves out"
    );
    p.dt_env(&["api", "req", "head", "orders"], &TOKEN)
        .code(0)
        .has("HTTP 200 HEAD /api/orders");
    assert_eq!(server.last().method, "HEAD");
}

#[test]
fn api_refuses_bad_setups_without_a_request() {
    let server = Server::start();
    let p = api_project(&server);
    golden_env("api/no command", &p, &["api", "list"], &TOKEN, "");
    golden_env("api/no path", &p, &["api", "get"], &TOKEN, "");
    p.write(".env.local", "API_BASE=http://127.0.0.1:1");
    golden("api/no token", &p, &["api", "get", "x"]);
    p.write(
        "delivery.config.json",
        pretty(&json!({"capabilities":{"real-api":{"enabled":true}}})),
    );
    golden("api/no base url", &p, &["api", "get", "x"]);
    p.write("delivery.config.json", "{}");
    golden("api/off", &p, &["api", "get", "x"]);
    assert_eq!(server.count(), 0);
}

#[test]
fn api_writes_only_what_g1_approved() {
    let server = Server::start();
    let p = api_project(&server);
    let write = |name: &str, rest: &[&str]| {
        golden_env(
            &format!("api/{name}"),
            &p,
            &[&["api", "req"], rest].concat(),
            &TOKEN,
            "",
        )
    };
    write(
        "not approved",
        &[
            "POST",
            "orders",
            r#"{"total":10.17}"#,
            "--key",
            "PROJ-1",
            "--approved",
            "delete everything",
        ],
    );
    write("no label", &["DELETE", "orders/1"]);
    write(
        "bad body",
        &[
            "POST",
            "orders",
            "not json",
            "--key",
            "PROJ-1",
            "--approved",
            "create order for demo",
        ],
    );
    assert_eq!(server.count(), 0);
    server.route("/api/orders", 201, r#"{"id":"ORD-9"}"#);
    write(
        "approved",
        &[
            "post",
            "orders",
            r#"{"total":10.17}"#,
            "--key",
            "PROJ-1",
            "--approved",
            "create order for demo",
        ],
    );
    let seen = server.last();
    assert_eq!(
        (seen.method.as_str(), seen.body.as_str()),
        ("POST", r#"{"total":10.17}"#)
    );
    assert_eq!(seen.header("content-type"), Some("application/json"));
    let tricky = "{\"note\":\"a \\\"b\\\" \\\\ c\",\n\"dấu\":\"tiếng Việt\"}";
    p.dt_env(
        &[
            "api",
            "req",
            "PUT",
            "orders",
            tricky,
            "--key",
            "PROJ-1",
            "--approved",
            "create order for demo",
        ],
        &TOKEN,
    )
    .code(0);
    assert_eq!(server.last().body, tricky);
    assert_eq!(
        p.read(".delivery/proj-1/logs/real-api-writes.jsonl")
            .lines()
            .count(),
        2
    );
}

/// The retired client resolved `//host/x` and full URLs against the base, which sent the token to that host.
#[test]
fn api_never_sends_the_token_to_another_origin() {
    let server = Server::start();
    let p = api_project(&server);
    let other = Server::start();
    other.route("/api/orders", 200, "{}");
    for route in [
        format!("{}/api/orders", other.url()),
        format!("/{}/api/orders", other.url().trim_start_matches("http:")),
    ] {
        p.dt_env(&["api", "get", &route], &TOKEN)
            .code(2)
            .has("another origin");
    }
    server.redirect("/api/moved", &format!("{}/api/orders", other.url()));
    p.dt_env(&["api", "get", "moved"], &TOKEN);
    assert!(other
        .seen()
        .iter()
        .all(|r| r.header("authorization").is_none()));
    let key = [("API_TOKEN", "user-secret\r\nX-Evil: 1")];
    p.dt_env(&["api", "get", "orders"], &key)
        .code(2)
        .lacks("user-secret");
    p.write(
        "delivery.config.json",
        pretty(&api_config(
            json!({"auth":{"tokenEnv":"API_TOKEN","header":"X-Key","scheme":""}}),
        )),
    );
    server.route("/api/orders", 200, "{}");
    p.dt_env(&["api", "get", "orders"], &TOKEN).code(0);
    assert_eq!(server.last().header("x-key"), Some("user-secret"));
    let before = other.count();
    p.dt_env(&["api", "get", "moved"], &TOKEN);
    assert_eq!(
        other.count(),
        before,
        "a custom token header is not stripped by curl, so the redirect is not followed"
    );
}

// --- related-tests

fn related_project() -> Project {
    Project::new(
        json!({"commands":{"testFiles":"echo RAN {files}"},"capabilities":{"related-tests":{"enabled":true,"aliases":{"~lib":"src/lib"}}}}),
        &[
            ("tsconfig.json", "{\n  // paths\n  \"compilerOptions\": { \"baseUrl\": \".\", \"paths\": { \"@/*\": [\"src/*\"], }, /* x */ }\n}\n"),
            ("src/lib/money.ts", "export const round = (n: number) => n;\n"),
            ("src/lib/index.ts", "export * from './money';\n"),
            ("src/cart/total.ts", "import { round } from '../lib/money';\nimport './style.css';\nimport React from 'react';\n"),
            ("src/cart/total.test.ts", "import { total } from './total.js';\n"),
            ("src/cart/extra.test.ts", "import { it } from 'vitest';\n"),
            ("src/cart/broken.ts", "import { x } from './missing';\n"),
            ("src/other/x.test.ts", "import { round } from '@/lib/money';\n"),
            ("src/other/y.test.ts", "import { round } from '~lib';\n"),
            ("src/other/z.test.ts", "// import { round } from '~lib';\n"),
            ("src/node_modules/n.test.ts", "import '../lib/money';\n"),
        ],
    )
}

#[test]
fn related_tests() {
    let p = related_project();
    golden(
        "related-tests/imports",
        &p,
        &["related-tests", "src/lib/money.ts"],
    );
    golden(
        "related-tests/fallback",
        &p,
        &["related-tests", "./src/cart/total.ts"],
    );
    golden(
        "related-tests/changed test",
        &p,
        &["related-tests", "src/other/z.test.ts"],
    );
    golden(
        "related-tests/nothing",
        &p,
        &["related-tests", "--run", "README.md"],
    );
    golden("related-tests/usage", &p, &["related-tests"]);
    let quote = if cfg!(windows) { "\"" } else { "" };
    let ran = ["src/cart/extra.test.ts", "src/cart/total.test.ts"]
        .map(|f| format!("{quote}{f}{quote}"))
        .join(" ");
    p.dt(&["related-tests", "--run", "src/cart/total.ts"])
        .code(0)
        .line("RELATED TESTS 2 (with fallback)")
        .line(&format!("RAN {ran}"));
    p.write("delivery.config.json", r#"{"commands":{"testFiles":"exit 5"},"capabilities":{"related-tests":{"fallbackDepth":1}}}"#);
    p.dt(&["related-tests", "--run", "src/cart/total.ts"])
        .code(5);
    p.write(
        "delivery.config.json",
        r#"{"capabilities":{"related-tests":{"roots":["src/other"]}}}"#,
    );
    golden(
        "related-tests/roots",
        &p,
        &["related-tests", "src/lib/money.ts"],
    );
    p.dt(&["related-tests", "--run", "src/lib/money.ts"])
        .code(2)
        .has("commands.testFiles is not configured");
}

// --- scoped-typecheck

#[test]
fn scoped_typecheck() {
    let p = Project::new(
        json!({"commands":{"typecheck":print_and_exit("tools/out.txt", 2)}}),
        &[("tools/out.txt", "src/a.ts(3,5): error TS2322: Type x\nsrc/old.ts(1,1): error TS1: y\napp/m.py:4: error: z\nerror: something went wrong\nFound 3 errors in 3 files.\n"), ("src/a.ts", "x")],
    );
    golden(
        "scoped-typecheck/ticket error",
        &p,
        &["scoped-typecheck", "src/a.ts"],
    );
    golden(
        "scoped-typecheck/elsewhere only",
        &p,
        &["scoped-typecheck", "src/z.ts"],
    );
    golden(
        "scoped-typecheck/crash",
        &p,
        &[
            "scoped-typecheck",
            "src/a.ts",
            "--command",
            "echo cannot read tsconfig&& exit 2",
        ],
    );
    golden(
        "scoped-typecheck/clean",
        &p,
        &["scoped-typecheck", "src/a.ts", "--command", "echo all good"],
    );
    p.write("src/a.ts", "changed");
    golden("scoped-typecheck/changed files", &p, &["scoped-typecheck"]);
    p.write("delivery.config.json", r#"{"commands":{"typecheck":"exit 9"},"capabilities":{"scoped-typecheck":{"enabled":true,"command":"echo own"}}}"#);
    golden(
        "scoped-typecheck/own command",
        &p,
        &["scoped-typecheck", "src/a.ts"],
    );
    p.write("delivery.config.json", "{}");
    golden(
        "scoped-typecheck/no command",
        &p,
        &["scoped-typecheck", "src/a.ts"],
    );
    std::fs::remove_file(p.path("delivery.config.json")).unwrap();
    golden("scoped-typecheck/no config", &p, &["scoped-typecheck"]);
}

#[test]
fn an_api_write_that_cannot_be_logged_says_it_was_sent() {
    let server = Server::start();
    let p = api_project(&server);
    p.write(STATE, state(json!({"approvedMutations":["create order"]})));
    p.write(".delivery/proj-1/logs", "a file where the folder belongs");
    let write = ["req", "POST", "orders", "{}", "--approved", "create order"];
    p.dt_env(&[&["api"], &write[..], &KEY].concat(), &TOKEN)
        .code(2)
        .has("POST /api/orders was sent (HTTP ")
        .has("but not logged");
    assert_eq!(server.count(), 1);
}
