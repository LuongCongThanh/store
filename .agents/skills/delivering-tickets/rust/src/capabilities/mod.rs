//! Commands that belong to one optional capability; `capabilities/<name>/CAPABILITY.md` says when each runs.
pub mod api;
pub mod boundaries;
pub mod contract;
pub mod i18n;
pub mod icons;
mod png;
pub mod related;
pub mod sample;
pub mod schedule;
pub mod snapshot;
pub mod typecheck;

use crate::{config, scope, Value};

/// The files a check looks at: the given ones, else every file changed since `since` or the ticket's base.
fn files(cfg: &Value, given: &[String], since: &str) -> Result<Vec<String>, String> {
    if !given.is_empty() {
        return Ok(given.iter().map(|f| tidy(f)).collect());
    }
    if !since.is_empty() {
        return scope::changed(since);
    }
    scope::changed(&ticket_base(cfg).unwrap_or_default())
}
/// Where the ticket started: the merge-base with the base branch, `HEAD` without one, nothing before any commit.
fn ticket_base(cfg: &Value) -> Option<String> {
    let base = config::string(cfg, "/git/baseBranch");
    let merge_base = |r: &str| scope::git(&["merge-base", r, "HEAD"]).ok();
    merge_base(&format!("origin/{base}"))
        .or_else(|| merge_base(base))
        .map(|sha| sha.trim().into())
        .or_else(|| {
            let head = scope::git(&["rev-parse", "--verify", "HEAD"]).ok()?;
            (!head.is_empty()).then(|| "HEAD".into())
        })
}
/// `/` separators, without a leading `./`.
fn tidy(file: &str) -> String {
    let file = file.replace('\\', "/");
    file.strip_prefix("./").unwrap_or(&file).into()
}
/// A path relative to the current folder; unchanged when it is already relative or lies elsewhere.
pub fn relative(file: &str) -> String {
    let inside = || {
        let here = std::env::current_dir().ok()?.canonicalize().ok()?;
        let full = std::path::Path::new(file).canonicalize().ok()?;
        Some(full.strip_prefix(here).ok()?.to_string_lossy().into_owned())
    };
    let absolute = std::path::Path::new(file).is_absolute();
    tidy(
        &absolute
            .then(inside)
            .flatten()
            .unwrap_or_else(|| file.into()),
    )
}
