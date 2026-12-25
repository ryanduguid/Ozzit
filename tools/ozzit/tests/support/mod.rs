// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

#![allow(
    dead_code,
    reason = "each integration test crate uses a different part"
)]

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const STRAPLINES: [(&str, &str); 8] = [
    (
        "oz.CountCλ",
        "Count the number of times one or more characters appear in a string",
    ),
    (
        "oz.CountRowsλ",
        "Count the number of numbers in each row of an array",
    ),
    (
        "oz.CountColsλ",
        "Count the number of numbers in each column of an array",
    ),
    (
        "oz.CountARowsλ",
        "Count all non-empty cells in each row of an array",
    ),
    (
        "oz.CountAColsλ",
        "Count all non-empty cells in each column of an array",
    ),
    (
        "oz.IsBetweenEλ",
        "Determine if a value is between a lower and upper limit",
    ),
    (
        "oz.RangeToDAEλ",
        "Convert a static range into a dynamic array",
    ),
    ("oz.FinancialRatios", "Three dozen financial ratios"),
];

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn newline() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

pub fn run_cli<S: AsRef<OsStr>>(
    subcommand: &str,
    args: &[S],
    cwd: &Path,
    env: &[(&str, &str)],
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ozzit"))
        .arg(subcommand)
        .args(args)
        .envs(env.iter().copied())
        .current_dir(cwd)
        .output()
        .expect("failed to run ozzit subprocess")
}

pub fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, path: &Path, result: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in std::fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            assert!(!entry.file_type().unwrap().is_symlink());
            let data = if path.is_dir() {
                visit(root, &path, result);
                None
            } else {
                Some(std::fs::read(&path).unwrap())
            };
            result.insert(path.strip_prefix(root).unwrap().into(), data);
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

pub fn write_columns_csv(
    dest: &Path,
    columns: &[&str],
    overrides: &[(usize, &str)],
    empty: bool,
    bom: bool,
    quoted: bool,
) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../functions.csv");
    let csv = ozzit::common::Csv::read(&source).unwrap();
    let encode = |row: Vec<String>| {
        if quoted {
            row.iter()
                .map(|s| format!("\"{}\"", s.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join(",")
                + "\n"
        } else {
            ozzit::common::csv_row(&row)
        }
    };
    let mut text = if bom {
        "\u{feff}".to_owned()
    } else {
        String::new()
    };
    text += &encode(columns.iter().map(|s| (*s).to_owned()).collect());
    if !empty {
        for row in &csv.rows {
            let mut values = columns
                .iter()
                .map(|field| csv.get(row, field).unwrap_or("extra,\nvalue").to_owned())
                .collect::<Vec<_>>();
            for &(position, value) in overrides {
                values[position] = value.to_owned();
            }
            text += &encode(values);
        }
    }
    std::fs::write(dest, text).unwrap();
}
