// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Golden-figure gate: every number in the snapshotted fixture files must match
//! its SHA-256 digest in `tests/data/golden-figures.snap`, keyed by fixture path
//! and JSON pointer. A deliberate figure change updates the snapshot line for
//! that fixture in the same change.

use ozzit::common;
use ozzit::pyjson::{self, Json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const SNAPSHOT: &str = "tools/ozzit/tests/data/golden-figures.snap";
const FIXTURE_DIRS: [&str; 3] = [
    "docs",
    "tools/tests/fixtures",
    "tools/tests/postbuild/fixtures",
];
const EXTRA_FIXTURES: [&str; 1] = ["tools/compatibility-cases.json"];

fn read_json(root: &Path, rel: &str) -> Json {
    let text = common::read_sig(&root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    pyjson::loads_unique(&text).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn collect_figures(value: &Json, pointer: &str, out: &mut BTreeMap<String, String>) {
    match value {
        Json::Int(_) | Json::Float(_) => {
            out.insert(pointer.to_owned(), pyjson::dumps_compact(value));
        }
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

fn snapshot_line(path: &str, value: &Json) -> String {
    let mut figures = BTreeMap::new();
    collect_figures(value, "", &mut figures);
    let mut hasher = Sha256::new();
    for (pointer, compact) in &figures {
        hasher.update(pointer.as_bytes());
        hasher.update(b"=");
        hasher.update(compact.as_bytes());
        hasher.update(b"\n");
    }
    let hex: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{} {hex}  {path}", figures.len())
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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn current_lines(root: &Path) -> BTreeSet<String> {
    let mut paths: BTreeSet<String> = EXTRA_FIXTURES.iter().map(|p| (*p).to_owned()).collect();
    for dir in FIXTURE_DIRS {
        fixture_files(root, dir, &mut paths);
    }
    paths
        .into_iter()
        .map(|path| snapshot_line(&path, &read_json(root, &path)))
        .collect()
}

#[test]
fn fixture_figures_match_golden_snapshot() {
    let root = root();
    let text = common::read_sig(&root.join(SNAPSHOT)).unwrap_or_else(|e| panic!("{SNAPSHOT}: {e}"));
    let expected: BTreeSet<String> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let actual = current_lines(&root);
    let mut drift: Vec<String> = expected
        .difference(&actual)
        .map(|line| format!("- {line}"))
        .collect();
    drift.extend(actual.difference(&expected).map(|line| format!("+ {line}")));
    assert!(
        drift.is_empty(),
        "fixture figures differ from {SNAPSHOT}; declare each change there in the same \
         change (cargo test --test golden_figures -- --ignored rewrites it):\n{}",
        drift.join("\n")
    );
}

#[test]
fn only_figures_change_a_snapshot_line() {
    let parse = |s: &str| pyjson::loads_unique(s).unwrap();
    let base = snapshot_line("a.json", &parse(r#"{"label":"old","vals":[1,2.5]}"#));
    let relabelled = snapshot_line("a.json", &parse(r#"{"label":"new","vals":[1,2.5]}"#));
    let altered = snapshot_line("a.json", &parse(r#"{"label":"old","vals":[1,2.6]}"#));
    assert_eq!(base, relabelled);
    assert_ne!(base, altered);
    assert!(base.starts_with("2 "));
}

#[test]
#[ignore = "writes tools/ozzit/tests/data/golden-figures.snap"]
fn write_the_golden_figures() {
    let root = root();
    let mut lines: Vec<String> = current_lines(&root).into_iter().collect();
    lines.sort_by(|a, b| {
        a.split_once("  ")
            .map(|x| x.1)
            .cmp(&b.split_once("  ").map(|x| x.1))
    });
    let text = lines.join("\n") + "\n";
    common::write_bytes(&root.join(SNAPSHOT), text.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
}
