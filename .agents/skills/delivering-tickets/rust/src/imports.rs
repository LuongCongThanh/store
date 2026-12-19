//! Import specifiers of a source file, read with plain regexes (no parser): JS / TS / Vue / Svelte and Python.
use regex::Regex;
use std::{collections::BTreeMap, sync::LazyLock};

fn all(patterns: &[&str]) -> Vec<Regex> {
    patterns.iter().map(|p| Regex::new(p).unwrap()).collect()
}
static JS_SOURCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.[cm]?[jt]sx?$|\.vue$|\.svelte$").unwrap());
static JS_IMPORTS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    all(&[
        r#"\bimport\s+(?:type\s+)?(?:[\w*{}\s,$]+?\s+from\s+)?['"]([^'"]+)['"]"#,
        r#"\bexport\s+(?:type\s+)?(?:\*|\{[^}]*\})(?:\s+as\s+\w+)?\s+from\s+['"]([^'"]+)['"]"#,
        r#"\brequire\(\s*['"]([^'"]+)['"]\s*\)"#,
        r#"\bimport\(\s*['"]([^'"]+)['"]\s*\)"#,
    ])
});
static PY_IMPORTS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    all(&[
        r"(?m)^\s*from\s+([\w.]+)\s+import\b",
        r"(?m)^\s*import\s+([\w.]+)",
    ])
});
static JS_COMMENTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)/\*[\s\S]*?\*/|(?:^|[^:'"])//.*$"#).unwrap());
static PY_COMMENTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)#.*$").unwrap());

pub struct Import {
    pub value: String,
    pub line: usize,
}

pub fn is_js(file: &str) -> bool {
    JS_SOURCE.is_match(file)
}
pub fn is_source(file: &str) -> bool {
    is_js(file) || file.ends_with(".py")
}
pub fn imports(file: &str, source: &str) -> Vec<Import> {
    let python = file.ends_with(".py");
    if !is_source(file) {
        return vec![];
    }
    let comments = if python { &PY_COMMENTS } else { &JS_COMMENTS };
    // why: commented-out imports are not dependencies; blanking keeps every other offset, so line numbers stay right.
    let text = comments.replace_all(source, |m: &regex::Captures| {
        let blank = |b: u8| if b == b'\n' { '\n' } else { ' ' };
        m[0].bytes().map(blank).collect::<String>()
    });
    let mut found = BTreeMap::new();
    for pattern in if python { &*PY_IMPORTS } else { &*JS_IMPORTS } {
        for m in pattern.captures_iter(&text) {
            let value = m.get(1).unwrap();
            found.entry(value.start()).or_insert_with(|| Import {
                value: value.as_str().into(),
                line: text[..value.start()].matches('\n').count() + 1,
            });
        }
    }
    found.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(file: &str, source: &str) -> Vec<(String, usize)> {
        let list = imports(file, source);
        list.into_iter().map(|i| (i.value, i.line)).collect()
    }

    #[test]
    fn javascript_imports_keep_their_lines() {
        let source = [
            "import React from 'react';",
            "import type { A } from './types';",
            "// import { gone } from '@features/old'; đã bỏ",
            "/* import x from 'y';",
            "*/ export * from '@features/cart/api';",
            "export { b } from './b';",
            "const c = require('c-lib');",
            "const d = await import('./lazy');",
            "import './side-effect.css';",
            "const u = 'https://example.com'; import e from \"./e\";",
        ];
        let want = [
            ("react", 1),
            ("./types", 2),
            ("@features/cart/api", 5),
            ("./b", 6),
            ("c-lib", 7),
            ("./lazy", 8),
            ("./side-effect.css", 9),
            ("./e", 10),
        ];
        assert_eq!(
            read("src/a.tsx", &source.join("\n")),
            want.map(|(v, l)| (v.to_string(), l))
        );
    }

    #[test]
    fn python_imports_and_other_files() {
        let source = "import os\nfrom app.orders import service  # comment\n# import hidden\n";
        assert_eq!(
            read("app/x.py", source),
            [("os".to_string(), 1), ("app.orders".to_string(), 2)]
        );
        assert!(read("README.md", "import x from 'y'").is_empty());
        assert!(is_source("a.vue") && is_source("a.mts") && !is_source("a.css"));
    }
}
