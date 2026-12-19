//! The tests that reach a changed file through imports (JS / TS family). An internal import that cannot be resolved may
//! hide a path, so it widens the selection to every test sharing the changed file's first `fallbackDepth` path segments.
use super::tidy;
use crate::{
    config, gate,
    imports::{imports, is_js},
    scope, shell,
    state::items,
    Args, Output, Value,
};
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs,
    path::Path,
    sync::LazyLock,
};

const EXTENSIONS: [&str; 10] = [
    ".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs", ".vue", ".svelte",
];
const SKIP_DIRS: [&str; 6] = ["node_modules", ".git", "dist", "build", ".next", "coverage"];
static ASSET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.(css|scss|sass|less|styl|svg|png|jpe?g|gif|webp|avif|ico|woff2?|ttf|otf|json|md|html)$").unwrap()
});

/// tsconfig.json allows comments and trailing commas, which JSON does not.
fn strip_jsonc(text: &str) -> String {
    let comments = Regex::new(r#"("(?:\\.|[^"\\])*")|//[^\n]*|/\*[\s\S]*?\*/"#).unwrap();
    let text = comments.replace_all(text, |m: &regex::Captures| {
        m.get(1).map_or("", |s| s.as_str()).to_string()
    });
    Regex::new(r",(\s*[}\]])")
        .unwrap()
        .replace_all(&text, "$1")
        .into_owned()
}
/// Join and resolve `.` and `..`, without touching the disk.
fn join(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = vec![];
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}
fn aliases(options: &Value) -> Vec<(String, String)> {
    let mut map: Vec<(String, String)> = vec![];
    for (alias, target) in options["aliases"].as_object().into_iter().flatten() {
        map.extend(target.as_str().map(|t| (alias.clone(), t.into())))
    }
    for file in ["tsconfig.json", "jsconfig.json"] {
        let text = fs::read_to_string(file).unwrap_or_default();
        let config: Value = serde_json::from_str(&strip_jsonc(&text)).unwrap_or(Value::Null);
        let compiler = &config["compilerOptions"];
        let base = compiler["baseUrl"].as_str().unwrap_or(".");
        for (alias, targets) in compiler["paths"].as_object().into_iter().flatten() {
            if let Some(target) = targets[0]
                .as_str()
                .filter(|_| map.iter().all(|(a, _)| a != alias))
            {
                map.push((alias.clone(), join(base, target)))
            }
        }
    }
    map
}
/// "@/*" → "src/*" and "@app" → "src/app" style aliases: the project path, or nothing for a package.
fn apply_alias(specifier: &str, aliases: &[(String, String)]) -> Option<String> {
    aliases.iter().find_map(|(alias, target)| {
        if let Some(prefix) = alias.strip_suffix('*') {
            return Some(target.replacen('*', specifier.strip_prefix(prefix)?, 1));
        }
        let rest = specifier.strip_prefix(alias.as_str())?;
        (rest.is_empty() || rest.starts_with('/')).then(|| format!("{target}{rest}"))
    })
}

#[derive(Debug, PartialEq)]
enum Resolved {
    External,
    Unknown,
    File(String),
}
fn resolve(
    specifier: &str,
    from: &str,
    aliases: &[(String, String)],
    has: impl Fn(&str) -> bool,
) -> Resolved {
    let base = if specifier.starts_with('.') {
        Some(join(
            from.rsplit_once('/').map_or("", |(dir, _)| dir),
            specifier,
        ))
    } else {
        apply_alias(specifier, aliases)
    };
    let Some(base) = base.filter(|_| !ASSET.is_match(specifier)) else {
        return Resolved::External;
    };
    // A TypeScript file imports its neighbour by the compiled name: ./x.js is x.ts.
    let stripped = [".js", ".mjs", ".cjs"]
        .iter()
        .find_map(|e| base.strip_suffix(e))
        .unwrap_or(&base);
    let candidates = [base.clone()]
        .into_iter()
        .chain(EXTENSIONS.iter().map(|e| format!("{stripped}{e}")))
        .chain(EXTENSIONS.iter().map(|e| format!("{base}/index{e}")));
    candidates
        .into_iter()
        .find(|f| has(f))
        .map_or(Resolved::Unknown, Resolved::File)
}

struct Graph {
    imports: HashMap<String, HashSet<String>>,
    tests: Vec<String>,
    uncertain: HashSet<String>,
}
const FALLBACK: &str = "fallback: unresolved import nearby";

/// Each selected test with the reason it was selected.
fn select(changed: &[String], graph: &Graph, depth: usize) -> BTreeMap<String, &'static str> {
    let mut importers: HashMap<&str, Vec<&str>> = HashMap::new();
    for (importer, imported) in &graph.imports {
        for file in imported {
            importers.entry(file).or_default().push(importer)
        }
    }
    let mut impacted: HashSet<&str> = HashSet::new();
    let mut queue: Vec<&str> = changed.iter().map(String::as_str).collect();
    while let Some(file) = queue.pop() {
        if impacted.insert(file) {
            queue.extend(importers.get(file).into_iter().flatten())
        }
    }
    let scope = |file: &str| file.split('/').take(depth).collect::<Vec<_>>().join("/");
    let uncertain: HashSet<_> = graph.uncertain.iter().map(|f| scope(f)).collect();
    let wide: HashSet<_> = changed
        .iter()
        .map(|f| scope(f))
        .filter(|s| uncertain.contains(s))
        .collect();
    let reason = |test: &String| {
        if changed.contains(test) {
            Some("changed test")
        } else if impacted.contains(test.as_str()) {
            Some("imports a changed file")
        } else {
            wide.contains(&scope(test)).then_some(FALLBACK)
        }
    };
    graph
        .tests
        .iter()
        .filter_map(|t| Some((t.clone(), reason(t)?)))
        .collect()
}

fn walk(dir: &Path, out: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // why: the entry's own type, not its target's: a linked folder can lead back to its parent.
        let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        if SKIP_DIRS.contains(&name.as_str()) {
            continue;
        }
        if is_dir {
            walk(&entry.path(), out)
        } else if is_js(&name) {
            out.insert(tidy(&entry.path().to_string_lossy()));
        }
    }
}
fn graph(cfg: &Value, changed: &[String]) -> Result<Graph, String> {
    let options = &cfg["capabilities"]["related-tests"];
    let roots: Vec<_> = match &options["roots"] {
        Value::Null => vec!["src"],
        roots => items(roots).iter().filter_map(Value::as_str).collect(),
    };
    let mut sources = BTreeSet::new();
    roots
        .iter()
        .for_each(|root| walk(Path::new(root), &mut sources));
    let aliases = aliases(options);
    let has = |f: &str| sources.contains(f) || is_js(f) && Path::new(f).is_file();
    let mut found = HashMap::new();
    let mut uncertain = HashSet::new();
    for file in &sources {
        let bytes = fs::read(file).map_err(|e| format!("{file}: {e}"))?;
        let mut resolved = HashSet::new();
        for import in imports(file, &String::from_utf8_lossy(&bytes)) {
            match resolve(&import.value, file, &aliases, has) {
                Resolved::External => {}
                Resolved::Unknown => drop(uncertain.insert(file.clone())),
                Resolved::File(f) => drop(resolved.insert(f)),
            }
        }
        found.insert(file.clone(), resolved);
    }
    let pattern = scope::test_pattern(cfg)?;
    let is_test = |f: &&String| pattern.find(f).is_some() && Path::new(f.as_str()).exists();
    let tests: BTreeSet<_> = sources
        .iter()
        .chain(changed)
        .filter(is_test)
        .cloned()
        .collect();
    Ok(Graph {
        imports: found,
        tests: tests.into_iter().collect(),
        uncertain,
    })
}

pub fn run(cfg: &Value, a: &Args, usage: &str) -> Output {
    if a.words.is_empty() {
        return Err(usage.into());
    }
    let changed: Vec<_> = a.words.iter().map(|f| tidy(f)).collect();
    let depth = cfg["capabilities"]["related-tests"]["fallbackDepth"]
        .as_u64()
        .unwrap_or(2);
    let selected = select(&changed, &graph(cfg, &changed)?, depth as usize);
    let fallback = if selected.values().any(|r| *r == FALLBACK) {
        " (with fallback)"
    } else {
        ""
    };
    let mut lines = vec![format!("RELATED TESTS {}{fallback}", selected.len())];
    lines.extend(
        selected
            .iter()
            .map(|(test, reason)| format!("  {test}: {reason}")),
    );
    if !a.has("run") || selected.is_empty() {
        return Ok((0, lines.join("\n")));
    }
    let command =
        config::command(cfg, "testFiles").ok_or("commands.testFiles is not configured")?;
    let tests: Vec<_> = selected.into_keys().collect();
    shell::check_names(&tests)?;
    println!("{}", lines.join("\n"));
    let ids: Vec<&str> = a
        .get("exclude")
        .split('|')
        .filter(|id| !id.is_empty())
        .collect();
    let exclude_suffix = gate::exclude(cfg, "testExclude", &ids)?;
    let code = shell::inherit(&shell::fill(
        &gate::with_exclude(command, &exclude_suffix),
        &tests,
    )?)?;
    Ok((u8::try_from(code).unwrap_or(1), String::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn aliases_match_whole_segments() {
        let map = pairs(&[("@/*", "src/*"), ("~lib", "src/lib")]);
        let apply = |s: &str| apply_alias(s, &map);
        assert_eq!(apply("@/cart/a").as_deref(), Some("src/cart/a"));
        assert_eq!(apply("~lib/money").as_deref(), Some("src/lib/money"));
        assert_eq!((apply("~library"), apply("@tanstack/query")), (None, None));
    }

    #[test]
    fn imports_resolve_like_a_bundler() {
        let map = pairs(&[("~lib", "src/lib")]);
        let files = ["src/cart/a.ts", "src/lib/index.ts", "src/esm.ts"];
        let at =
            |specifier: &str, from: &str| resolve(specifier, from, &map, |f| files.contains(&f));
        let file = |f: &str| Resolved::File(f.into());
        assert_eq!(at("./a", "src/cart/b.ts"), file("src/cart/a.ts"));
        assert_eq!(at("../lib", "src/cart/b.ts"), file("src/lib/index.ts"));
        assert_eq!(at("~lib", "x.ts"), file("src/lib/index.ts"));
        assert_eq!(at("./esm.js", "src/b.ts"), file("src/esm.ts"));
        assert_eq!(at("./gone", "src/b.ts"), Resolved::Unknown);
        assert_eq!(at("./style.css", "src/b.ts"), Resolved::External);
        assert_eq!(at("react", "src/b.ts"), Resolved::External);
    }

    #[test]
    fn comments_and_trailing_commas_are_stripped_outside_strings() {
        let text = "{\n // x\n \"a\": \"http://x/*y*/\", /* z */ \"b\": [1,],\n}";
        let v: Value = serde_json::from_str(&strip_jsonc(text)).unwrap();
        assert_eq!(v["a"], "http://x/*y*/");
        assert_eq!(v["b"][0], 1);
    }

    #[test]
    fn selection_follows_importers_and_widens_near_unresolved_imports() {
        let set = |files: &[&str]| files.iter().map(|f| f.to_string()).collect::<HashSet<_>>();
        let graph = |uncertain: &[&str]| Graph {
            imports: [
                ("src/a/x.ts", "src/lib/m.ts"),
                ("src/a/x.test.ts", "src/a/x.ts"),
                ("src/lib/m.ts", "src/a/x.ts"),
            ]
            .map(|(a, b)| (a.to_string(), set(&[b])))
            .into(),
            tests: ["src/a/x.test.ts", "src/a/y.test.ts", "src/b/z.test.ts"]
                .map(String::from)
                .to_vec(),
            uncertain: set(uncertain),
        };
        let pick = |changed: &[&str], uncertain: &[&str]| {
            let changed: Vec<_> = changed.iter().map(|f| f.to_string()).collect();
            select(&changed, &graph(uncertain), 2)
                .into_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            pick(&["src/lib/m.ts"], &[]),
            [("src/a/x.test.ts".to_string(), "imports a changed file")]
        );
        assert_eq!(
            pick(&["src/a/x.ts", "src/b/z.test.ts"], &["src/a/broken.ts"])
                .iter()
                .map(|(_, r)| *r)
                .collect::<Vec<_>>(),
            ["imports a changed file", FALLBACK, "changed test"]
        );
    }
}
