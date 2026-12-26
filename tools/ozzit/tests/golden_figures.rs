// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Golden-figure gate: every number in the snapshotted fixture files must
//! match `tests/data/golden-figures.json`, keyed by fixture path and JSON
//! pointer. A deliberate figure change updates the snapshot in the same change.

use ozzit::common;
use ozzit::pyjson::{self, Json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const SNAPSHOT: &str = "tools/ozzit/tests/data/golden-figures.json";
const FIXTURE_DIRS: [&str; 3] = [
    "docs",
    "tools/tests/fixtures",
    "tools/tests/postbuild/fixtures",
];

type Figures = Vec<(String, Json)>;

fn read_json(root: &Path, rel: &str) -> Json {
    let text = common::read_sig(&root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    pyjson::loads_unique(&text).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn collect_figures(value: &Json, pointer: &str, out: &mut Figures) {
    match value {
        Json::Int(_) | Json::Float(_) => out.push((pointer.to_owned(), value.clone())),
        Json::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                collect_figures(item, &format!("{pointer}/{index}"), out);
            }
        }
        Json::Object(pairs) => {
            for (key, item) in pairs {
                let key = key.replace('~', "~0").replace('/', "~1");
                collect_figures(item, &format!("{pointer}/{key}"), out);
            }
        }
        Json::Null | Json::Bool(_) | Json::Str(_) => {}
    }
}

fn fixture_files(root: &Path, dir: &str, out: &mut BTreeSet<String>) {
    let entries = fs::read_dir(root.join(dir)).unwrap_or_else(|e| panic!("{dir}: {e}"));
    for entry in entries.map(Result::unwrap) {
        let rel = format!("{dir}/{}", entry.file_name().to_string_lossy());
        if entry.file_type().unwrap().is_dir() {
            fixture_files(root, &rel, out);
        } else if rel.ends_with(".json") {
            out.insert(rel);
        }
    }
}

fn figure_lines(files: &BTreeMap<String, Figures>) -> BTreeSet<String> {
    files
        .iter()
        .flat_map(|(path, figures)| {
            figures.iter().map(move |(pointer, value)| {
                format!("{path}:{pointer} = {}", pyjson::dumps_compact(value))
            })
        })
        .collect()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn snapshot_figures(root: &Path) -> BTreeMap<String, Figures> {
    let Json::Object(files) = read_json(root, SNAPSHOT) else {
        panic!("{SNAPSHOT}: root must be a JSON object");
    };
    files
        .into_iter()
        .map(|(path, figures)| match figures {
            Json::Object(pairs) => (path, pairs),
            _ => panic!("{SNAPSHOT}: {path} must map to a JSON object"),
        })
        .collect()
}

/// Figures of the snapshot's files that still exist and of every discovered fixture.
fn current_figures(root: &Path, declared: &BTreeMap<String, Figures>) -> BTreeMap<String, Figures> {
    let mut paths: BTreeSet<String> = declared
        .keys()
        .filter(|path| root.join(path).is_file())
        .cloned()
        .collect();
    for dir in FIXTURE_DIRS {
        fixture_files(root, dir, &mut paths);
    }
    paths
        .into_iter()
        .map(|path| {
            let mut figures = Figures::new();
            collect_figures(&read_json(root, &path), "", &mut figures);
            (path, figures)
        })
        .collect()
}

#[test]
fn fixture_figures_match_golden_snapshot() {
    let root = root();
    let expected = snapshot_figures(&root);
    let actual = current_figures(&root, &expected);
    let (want, got) = (figure_lines(&expected), figure_lines(&actual));
    let mut drift: Vec<String> = want
        .difference(&got)
        .map(|line| format!("- {line}"))
        .collect();
    drift.extend(got.difference(&want).map(|line| format!("+ {line}")));
    let undeclared = actual.keys().filter(|path| !expected.contains_key(*path));
    drift.extend(undeclared.map(|path| format!("+ {path}: undeclared fixture file")));
    assert!(
        drift.is_empty(),
        "fixture figures differ from {SNAPSHOT}; declare each change there in the same \
         change (cargo test --test golden_figures -- --ignored rewrites it):\n{}",
        drift.join("\n")
    );
}

#[test]
#[ignore = "writes tools/ozzit/tests/data/golden-figures.json"]
fn write_the_golden_figures() {
    let root = root();
    let files = current_figures(&root, &snapshot_figures(&root))
        .into_iter()
        .map(|(path, figures)| (path, Json::Object(figures)))
        .collect();
    let text = pyjson::dumps(&Json::Object(files), true) + "\n";
    common::write_bytes(&root.join(SNAPSHOT), text.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
}
