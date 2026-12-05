// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Refusals no shipped lease source or committed index reaches.
use super::*;

#[test]
fn a_block_without_a_statement_does_not_declare_its_function() {
    let empty = Function {
        name: "Leaseλ".into(),
        comment: String::new(),
        block: String::new(),
        about: String::new(),
    };
    let refused = build_with(&[empty], &BTreeSet::new(), |_, _| Ok(String::new()));
    assert_eq!(
        refused.err(),
        Some("Leaseλ: source block does not declare it".into())
    );
}

#[test]
fn a_row_longer_than_the_header_is_refused_as_dictreader_does() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("functions.csv");
    std::fs::write(
        &path,
        "function,module,previous_name,signature,description\noz.A,M,,A(),About,extra\n",
    )
    .unwrap();
    let new = Definition {
        name: "oz.Leaseλ".into(),
        comment: String::new(),
        stored: String::new(),
    };
    assert_eq!(
        update_index(&path, &[new]).unwrap_err(),
        "dict contains fields not in fieldnames: None"
    );
}
