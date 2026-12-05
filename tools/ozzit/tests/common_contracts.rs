// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Shared helpers: entity decoding, CSV quoting, part targets and staging failures.
use ozzit::common;

#[test]
fn references_to_disallowed_code_points_decode_to_nothing() {
    for reference in ["&#1;", "&#127;", "&#xFDD0;", "&#xFFFE;", "&#x1FFFF;"] {
        assert_eq!(
            common::unescape(&format!("a{reference}b")).unwrap(),
            "ab",
            "{reference}"
        );
    }
}

#[test]
fn a_doubled_quote_inside_a_quoted_field_is_one_quote() {
    let csv = common::Csv::parse("name\n\"say \"\"hi\"\"\"\n").unwrap();
    assert_eq!(csv.rows, [["say \"hi\""]]);
}

#[test]
fn parent_steps_beyond_the_root_stay_only_on_relative_targets() {
    assert_eq!(
        common::resolve_target("xl/workbook.xml", "../../media/a.png"),
        "../media/a.png"
    );
    assert_eq!(
        common::resolve_target("xl/workbook.xml", "/../a.xml"),
        "a.xml"
    );
}

#[test]
fn staging_in_a_missing_directory_is_refused_naming_the_staging_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing").join("book.xlsx");
    let error = common::stage_bytes(&path, b"x").unwrap_err();
    // tempfile adds the path it tried, so Python's errno form does not apply.
    assert!(
        error.contains("missing") && error.contains(".ozzit-"),
        "{error}"
    );
    assert!(!directory.path().join("missing").exists());
}

#[test]
fn a_missing_source_directory_lists_no_modules() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(common::txt_files(&directory.path().join("src")), Ok(vec![]));
}

#[cfg(unix)]
#[test]
fn an_unlistable_source_directory_is_one_controlled_failure() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let src = directory.path().join("src");
    std::fs::create_dir(&src).unwrap();
    std::fs::set_permissions(&src, std::fs::Permissions::from_mode(0o000)).unwrap();
    // A process that ignores permissions, as root does, can list it anyway.
    let listable = std::fs::read_dir(&src).is_ok();
    let listed = common::txt_files(&src);
    let source = common::display(&src);
    let output = ozzit::sources::verify(&["ozzit.xlsx".into(), source.clone()]);
    std::fs::set_permissions(&src, std::fs::Permissions::from_mode(0o755)).unwrap();
    if listable {
        return;
    }
    let denied = format!("[Errno 13] Permission denied: '{source}'");
    assert_eq!(listed.unwrap_err(), denied);
    assert_eq!(output.code, 1);
    assert_eq!(
        output.out,
        [format!("FAIL: cannot read {source}: {denied}")]
    );
}
