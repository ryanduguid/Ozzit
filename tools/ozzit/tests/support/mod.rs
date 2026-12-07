// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

#![allow(
    dead_code,
    reason = "each integration test crate uses a different part"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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
