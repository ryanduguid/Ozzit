// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Sheet paths, shared-string cells and the size report of `polish_workbook`.
use super::*;

fn book(sheets: &str, rels: &str) -> Parts {
    let mut parts = Parts::new();
    parts.insert(
        BOOK.into(),
        format!(r#"<workbook xmlns="{MAIN_NS}" xmlns:r="{DOC_REL_NS}"><sheets>{sheets}</sheets></workbook>"#)
            .into_bytes(),
    );
    parts.insert(
        "xl/_rels/workbook.xml.rels".into(),
        format!("<Relationships>{rels}</Relationships>").into_bytes(),
    );
    parts
}

#[test]
fn a_relationship_without_a_target_is_a_key_error() {
    let parts = book("", r#"<Relationship Id="rId1"/>"#);
    assert_eq!(sheet_paths(&parts).unwrap_err(), py::repr_str("Target"));
}

#[test]
fn a_repeated_sheet_name_keeps_its_first_place_and_last_target() {
    let parts = book(
        r#"<sheet name="A" r:id="rId1"/><sheet name="B" r:id="rId2"/><sheet name="A" r:id="rId3"/>"#,
        concat!(
            r#"<Relationship Id="rId1" Target="worksheets/sheet1.xml"/>"#,
            r#"<Relationship Id="rId2" Target="worksheets/sheet2.xml"/>"#,
            r#"<Relationship Id="rId3" Target="worksheets/sheet3.xml"/>"#,
        ),
    );
    assert_eq!(
        sheet_paths(&parts).unwrap(),
        [
            ("A".into(), "xl/worksheets/sheet3.xml".into()),
            ("B".into(), "xl/worksheets/sheet2.xml".into()),
        ]
    );
}

#[test]
fn a_shared_string_index_python_cannot_read_is_refused() {
    let cell = |v: &str| format!(r#"<c r="A1" t="s"><v>{v}</v></c>"#);
    assert_eq!(
        set_existing_shared_cell(&cell("7"), "A1", 3).unwrap(),
        (cell("3"), true)
    );
    assert_eq!(
        set_existing_shared_cell(&cell(&"1".repeat(4301)), "A1", 3).unwrap_err(),
        py::int_digits_error(4301)
    );
}

#[test]
fn a_workbook_gone_after_polishing_fails_the_size_report() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.xlsx");
    std::fs::write(&path, b"x").unwrap();
    let output = command_with(&[path.display().to_string()], |p| {
        std::fs::remove_file(p).map_err(|e| e.to_string())?;
        Ok(vec![])
    });
    assert_eq!(output.code, 1);
    assert!(
        output.out[0].starts_with("FAIL: [Errno 2] "),
        "{:?}",
        output.out
    );
}
