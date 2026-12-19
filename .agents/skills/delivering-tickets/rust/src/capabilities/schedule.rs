//! The order to run real-API tests in on a shared environment, and the rules that keep their data valid: unique ids, no
//! cycle, no retry on a write, one consumer per one-shot resource, every reader before its consumer.
use crate::{read_json, scope, state::items, Output, Value};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::Path,
};

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

fn names<'a>(test: &'a Value, field: &str) -> impl Iterator<Item = &'a str> {
    items(&test[field]).iter().filter_map(Value::as_str)
}
fn id(test: &Value) -> &str {
    test["id"].as_str().unwrap_or("")
}
fn reaches(graph: &Graph, from: &str, target: &str) -> bool {
    let mut seen = HashSet::new();
    let mut stack = vec![from];
    while let Some(at) = stack.pop() {
        if at == target {
            return true;
        }
        if seen.insert(at) {
            stack.extend(graph.get(at).into_iter().flatten())
        }
    }
    false
}

fn analyse(tests: &[Value]) -> (Vec<&str>, Vec<String>) {
    let mut problems = vec![];
    let ids: Vec<_> = tests.iter().map(id).collect();
    let known: HashSet<_> = ids.iter().copied().collect();
    if known.len() != ids.len() {
        problems.push("test ids must be unique".into())
    }
    let mut waits: HashMap<&str, usize> = HashMap::new();
    let mut dependents = Graph::new();
    for (i, test) in tests.iter().enumerate() {
        let id = id(test);
        if id.is_empty() {
            problems.push(format!("tests[{i}].id must be a non-empty string"))
        }
        if test["mutates"] == true && test["retries"] != 0 {
            problems.push(format!("{id}: a write needs retries = 0"))
        }
        for dependency in names(test, "dependsOn") {
            if dependency == id {
                problems.push(format!("{id}: cannot depend on itself"))
            } else if !known.contains(dependency) {
                problems.push(format!("{id}: missing dependency {dependency}"))
            } else {
                *waits.entry(id).or_default() += 1;
                dependents.entry(dependency).or_default().push(id)
            }
        }
    }
    let mut seen = HashSet::new();
    let mut order: Vec<_> = ids
        .iter()
        .copied()
        .filter(|id| !waits.contains_key(id) && seen.insert(*id))
        .collect();
    let mut cursor = 0;
    while cursor < order.len() {
        for dependent in dependents.get(order[cursor]).into_iter().flatten().copied() {
            let left = waits.get_mut(dependent).unwrap();
            *left -= 1;
            if *left == 0 {
                order.push(dependent)
            }
        }
        cursor += 1
    }
    if order.len() != known.len() {
        let stuck: Vec<_> = ids
            .iter()
            .copied()
            .filter(|id| waits.get(id).is_some_and(|n| *n > 0))
            .collect();
        problems.push(format!("dependency cycle: {}", stuck.join(", ")))
    }
    let resources: BTreeSet<_> = tests
        .iter()
        .flat_map(|t| names(t, "needs").chain(names(t, "consumes")))
        .collect();
    for resource in resources {
        let uses = |field: &str| -> Vec<&str> {
            let with = tests
                .iter()
                .filter(|t| names(t, field).any(|r| r == resource));
            with.map(id).collect()
        };
        let consumers = uses("consumes");
        if consumers.len() > 1 {
            problems.push(format!(
                "{resource}: consumed by several tests: {}",
                consumers.join(", ")
            ))
        }
        let Some(consumer) = consumers.first() else {
            continue;
        };
        for reader in uses("needs").iter().filter(|r| *r != consumer) {
            if !reaches(&dependents, reader, consumer) {
                problems.push(format!("{resource}: {reader} must run before {consumer} consumes it (add a dependsOn path)"))
            }
        }
    }
    (order, problems)
}

pub fn run(cfg: &Value, key: &str) -> Output {
    let file = format!("{}real-api-schedule.json", scope::directories(cfg, key)[1]);
    let document = read_json(Path::new(&file))?
        .ok_or_else(|| format!("Missing {file} (plan step: test data)"))?;
    let tests = document
        .as_array()
        .or_else(|| document["tests"].as_array())
        .ok_or(r#"real-api-schedule.json must be an array or { "tests": [...] }"#)?;
    let (order, problems) = analyse(tests);
    let mut lines: Vec<_> = problems
        .iter()
        .map(|p| format!("FAIL schedule: {p}"))
        .collect();
    lines.push(if !problems.is_empty() {
        "SCHEDULE RED".into()
    } else if order.is_empty() {
        "SCHEDULE OK: (no real-API tests)".into()
    } else {
        format!("SCHEDULE OK: {}", order.join(" -> "))
    });
    Ok(((!problems.is_empty()).into(), lines.join("\n")))
}
