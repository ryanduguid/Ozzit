// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The planned edits of the sheet-name pass.
use super::*;

#[test]
fn a_demo_sheet_sharing_the_toc_part_keeps_one_plan_with_the_later_edits() {
    let mut parts = Parts::new();
    parts.insert(
        BOOK.into(),
        format!(
            r#"<sheets><sheet name="TOC" r:id="rId1"/><sheet name="{NEW}" r:id="rId2"/></sheets>"#
        )
        .into_bytes(),
    );
    parts.insert(
        "xl/_rels/workbook.xml.rels".into(),
        concat!(
            r#"<Relationship Id="rId1" Target="worksheets/sheet1.xml"/>"#,
            r#"<Relationship Id="rId2" Target="worksheets/sheet1.xml"/>"#,
        )
        .as_bytes()
        .to_vec(),
    );
    let planned = edits(&parts).unwrap();
    assert_eq!(
        planned.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(),
        [
            BOOK,
            "xl/worksheets/sheet1.xml",
            "docProps/app.xml",
            "xl/sharedStrings.xml"
        ]
    );
    assert_eq!(
        planned[1].1,
        [(format!("<v>{OLD}</v>"), format!("<v>{NEW}</v>"), 1)]
    );
}
