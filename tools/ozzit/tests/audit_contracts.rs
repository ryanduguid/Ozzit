// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `ozzit audit` reports hard-coded numbers inside formula runs, external links
//! whose target is missing, hidden names and sheets, unused names, buried checks,
//! rows a SUM total leaves out and circular references, without writing.
use ozzit::archive::{Parts, deterministic_bytes};
use std::path::Path;
use std::process::Command;

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const LINK_PATH: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath";
const PATH_MISSING: &str =
    "http://schemas.microsoft.com/office/2006/relationships/xlExternalLinkPath/xlPathMissing";

struct Book {
    sheets: Vec<(&'static str, &'static str, String)>,
    names: String,
    calc: String,
    links: Vec<(&'static str, String)>,
    /// (sheet index, table name, range).
    tables: Vec<(usize, &'static str, &'static str)>,
}

impl Book {
    fn new() -> Self {
        Self {
            sheets: vec![],
            names: String::new(),
            calc: String::new(),
            links: vec![],
            tables: vec![],
        }
    }
    /// A sheet: its name, its `state` attribute (empty for visible) and its rows.
    fn sheet(mut self, name: &'static str, state: &'static str, rows: &str) -> Self {
        self.sheets.push((name, state, rows.to_owned()));
        self
    }
    fn names(mut self, names: &str) -> Self {
        self.names = names.to_owned();
        self
    }
    fn calc(mut self, calc: &str) -> Self {
        self.calc = calc.to_owned();
        self
    }
    /// An external link part with one relationship of `kind` to `target`.
    fn link(mut self, kind: &'static str, target: &str) -> Self {
        self.links.push((kind, target.to_owned()));
        self
    }
    /// A table on the sheet at `sheet` (from 0) over `range`.
    fn table(mut self, sheet: usize, name: &'static str, range: &'static str) -> Self {
        self.tables.push((sheet, name, range));
        self
    }
    fn parts(&self) -> Parts {
        let mut parts = Parts::new();
        let mut sheets = String::new();
        let mut rels = String::new();
        for (i, (name, state, rows)) in self.sheets.iter().enumerate() {
            let n = i + 1;
            let state = if state.is_empty() {
                String::new()
            } else {
                format!(" state=\"{state}\"")
            };
            sheets.push_str(&format!(
                "<sheet name=\"{name}\" sheetId=\"{n}\"{state} r:id=\"rId{n}\"/>"
            ));
            rels.push_str(&format!(
                "<Relationship Id=\"rId{n}\" Type=\"{REL}/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>"
            ));
            parts.insert(
                format!("xl/worksheets/sheet{n}.xml"),
                format!("<worksheet xmlns=\"{MAIN}\"><sheetData>{rows}</sheetData></worksheet>")
                    .into_bytes(),
            );
        }
        self.table_parts(&mut parts);
        let external = self.link_parts(&mut parts, &mut rels);
        let names = if self.names.is_empty() {
            String::new()
        } else {
            format!("<definedNames>{}</definedNames>", self.names)
        };
        parts.insert(
            "xl/workbook.xml".into(),
            format!("<workbook xmlns=\"{MAIN}\" xmlns:r=\"{REL}\"><sheets>{sheets}</sheets>{external}{names}{}</workbook>", self.calc)
                .into_bytes(),
        );
        parts.insert(
            "xl/_rels/workbook.xml.rels".into(),
            format!("<Relationships xmlns=\"{PKG}\">{rels}</Relationships>").into_bytes(),
        );
        parts
    }
    /// Each table's part and its sheet's relationship to it.
    fn table_parts(&self, parts: &mut Parts) {
        for (i, (sheet, name, range)) in self.tables.iter().enumerate() {
            let n = i + 1;
            parts.insert(
                format!("xl/tables/table{n}.xml"),
                format!("<table xmlns=\"{MAIN}\" id=\"{n}\" name=\"{name}\" displayName=\"{name}\" ref=\"{range}\"/>")
                    .into_bytes(),
            );
            let rels = format!("xl/worksheets/_rels/sheet{}.xml.rels", sheet + 1);
            let mut body = parts
                .get(&rels)
                .map(|b| String::from_utf8(b.clone()).unwrap())
                .unwrap_or_else(|| format!("<Relationships xmlns=\"{PKG}\"></Relationships>"));
            body = body.replace(
                "</Relationships>",
                &format!("<Relationship Id=\"rT{n}\" Type=\"{REL}/table\" Target=\"../tables/table{n}.xml\"/></Relationships>"),
            );
            parts.insert(rels, body.into_bytes());
        }
    }
    /// The external link parts, their workbook relationships and the
    /// `externalReferences` element.
    fn link_parts(&self, parts: &mut Parts, rels: &mut String) -> String {
        let mut external = String::new();
        for (i, (kind, target)) in self.links.iter().enumerate() {
            let n = i + 1;
            external.push_str(&format!("<externalReference r:id=\"rIdX{n}\"/>"));
            rels.push_str(&format!(
                "<Relationship Id=\"rIdX{n}\" Type=\"{REL}/externalLink\" Target=\"externalLinks/externalLink{n}.xml\"/>"
            ));
            parts.insert(
                format!("xl/externalLinks/externalLink{n}.xml"),
                format!("<externalLink xmlns=\"{MAIN}\" xmlns:r=\"{REL}\"><externalBook r:id=\"rId1\"/></externalLink>")
                    .into_bytes(),
            );
            parts.insert(
                format!("xl/externalLinks/_rels/externalLink{n}.xml.rels"),
                format!("<Relationships xmlns=\"{PKG}\"><Relationship Id=\"rId1\" Type=\"{kind}\" Target=\"{target}\" TargetMode=\"External\"/></Relationships>")
                    .into_bytes(),
            );
        }
        if external.is_empty() {
            external
        } else {
            format!("<externalReferences>{external}</externalReferences>")
        }
    }
    fn write(&self, dir: &Path) -> std::path::PathBuf {
        let path = dir.join("book.xlsx");
        std::fs::write(&path, deterministic_bytes(&self.parts()).unwrap()).unwrap();
        path
    }
    fn audited(&self) -> (i32, String) {
        let dir = tempfile::tempdir().unwrap();
        self.write(dir.path());
        audit(&["book.xlsx"], dir.path())
    }
}

fn audit(args: &[&str], dir: &Path) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ozzit"))
        .arg("audit")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let text =
        String::from_utf8(output.stdout).unwrap() + &String::from_utf8(output.stderr).unwrap();
    (output.status.code().unwrap(), text.replace("\r\n", "\n"))
}

fn findings(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  - "))
        .collect()
}

const CLEAN_ROW: &str = r#"<row r="2"><c r="A2"><v>1</v></c><c r="B2"><f>A2*2</f><v>2</v></c><c r="C2"><f>B2*2</f><v>4</v></c><c r="D2"><f>C2*2</f><v>8</v></c></row>"#;

#[test]
fn a_workbook_without_findings_passes() {
    let (code, text) = Book::new().sheet("Model", "", CLEAN_ROW).audited();
    assert_eq!((code, text.as_str()), (0, "OK: book.xlsx, no findings\n"));
}

#[test]
fn the_shipped_workbooks_pass_the_audit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for book in [
        "ozzit.xlsx",
        "templates/13-week-cash-flow-forecast.xlsx",
        "templates/practice-calculators.xlsx",
        "templates/retention-reconciliation.xlsx",
    ] {
        let (code, text) = audit(&[book], &root);
        assert_eq!(code, 0, "{text}");
    }
}

#[test]
fn a_number_between_formulas_of_one_pattern_in_a_row_is_reported() {
    let rows = r#"<row r="2"><c r="A2"><v>1</v></c><c r="B2"><f>A2*2</f><v>2</v></c><c r="C2"><v>5</v></c><c r="D2"><f>C2*2</f><v>10</v></c></row>"#;
    let (code, text) = Book::new().sheet("Model", "", rows).audited();
    assert_eq!(code, 1, "{text}");
    assert!(
        text.starts_with("FOUND: 1 finding(s) in book.xlsx\n"),
        "{text}"
    );
    assert_eq!(
        findings(&text),
        ["hard-coded number: Model!C2 holds 5 between B2 and D2, formulas of one pattern"]
    );
}

#[test]
fn a_number_inside_a_shared_formula_column_is_reported() {
    let rows = r#"<row r="2"><c r="B2"><f t="shared" ref="B2:B5" si="0">A2+1</f><v>1</v></c></row><row r="3"><c r="B3"><f t="shared" si="0"/><v>1</v></c></row><row r="4"><c r="B4" t="n"><v>7</v></c></row><row r="5"><c r="B5"><f t="shared" si="0"/><v>1</v></c></row>"#;
    let (code, text) = Book::new().sheet("Cash flow", "", rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        ["hard-coded number: 'Cash flow'!B4 holds 7 between B3 and B5, formulas of one pattern"]
    );
}

#[test]
fn absolute_references_keep_their_row_and_column() {
    // B2 and D2 read the same absolute input; C2 overrides it.
    let rows = r#"<row r="2"><c r="B2"><f>$A$1*B1</f><v>0</v></c><c r="C2"><v>3</v></c><c r="D2"><f>$A$1*D1</f><v>0</v></c></row>"#;
    let (_, text) = Book::new().sheet("Model", "", rows).audited();
    assert_eq!(findings(&text).len(), 1, "{text}");
}

#[test]
fn whole_column_and_row_references_compare_by_position() {
    let rows = concat!(
        r#"<row r="2"><c r="B2"><f>SUM(A:A)</f><v>0</v></c><c r="C2"><v>4</v></c><c r="D2"><f>SUM(C:C)</f><v>0</v></c></row>"#,
        r#"<row r="3"><c r="F3"><f>SUM(2:2)</f><v>0</v></c></row>"#,
        r#"<row r="4"><c r="F4"><v>6</v></c></row>"#,
        r#"<row r="5"><c r="F5"><f>SUM(4:4)</f><v>0</v></c></row>"#,
    );
    let (code, text) = Book::new().sheet("Model", "", rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "hard-coded number: Model!C2 holds 4 between B2 and D2, formulas of one pattern",
            "hard-coded number: Model!F4 holds 6 between F3 and F5, formulas of one pattern",
        ]
    );
}

#[test]
fn numbers_beside_unlike_formulas_text_or_function_names_are_not_reported() {
    let rows = concat!(
        // Unlike patterns either side.
        r#"<row r="2"><c r="B2"><f>A2*2</f><v>0</v></c><c r="C2"><v>5</v></c><c r="D2"><f>SUM(A1:A3)</f><v>0</v></c></row>"#,
        // Text, a Boolean and an error between like formulas.
        r#"<row r="3"><c r="B3"><f>A3*2</f><v>0</v></c><c r="C3" t="s"><v>0</v></c><c r="D3"><f>C3*2</f><v>0</v></c></row>"#,
        r#"<row r="4"><c r="B4"><f>A4*2</f><v>0</v></c><c r="C4" t="b"><v>1</v></c><c r="D4"><f>C4*2</f><v>0</v></c></row>"#,
        // LOG10 is a function, not cell LOG10, so these two patterns differ.
        r#"<row r="5"><c r="B5"><f>LOG10(A5)</f><v>0</v></c><c r="C5"><v>9</v></c><c r="D5"><f>LOG10(A5)</f><v>0</v></c></row>"#,
        // A reference inside a string literal or a quoted sheet name is text.
        r#"<row r="6"><c r="B6"><f>"A6"&amp;'Q1 A6'!A6</f><v>0</v></c><c r="C6"><v>9</v></c><c r="D6"><f>"A6"&amp;'Q1 A6'!C6</f><v>0</v></c></row>"#,
    );
    let (code, text) = Book::new().sheet("Model", "", rows).audited();
    assert_eq!(
        (code, findings(&text)),
        (
            1,
            vec!["hard-coded number: Model!C6 holds 9 between B6 and D6, formulas of one pattern"]
        ),
        "{text}"
    );
}

#[test]
fn external_links_report_a_missing_or_unchecked_target() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Present.xlsx"), b"").unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub/In%20Sub.xlsx"), b"").unwrap();
    let present = dir.path().join("Present.xlsx");
    let present = present.display().to_string().replace('\\', "/");
    let absolute = format!(
        "file://{}{present}",
        if present.starts_with('/') { "" } else { "/" }
    );
    Book::new()
        .sheet("Model", "", CLEAN_ROW)
        .link(LINK_PATH, "Present.xlsx")
        .link(LINK_PATH, &absolute)
        .link(LINK_PATH, "Gone.xlsx")
        .link(LINK_PATH, "sub/In%2520Sub.xlsx")
        .link(PATH_MISSING, "Present.xlsx")
        .link(LINK_PATH, "https://example.invalid/Book.xlsx")
        .write(dir.path());
    let (code, text) = audit(&["book.xlsx"], dir.path());
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "external link: xl/externalLinks/externalLink3.xml targets Gone.xlsx, which does not exist",
            "external link: xl/externalLinks/externalLink5.xml targets Present.xlsx, which Excel marked missing",
            "external link: xl/externalLinks/externalLink6.xml targets https://example.invalid/Book.xlsx, a remote file not checked",
        ]
    );
}

#[test]
fn mac_volume_paths_are_checked_as_mac_paths() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("On Mac.xlsx"), b"").unwrap();
    // The file's own path in volume-colon form, read from the startup disk.
    let present = dir.path().join("On Mac.xlsx").display().to_string();
    let present = present
        .split_once(':')
        .map_or(present.as_str(), |(_, rest)| rest)
        .replace(['/', '\\'], ":");
    let present = format!("Macintosh%20HD{present}");
    Book::new()
        .sheet("Model", "", CLEAN_ROW)
        .link(LINK_PATH, &present)
        .link(LINK_PATH, "Macintosh%20HD:Users:nobody-ozzit:Gone.xlsx")
        .link(LINK_PATH, "file:///Data:Gone.xlsx")
        .write(dir.path());
    let (code, text) = audit(&["book.xlsx"], dir.path());
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "external link: xl/externalLinks/externalLink2.xml targets Macintosh%20HD:Users:nobody-ozzit:Gone.xlsx, a Mac volume path not found on this computer",
            "external link: xl/externalLinks/externalLink3.xml targets file:///Data:Gone.xlsx, a Mac volume path not found on this computer",
        ]
    );
}

#[test]
fn a_link_to_another_computer_is_reported_without_opening_it() {
    // 192.0.2.1 is reserved for documentation: opening it waits for a timeout.
    let dir = tempfile::tempdir().unwrap();
    Book::new()
        .sheet("Model", "", CLEAN_ROW)
        .link(LINK_PATH, "file://192.0.2.1/share/Book.xlsx")
        .link(LINK_PATH, r"\\192.0.2.1\share\Book.xlsx")
        .link(LINK_PATH, "file:///%5C%5C192.0.2.1%5Cshare%5CBook.xlsx")
        .link(LINK_PATH, "Disk::192.0.2.1:share:Book.xlsx")
        .link(LINK_PATH, r"\??\UNC\192.0.2.1\share\Book.xlsx")
        .write(dir.path());
    let (code, text) = audit(&["book.xlsx"], dir.path());
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "external link: xl/externalLinks/externalLink1.xml targets file://192.0.2.1/share/Book.xlsx, a network file not checked",
            r"external link: xl/externalLinks/externalLink2.xml targets \\192.0.2.1\share\Book.xlsx, a network file not checked",
            "external link: xl/externalLinks/externalLink3.xml targets file:///%5C%5C192.0.2.1%5Cshare%5CBook.xlsx, a network file not checked",
            "external link: xl/externalLinks/externalLink4.xml targets Disk::192.0.2.1:share:Book.xlsx, which does not exist",
            r"external link: xl/externalLinks/externalLink5.xml targets \??\UNC\192.0.2.1\share\Book.xlsx, a network file not checked",
        ]
    );
}

#[test]
fn a_position_past_the_sheet_follows_the_cell_before_it() {
    let error = |at: &str| format!(r#"<c r="{at}" t="e"><v>#REF!</v></c>"#);
    let cells = [
        "A1",
        "AAAAAAAAAAAAAAAAAAAAAA1",
        "XFE1",
        "D1048577",
        "E18446744073709551615",
    ]
    .map(error)
    .concat();
    let shared = concat!(
        r#"<c r="A2"><f t="shared" ref="A2:B2" si="0">C2</f><v>1</v></c>"#,
        r#"<c r="A9223372036854775808"><f t="shared" si="0"/><v>1</v></c>"#,
    );
    let last = error("");
    let (code, text) = Book::new()
        .sheet(
            "Model",
            "",
            &format!(
                r#"<row r="1">{cells}</row><row r="18446744073709551615">{shared}</row><row>{last}</row>"#
            ),
        )
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        ["A1", "B1", "C1", "D1", "E1", "A3"]
            .map(|at| format!("cached error: Model!{at} holds #REF!"))
    );
}

#[test]
fn a_formula_longer_than_excel_allows_is_refused() {
    let long = |n: usize| formula("A1", &format!("'{}'!A1", "a".repeat(n)));
    let audit = |rows: &str| audit_parts(&Book::new().sheet("Model", "", rows).parts());
    let row = |cell: String| format!(r#"<row r="1">{cell}</row>"#);
    assert_eq!(
        audit(&row(long(1_500_000))),
        Err("xl/worksheets/sheet1.xml holds a formula longer than Excel allows".into())
    );
    // 5 more characters make up `''!A1`.
    assert_eq!(audit(&row(long((1 << 17) - 5))), Ok(vec![]));
    assert!(audit(&row(long((1 << 17) - 4))).is_err());
}

#[test]
fn hidden_names_and_sheets_are_reported() {
    let names = concat!(
        r#"<definedName name="Shown">Model!$A$1</definedName>"#,
        r#"<definedName name="Secret" hidden="1">Model!$A$2</definedName>"#,
        r#"<definedName name="_xlnm._FilterDatabase" localSheetId="1" hidden="1">Calc!$A$1:$B$2</definedName>"#,
    );
    let (code, text) = Book::new()
        .sheet("Model", "", CLEAN_ROW)
        .sheet("Calc", "hidden", "")
        .sheet("Keys", "veryHidden", "")
        .names(names)
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "hidden sheet: Calc",
            "very hidden sheet: Keys",
            "hidden name: Secret",
            "hidden name: _xlnm._FilterDatabase (sheet Calc)",
            "unused name: Shown, which no formula uses",
        ]
    );
}

#[test]
fn the_audit_does_not_change_the_workbook() {
    let dir = tempfile::tempdir().unwrap();
    let path = Book::new()
        .sheet("Calc", "hidden", CLEAN_ROW)
        .write(dir.path());
    let before = std::fs::read(&path).unwrap();
    audit(&["book.xlsx"], dir.path());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn usage_and_unreadable_input_fail() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        audit(&["a", "b"], dir.path()),
        (1, "FAIL: usage: ozzit audit [workbook]\n".into())
    );
    for flag in ["--help", "-h"] {
        assert_eq!(
            audit(&[flag], dir.path()),
            (0, "usage: ozzit audit [workbook]\n".into())
        );
    }
    let (code, text) = audit(&["missing.xlsx"], dir.path());
    assert_eq!(code, 1);
    assert!(
        text.starts_with("FAIL: cannot read missing.xlsx: "),
        "{text}"
    );
}

/// A cell holding inline text.
fn label(at: &str, text: &str) -> String {
    format!(r#"<c r="{at}" t="inlineStr"><is><t>{text}</t></is></c>"#)
}

/// A formula cell.
fn formula(at: &str, text: &str) -> String {
    format!(r#"<c r="{at}"><f>{text}</f><v>0</v></c>"#)
}

fn number(at: &str) -> String {
    format!(r#"<c r="{at}"><v>1</v></c>"#)
}

fn row(r: usize, cells: &[String]) -> String {
    format!(r#"<row r="{r}">{}</row>"#, cells.concat())
}

#[test]
fn names_that_nothing_uses_are_reported() {
    let names = concat!(
        r#"<definedName name="Rate">Model!$A$1</definedName>"#,
        r#"<definedName name="Unused">Model!$A$2</definedName>"#,
        r#"<definedName name="Local" localSheetId="0">Model!$A$3</definedName>"#,
        r#"<definedName name="Twice">Rate*2</definedName>"#,
        r#"<definedName name="Fn">_xlfn.LAMBDA(_xlpm.x, _xlpm.x)</definedName>"#,
        r#"<definedName name="_xlnm.Print_Area" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
    );
    let rows = row(2, &[number("A2"), formula("B2", "twice+1")]);
    let (code, text) = Book::new().sheet("Model", "", &rows).names(names).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "unused name: Unused, which no formula uses",
            "unused name: Local (sheet Model), which no formula uses",
        ]
    );
}

#[test]
fn a_check_row_that_nothing_reads_is_buried() {
    let bs = [
        row(5, &[label("A5", "Assets"), number("C5"), number("D5")]),
        row(8, &[label("A8", "Liabilities"), number("C8"), number("D8")]),
        // Read only by its own row: still buried.
        row(
            10,
            &[
                label("A10", "Balance check"),
                formula("C10", "C5-C8"),
                formula("D10", "C10+D5-D8"),
            ],
        ),
        row(11, &[label("A11", "Cash check"), formula("C11", "C5-1")]),
        row(12, &[label("A12", "Tax Check:"), formula("C12", "C8-1")]),
    ]
    .concat();
    let summary = [
        // A roll-up reads a check, so it is not buried itself.
        row(
            2,
            &[label("A2", "All checks"), formula("B2", "AND(BS!C11=0)")],
        ),
        row(3, &[label("A3", "Checklist"), formula("B3", "1")]),
    ]
    .concat();
    // A formatting rule over its own cell does not show it in a summary.
    let rule = r#"<conditionalFormatting sqref="C12"><cfRule type="expression" priority="1"><formula>C12&lt;&gt;0</formula></cfRule></conditionalFormatting>"#;
    let bs = format!("{bs}</sheetData>{rule}<sheetData>");
    let (code, text) = Book::new()
        .sheet("BS", "", &bs)
        .sheet("Summary", "", &summary)
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "buried check: BS!C10:D10 ('Balance check') is read by no other formula, so no summary shows it",
            "buried check: BS!C12 ('Tax Check:') is read by no other formula, so no summary shows it",
        ]
    );
}

#[test]
fn a_check_roll_up_over_a_range_clears_every_check_it_reads() {
    let bs = [
        row(5, &[label("A5", "Assets"), number("C5")]),
        row(8, &[label("A8", "Liabilities"), number("C8")]),
        row(
            10,
            &[label("A10", "Balance check"), formula("C10", "C5-C8")],
        ),
        row(11, &[label("A11", "Cash check"), formula("C11", "C5-1")]),
        row(12, &[label("A12", "Tax check"), formula("C12", "C8-1")]),
    ]
    .concat();
    let summary = row(
        2,
        &[
            label("A2", "Model status"),
            formula("B2", "oz.CheckRollUpλ(BS!C10:C12,BS!A10:A12,0.005)"),
        ],
    );
    let (code, text) = Book::new()
        .sheet("BS", "", &bs)
        .sheet("Summary", "", &summary)
        .audited();
    assert!(
        !text.contains("buried check"),
        "the roll-up reads every check: {text}"
    );
    assert_eq!(code, 0, "{text}");
}

#[test]
fn a_row_between_a_sum_and_its_total_that_nothing_reads_is_unlinked() {
    let rows = [
        row(2, &[label("A2", "Wages"), number("C2"), number("D2")]),
        row(3, &[label("A3", "Rent"), number("C3"), number("D3")]),
        row(4, &[label("A4", "Contractors"), number("C4"), number("D4")]),
        row(
            5,
            &[
                label("A5", "Total"),
                formula("C5", "SUM(C2:C3)"),
                formula("D5", "SUM(D2:D3)"),
            ],
        ),
        // A gap cell another formula reads is linked; a blank gap is empty.
        row(7, &[number("C7"), number("E7"), number("G7")]),
        row(8, &[number("C8"), formula("E8", "E7*2")]),
        row(
            9,
            &[
                formula("C9", "SUM(C7:C7)"),
                formula("E9", "SUM(E7:E7)"),
                formula("G9", "SUM(G7:G7)"),
            ],
        ),
        row(10, &[formula("C10", "C8")]),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "unlinked row: Model!C4:D4 ('Contractors') lies between SUM(C2:C3) and its total C5, which leaves it out, and no formula reads it",
            "unlinked row: Model!E8 lies between SUM(E7:E7) and its total E9, which leaves it out, and no formula reads it",
        ]
    );
}

#[test]
fn a_column_between_a_sum_and_its_total_that_nothing_reads_is_unlinked() {
    let cells = |r: usize| {
        let mut cells = vec![label(&format!("A{r}"), "Contractors")];
        cells.extend(["G", "H", "I"].map(|c| number(&format!("{c}{r}"))));
        cells.push(formula(&format!("J{r}"), &format!("SUM(G{r}:H{r})")));
        row(r, &cells)
    };
    // Row 3's I3 is read from another row, even in its own column, so only I2
    // is unlinked.
    let rows = [cells(2), cells(3), row(4, &[formula("I4", "I3")])].concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "unlinked row: Model!I2 ('Contractors') lies between SUM(G2:H2) and its total J2, which leaves it out, and no formula reads it"
        ]
    );
}

#[test]
fn circular_references_and_iterative_calculation_are_reported() {
    let rows = row(
        2,
        &[
            formula("B2", "C2+1"),
            formula("C2", "Other!A1*B2"),
            formula("D2", "SUM(D:D)"),
            formula("E2", "ROW(E2)+COLUMNS(E2:F2)"),
            formula("F2", "IFERROR(\"F2\",0)"),
            formula("G2", "CELL(\"filename\",G2)"),
        ],
    );
    let other = row(1, &[formula("A1", "1")]);
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .sheet("Other", "", &other)
        .calc(r#"<calcPr calcId="191029" iterate="1"/>"#)
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "circular reference: Model!B2, Model!C2 read one another",
            "circular reference: Model!D2 read one another",
            "iterative calculation is on, so Excel does not warn of a circular reference",
        ]
    );
}

#[test]
fn indirect_or_offset_leaves_checks_and_rows_unchecked() {
    let rows = row(
        2,
        &[
            label("A2", "Balance check"),
            formula("C2", "INDIRECT(\"B1\")"),
        ],
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "not checked for buried checks or unlinked rows: Model!C2 uses INDIRECT or OFFSET, so what reads a cell is not known"
        ]
    );
}

#[test]
fn references_excel_reads_otherwise_make_no_false_cycle() {
    let names = concat!(
        r#"<definedName name="D0">1</definedName>"#,
        r#"<definedName name="Choice">Model!$F$1</definedName>"#,
        // A sheet's constant shadows the workbook's reference.
        r#"<definedName name="Choice" localSheetId="3">1</definedName>"#,
        r#"<definedName name="Inputs">Model!$H$1</definedName>"#,
        r#"<definedName name="Self">Model!$I$1</definedName>"#,
        r#"<definedName name="SelfJ">Model!$J$1</definedName>"#,
        // A 3-D qualifier is no use of the name Jan.
        r#"<definedName name="Jan">Total!$A$1</definedName>"#,
        r#"<definedName name="SelfL">Model!$L$1</definedName>"#,
        r#"<definedName name="ſ1">1</definedName>"#,
        r#"<definedName name="K1">2</definedName>"#,
    );
    let model = [
        // A 3-D range, a structured and an external reference, a shared name.
        r#"<row r="1"><c r="A1"><f>SUM(Sales[Cost A1])+SUM([1]Data!A1:A1)</f><v>0</v></c><c r="D1"><f>E2</f><v>0</v></c><c r="E1"><f t="shared" ref="E1:E2" si="0">D0</f><v>1</v></c>"#,
        &formula("F1", "Choice"),
        &number("G1"),
        &formula("H1", "Inputs!B1"),
        &formula("I1", "ROW(Self)"),
        &formula("J1", "SUM(SelfJ)"),
        // Another workbook's name, and this workbook's ([0]) name of L1.
        &formula("K1", "[1]!FooK1"),
        &formula("L1", "[0]!SelfL"),
        // Names that only look like cells: long s and the Kelvin sign.
        &formula("M1", "ſ1+K1"),
        // Escapes inside a structured reference hide no cell reference.
        &formula("N1", "SUM(Sales['#Items])+N(\"N1\")+SUM(Sales[x']N1])"),
        r#"</row><row r="2"><c r="E2"><f t="shared" si="0"/><v>1</v></c></row>"#,
    ]
    .concat();
    let (_, text) = Book::new()
        .sheet("Jan", "", &row(1, &[number("A1")]))
        .sheet("Feb", "", &row(1, &[number("A1")]))
        .sheet("Total", "", &row(1, &[formula("A1", "SUM(Jan:Feb!A1)")]))
        .sheet("Model", "", &model)
        .sheet("Inputs", "", &row(1, &[number("B1")]))
        .names(names)
        .audited();
    assert_eq!(
        findings(&text),
        [
            "unused name: Choice, which no formula uses",
            "unused name: Inputs, which no formula uses",
            "unused name: Jan, which no formula uses",
            "shadowed name: Choice (sheet Model) shadows workbook-scoped name Choice, with a different definition",
            "circular reference: Model!J1 read one another",
            "circular reference: Model!L1 read one another",
        ]
    );
}

#[test]
fn checks_read_by_any_route_are_not_buried() {
    let names = concat!(
        r#"<definedName name="CheckRange">Checks!$C$11</definedName>"#,
        r#"<definedName name="CheckAlias">CheckRange</definedName>"#,
        // Read from Summary as Checks!Flag: the name in Checks's scope.
        r#"<definedName name="Flag" localSheetId="0">Checks!$C$14</definedName>"#,
    );
    let checks = [
        r#"<row r="10">"#,
        &label("A10", "Balance check"),
        r#"<c r="C10"><f t="array" ref="C10:D10">{1,1}</f><v>1</v></c><c r="D10"><v>1</v></c></row>"#,
        &row(11, &[label("A11", "Alias check"), formula("C11", "1")]),
        &row(12, &[label("A12", "Lower check"), formula("C12", "1")]),
        &row(13, &[label("A13", "Lost check"), formula("C13", "1")]),
        &row(14, &[label("A14", "Check"), formula("C14", "1")]),
    ]
    .concat();
    let summary = row(
        2,
        &[
            formula("B2", "Checks!D10+CheckAlias+checks!c12"),
            formula("B3", "'Cash\"flow'!B2+SUM('Q1 a:Q1 b'!B2)"),
            formula("B4", "Checks!Flag"),
        ],
    );
    let check = |l: &str| row(2, &[label("A2", l), formula("B2", "1")]);
    let (_, text) = Book::new()
        .sheet("Checks", "", &checks)
        .sheet("Summary", "", &summary)
        .sheet("Cash&quot;flow", "", &check("Cash check"))
        .sheet("Q1 a", "", "")
        .sheet("Q1 b", "", &check("Q check"))
        .names(names)
        .audited();
    assert_eq!(
        findings(&text),
        [
            "buried check: Checks!C13 ('Lost check') is read by no other formula, so no summary shows it"
        ]
    );
}

#[test]
fn only_a_bare_structured_reference_reads_its_own_table() {
    // Inside Local, a reference to Other reads Other alone; inside Bare, a
    // reference without a table reads Bare.
    let rows = [
        row(
            2,
            &[
                formula("A2", "SUM([1]!Other[Amount])"),
                formula("B2", "SUM(Other[Amount])"),
            ],
        ),
        row(3, &[label("A3", "Unrelated check"), formula("B3", "1")]),
        row(6, &[formula("B6", "SUM([Amount])")]),
        row(7, &[label("A7", "Read check"), formula("B7", "1")]),
        // [0] here is a column of the containing table, not this workbook.
        row(10, &[formula("B10", "SUM([0])")]),
        row(11, &[label("A11", "Zero check"), formula("B11", "1")]),
    ]
    .concat();
    let (_, text) = Book::new()
        .sheet("T", "", &rows)
        .table(0, "Local", "A1:B3")
        .table(0, "Other", "D1:E3")
        .table(0, "Bare", "A5:B7")
        .table(0, "Zero", "A9:B11")
        .audited();
    assert_eq!(
        findings(&text),
        [
            "buried check: T!B3 ('Unrelated check') is read by no other formula, so no summary shows it"
        ]
    );
}

#[test]
fn a_this_workbook_qualifier_names_the_workbook_scope() {
    // [0]! is the workbook's name, not the sheet's, wherever the sheet is (as
    // Excel 16 resolves it): A1 reads itself, B1 does not, and C1 and D1 read
    // only their own position.
    for model_first in [true, false] {
        let local = if model_first { "0" } else { "1" };
        let names = [
            r#"<definedName name="PickA">Model!$A$1</definedName>"#.to_owned(),
            format!(r#"<definedName name="PickA" localSheetId="{local}">1</definedName>"#),
            r#"<definedName name="PickB">1</definedName>"#.to_owned(),
            format!(r#"<definedName name="PickB" localSheetId="{local}">Model!$B$1</definedName>"#),
            r#"<definedName name="PickC">Model!$C$1</definedName>"#.to_owned(),
        ]
        .concat();
        let model = row(
            1,
            &[
                formula("A1", "[0]!PickA"),
                formula("B1", "[0]!PickB"),
                formula("C1", "ROW([0]!PickC)"),
                formula("D1", "ROW([0]Model!D1)"),
            ],
        );
        let book = Book::new();
        let book = if model_first {
            book.sheet("Model", "", &model).sheet("Other", "", "")
        } else {
            book.sheet("Other", "", "").sheet("Model", "", &model)
        };
        let (_, text) = book.names(&names).audited();
        assert_eq!(
            findings(&text),
            [
                "unused name: PickA (sheet Model), which no formula uses",
                "unused name: PickB (sheet Model), which no formula uses",
                "shadowed name: PickA (sheet Model) shadows workbook-scoped name PickA, with a different definition",
                "shadowed name: PickB (sheet Model) shadows workbook-scoped name PickB, with a different definition",
                "circular reference: Model!A1 read one another",
            ],
            "Model first: {model_first}"
        );
    }
}

#[test]
fn this_workbook_sheet_qualifiers_read_the_local_sheet() {
    let check = |l: &str| row(3, &[label("A3", l), formula("B3", "1")]);
    let summary = row(
        1,
        &[
            formula("A1", "'[0]Cash flow'!B3"),
            formula("B1", "SUM([0]Jan:Feb!B3)"),
        ],
    );
    let (code, text) = Book::new()
        .sheet("Jan", "", &check("Month check"))
        .sheet("Feb", "", &check("Month check"))
        .sheet("Cash flow", "", &check("Cash check"))
        .sheet("Summary", "", &summary)
        .audited();
    assert_eq!((code, findings(&text)), (0, vec![]), "{text}");
}

#[test]
fn quoted_this_book_prefix_stays_verbatim_inside_structured_brackets() {
    let rows = [
        row(
            1,
            &[
                formula("A1", "SUM(Sales[[#Data],[x '[0]])+A1"),
                label("B1", "x [0"),
            ],
        ),
        row(2, &[number("B2")]),
        row(3, &[number("B3")]),
    ]
    .concat();
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .table(0, "Sales", "B1:B3")
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        ["circular reference: Model!A1 read one another"]
    );
}

#[test]
fn this_book_prefix_does_not_strip_before_a_range_colon() {
    let rows = [
        row(1, &[label("B1", "0")]),
        row(2, &[formula("B2", "ROWS([0]:Model!B2)")]),
        row(3, &[number("B3")]),
    ]
    .concat();
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .table(0, "Zero", "B1:B3")
        .audited();
    assert_eq!((code, findings(&text)), (0, vec![]), "{text}");
}

#[test]
fn dollar_references_do_not_hide_unused_names_or_drop_identifiers() {
    let names = concat!(
        r#"<definedName name="X">Model!$D$1</definedName>"#,
        r#"<definedName name="Tax">Model!$E$1</definedName>"#,
        r#"<definedName name="A">Model!$F$1</definedName>"#,
        r#"<definedName name="XFE1">99</definedName>"#,
    );
    let model = row(
        1,
        &[
            number("A1"),
            formula("B1", "$X$1+X$1+Model!$Tax$1+SUM($A:$A)"),
            formula("C1", "XFE1"),
            number("D1"),
            number("E1"),
            number("F1"),
        ],
    );
    let (_, text) = Book::new()
        .sheet("Model", "", &model)
        .names(names)
        .audited();
    assert_eq!(
        findings(&text),
        [
            "unused name: X, which no formula uses",
            "unused name: Tax, which no formula uses",
            "unused name: A, which no formula uses",
        ]
    );
}

#[test]
fn alias_chains_and_this_book_names_follow_reference_only_cycles() {
    let names = concat!(
        r#"<definedName name="Target">[0]Model!$A$1</definedName>"#,
        r#"<definedName name="Alias">Target</definedName>"#,
        r#"<definedName name="Bad">ROW(Model!$C$1)</definedName>"#,
        r#"<definedName name="BadAlias">Bad</definedName>"#,
    );
    let model = row(
        1,
        &[
            formula("A1", "B1"),
            formula("B1", "Alias"),
            formula("C1", "BadAlias"),
        ],
    );
    let (_, text) = Book::new()
        .sheet("Model", "", &model)
        .names(names)
        .audited();
    assert_eq!(
        findings(&text),
        ["circular reference: Model!A1, Model!B1 read one another"]
    );
}

#[test]
fn unused_names_respect_sheet_scope_and_parens_outside_calls() {
    let names = concat!(
        r#"<definedName name="Choice">'Note(1)'!$A$1</definedName>"#,
        r#"<definedName name="Choice" localSheetId="1">1</definedName>"#,
        r#"<definedName name="NoteRef">'Note(1)'!$A$1</definedName>"#,
        r#"<definedName name="ColRef">Sales[Total(USD)]</definedName>"#,
        r#"<definedName name="Helper">LAMBDA(x,x+1)</definedName>"#,
    );
    let (_, text) = Book::new()
        .sheet("Note(1)", "", &row(1, &[number("A1")]))
        .sheet(
            "Model",
            "",
            &row(1, &[formula("A1", "Choice"), number("B1")]),
        )
        .table(1, "Sales", "A1:B2")
        .names(names)
        .audited();
    assert_eq!(
        findings(&text),
        [
            "unused name: Choice, which no formula uses",
            "unused name: NoteRef, which no formula uses",
            "unused name: ColRef, which no formula uses",
            "shadowed name: Choice (sheet Model) shadows workbook-scoped name Choice, with a different definition",
        ]
    );
}

#[test]
fn position_only_preserves_quoted_sheet_cycles_and_skips_3d_and_xlfn() {
    let dir = tempfile::tempdir().unwrap();
    let model = row(
        1,
        &[
            formula(
                "A1",
                "ROWS(Jan:Feb!A1)+_xlfn.ISFORMULA(Jan!A1)+_xlfn.FORMULATEXT(Feb!A1)",
            ),
            formula("B1", "'ROW(A1)'!B1"),
        ],
    );
    Book::new()
        .sheet("Jan", "", &row(1, &[formula("A1", "Model!A1")]))
        .sheet("Feb", "", &row(1, &[formula("A1", "Model!A1")]))
        .sheet("ROW(A1)", "", &row(1, &[formula("B1", "Model!B1")]))
        .sheet("Model", "", &model)
        .write(dir.path());
    let (_, text) = audit(&["book.xlsx"], dir.path());
    assert_eq!(
        findings(&text),
        ["circular reference: 'ROW(A1)'!B1, Model!B1 read one another"]
    );
}

/// Audit `parts` written as `book.xlsx`.
fn audit_parts(parts: &Parts) -> Result<Vec<String>, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.xlsx");
    std::fs::write(&path, deterministic_bytes(parts).unwrap()).unwrap();
    ozzit::audit::audit(&path)
}

fn edit(parts: &mut Parts, name: &str, from: &str, to: &str) {
    let text = String::from_utf8(parts[name].clone()).unwrap();
    assert!(text.contains(from), "{name}: {from}");
    parts.insert(name.into(), text.replacen(from, to, 1).into_bytes());
}

#[test]
fn incomplete_link_and_sheet_parts_are_reported_or_skipped() {
    let mut parts = Book::new()
        .sheet("Model", "", CLEAN_ROW)
        .sheet("Gone", "", CLEAN_ROW)
        // A lower-case reference is not a cell address, so it is skipped.
        .sheet("Lower", "", r#"<row r="2"><c r="b2"><v>5</v></c></row>"#)
        .link(LINK_PATH, "Present.xlsx")
        .link(LINK_PATH, "Present.xlsx")
        .link(LINK_PATH, "Present.xlsx")
        .parts();
    parts.shift_remove("xl/externalLinks/externalLink1.xml");
    parts.insert(
        "xl/externalLinks/externalLink2.xml".into(),
        format!("<externalLink xmlns=\"{MAIN}\"><ddeLink/></externalLink>").into_bytes(),
    );
    edit(
        &mut parts,
        "xl/externalLinks/externalLink3.xml",
        "r:id=\"rId1\"",
        "r:id=\"rIdNone\"",
    );
    edit(
        &mut parts,
        "xl/workbook.xml",
        "<externalReferences>",
        "<externalReferences><externalReference r:id=\"rIdNone\"/><externalReference/>",
    );
    parts.shift_remove("xl/worksheets/sheet2.xml");
    assert_eq!(
        audit_parts(&parts).unwrap(),
        [
            "external link: xl/externalLinks/externalLink1.xml is missing from the workbook",
            "external link: xl/externalLinks/externalLink3.xml has no target",
        ]
    );
}

#[test]
fn a_workbook_without_relationships_has_no_sheets_to_audit() {
    let mut parts = Book::new().sheet("Model", "", CLEAN_ROW).parts();
    parts.shift_remove("xl/_rels/workbook.xml.rels");
    assert_eq!(audit_parts(&parts).unwrap(), Vec::<String>::new());
}

#[test]
fn an_unreadable_workbook_part_fails_the_audit() {
    let mut parts = Book::new().sheet("Model", "", CLEAN_ROW).parts();
    parts.insert("xl/workbook.xml".into(), b"<workbook".to_vec());
    let error = audit_parts(&parts).unwrap_err();
    assert!(error.contains("xl/workbook.xml"), "{error}");
}

#[test]
fn totals_above_or_left_of_their_range_and_long_cycles_are_reported() {
    // A spilled array's cells between a total and its range belong to its anchor.
    let array = r#"<c r="F2"><f t="array" ref="F2:F4">SEQUENCE(3)</f><v>1</v></c>"#;
    let rows = [
        row(2, &[formula("B2", "SUM(B4:B5)"), array.to_owned()]),
        row(3, &[number("B3"), number("F3")]),
        row(4, &[number("B4"), number("F4")]),
        row(5, &[number("B5")]),
        row(6, &[formula("F6", "SUM(F2:F2)")]),
        row(
            8,
            &[
                formula("A8", "SUM(C8:D8)"),
                number("B8"),
                number("C8"),
                number("D8"),
            ],
        ),
    ]
    .concat();
    let columns = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"];
    let ring: Vec<String> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| formula(&format!("{c}1"), &format!("{}1", columns[(i + 10) % 11])))
        .collect();
    let parts = Book::new()
        .sheet("Model", "", &rows)
        .sheet("Loop", "", &row(1, &ring))
        .parts();
    let found = audit_parts(&parts).unwrap();
    assert_eq!(
        found,
        [
            "unlinked row: Model!B8 lies between SUM(C8:D8) and its total A8, which leaves it out, and no formula reads it",
            "unlinked row: Model!B3 lies between SUM(B4:B5) and its total B2, which leaves it out, and no formula reads it",
            "circular reference: Loop!A1, Loop!B1, Loop!C1, Loop!D1, Loop!E1, Loop!F1, Loop!G1, Loop!H1, Loop!I1, Loop!J1 and 1 more read one another",
        ]
    );
}

#[test]
fn the_first_sheet_using_indirect_or_offset_is_named() {
    let parts = Book::new()
        .sheet("Model", "", &row(2, &[formula("C2", "OFFSET(A1,1,0)")]))
        .sheet("Other", "", &row(1, &[formula("A1", "INDIRECT(\"B1\")")]))
        .parts();
    assert_eq!(
        audit_parts(&parts).unwrap(),
        [
            "not checked for buried checks or unlinked rows: Model!C2 uses INDIRECT or OFFSET, so what reads a cell is not known"
        ]
    );
}

#[test]
fn trim_range_operators_keep_patterns_dependencies_and_avoid_false_cycles() {
    let checks = [
        row(10, &[label("A10", "Balance check"), formula("C10", "1")]),
        row(11, &[label("A11", "Cash check"), formula("C11", "1")]),
    ]
    .concat();
    let model = [
        row(1, &[number("A1")]),
        // Same trim operator pattern on B2 and D2 -> C2 override reported.
        row(
            2,
            &[
                formula("A2", "SUM(1.:.1)"),
                formula("B2", "SUM(A.:.A)"),
                number("C2"),
                formula("D2", "SUM(C.:.C)"),
            ],
        ),
        // Different trim operators (.:. vs :.) -> C3 is NOT an override.
        row(
            3,
            &[
                formula("B3", "SUM(A1.:.A10)"),
                number("C3"),
                formula("D3", "SUM(C1:.C10)"),
            ],
        ),
        // Trim range reads checks, and string/structured-ref text is ignored.
        row(
            4,
            &[
                formula("B4", "SUM(Checks!C10.:.C11)"),
                formula("C4", "SUM('Cash flow'!C10:.C11)"),
                formula("D4", "LEN(\"A1.:.D4\")+SUM(Sales[Cost A1.:.D4])"),
            ],
        ),
    ]
    .concat();
    let cash = row(10, &[label("A10", "Flow check"), formula("C10", "1")]);
    let (code, text) = Book::new()
        .sheet("Checks", "", &checks)
        .sheet("Cash flow", "", &cash)
        .sheet("Model", "", &model)
        .table(2, "Sales", "E1:E2")
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        ["hard-coded number: Model!C2 holds 1 between B2 and D2, formulas of one pattern"]
    );
}

#[test]
fn ifs_identifier_coercion_distinguishes_observed_collision_from_potential() {
    let rows = [
        row(
            1,
            &[
                label("A1", "0100"),
                number("B1"),
                label("C1", "0100"),
                label("D1", "1234567890123456"),
                label("E1", "0100"),
            ],
        ),
        row(
            2,
            &[
                r#"<c r="A2"><v>100</v></c>"#.to_owned(),
                number("B2"),
                label("C2", "0200"),
                label("D2", "1234567890123457"),
            ],
        ),
        row(
            4,
            &[
                formula("A4", "SUMIF(A1:A2,\"0100\",B1:B2)"),
                formula("B4", "COUNTIF(A1:A2,100)"),
                formula("C4", "COUNTIFS(D1:D2,\"1234567890123456\")"),
                formula("D4", "SUMIF(C1:C2,\"0100\",B1:B2)"),
                formula("E4", "SUMIFS(B1:B2,C1:C2,\"=0100\")"),
                formula("F4", "COUNTIF(C1:C2,E1)"),
            ],
        ),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "formula trap: Model!A4 uses SUMIF on a criteria range with observed identifier coercion collision (100 and \"0100\" coerce identically)",
            "formula trap: Model!B4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and \"0100\" coerce identically)",
            "formula trap: Model!C4 uses COUNTIFS on a criteria range with observed identifier coercion collision (\"1234567890123456\" and \"1234567890123457\" coerce identically)",
            "formula trap: Model!D4 uses SUMIF with numeric-looking string criterion \"0100\", which Excel coerces to a number (potential identifier coercion risk)",
            "formula trap: Model!E4 uses SUMIFS with numeric-looking string criterion \"=0100\", which Excel coerces to a number (potential identifier coercion risk)",
            "formula trap: Model!F4 uses COUNTIF with criterion E1 holding numeric-looking string \"0100\", which Excel coerces to a number (potential identifier coercion risk)",
        ]
    );
}

#[test]
fn ifs_identifier_coercion_skips_relational_alphabetic_and_plain_numeric_criteria() {
    let rows = [
        row(
            1,
            &[
                number("B1"),
                label("F1", "Ready"),
                r#"<c r="G1"><v>100</v></c>"#.to_owned(),
            ],
        ),
        row(2, &[number("B2"), label("F2", "Active")]),
        row(
            5,
            &[
                formula("A5", "SUMIF(B1:B2,\"&gt;100\")"),
                formula("B5", "COUNTIF(B1:B2,\"&lt;=50\")"),
                formula("C5", "COUNTIF(B1:B2,\"&lt;&gt;0\")"),
                formula("D5", "SUMIF(F1:F2,\"Ready\",B1:B2)"),
                formula("E5", "SUMIF(B1:B2,100)"),
                formula("F5", "SUMIFS(B1:B2,B1:B2,G1)"),
            ],
        ),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!((code, findings(&text)), (0, vec![]), "{text}");
}

#[test]
fn ifs_calculated_arrays_flag_only_definite_array_functions_in_range_positions() {
    let rows = row(
        1,
        &[
            formula("A1", "SUMIF(FILTER(A2:A5,B2:B5&gt;0),\"x\",C2:C5)"),
            formula("B1", "AVERAGEIF(A2:A5,\"x\",TAKE(C2:C5,3))"),
            formula("C1", "COUNTIF(DROP(A2:A5,1),\"x\")"),
            formula(
                "D1",
                "SUMIFS(_xlfn.UNIQUE(A2:A5),_xlfn.SORT(B2:B5),\"x\",C2:C5,\"y\")",
            ),
            formula(
                "E1",
                "AVERAGEIFS(A2:A5,B2:B5,\"x\",HSTACK(C2:C5,D2:D5),\"y\")",
            ),
            formula("F1", "_xlfn.MINIFS(VSTACK(A2:A3,A4:A5),B2:B5,\"x\")"),
            formula(
                "G1",
                "_xlfn.MAXIFS(CHOOSEROWS(A2:A5,1,2),CHOOSECOLS(B2:C5,1),\"x\")",
            ),
            formula(
                "H1",
                "COUNTIFS(_xlfn._xlws.FILTER(A2:A5,B2:B5&gt;0),\"x\",B2:B5,\"y\")",
            ),
            formula("I1", "SUMIF(INDEX(A2:B5,0,1),\"x\",C2:C5)"),
            formula("J1", "SUMIF(oz.CustomRangeλ(A2:A5),\"x\",C2:C5)"),
            formula("K1", "COUNTIFS(A2:A5,FILTER(B2:B5,C2:C5&gt;0))"),
        ],
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "formula trap: Model!A1 passes calculated array FILTER() as a range argument to SUMIF, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!B1 passes calculated array TAKE() as a range argument to AVERAGEIF, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!C1 passes calculated array DROP() as a range argument to COUNTIF, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!D1 passes calculated array UNIQUE() as a range argument to SUMIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!D1 passes calculated array SORT() as a range argument to SUMIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!E1 passes calculated array HSTACK() as a range argument to AVERAGEIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!F1 passes calculated array VSTACK() as a range argument to MINIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!G1 passes calculated array CHOOSEROWS() as a range argument to MAXIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!G1 passes calculated array CHOOSECOLS() as a range argument to MAXIFS, which requires a cell reference and returns #VALUE!",
            "formula trap: Model!H1 passes calculated array FILTER() as a range argument to COUNTIFS, which requires a cell reference and returns #VALUE!",
        ]
    );
}

#[test]
fn ifs_calculated_arrays_do_not_flag_offset_or_indirect() {
    let rows = row(
        1,
        &[
            formula("A1", "SUMIF(OFFSET(A2,0,0,4,1),\"x\",C2:C5)"),
            formula("B1", "COUNTIF(INDIRECT(\"A2:A5\"),\"x\")"),
        ],
    );
    let (_, text) = Book::new().sheet("Model", "", &rows).audited();
    assert!(
        !text.contains("calculated array"),
        "OFFSET/INDIRECT are reference-returning: {text}"
    );
}

#[test]
fn vlookup_advisory_flags_only_omitted_fourth_argument() {
    let rows = row(
        1,
        &[
            formula("A1", "VLOOKUP(A2,B2:C5,2)"),
            formula("B1", "VLOOKUP(A2,B2:C5,2,TRUE)"),
            formula("C1", "VLOOKUP(A2,B2:C5,2,1)"),
            formula("D1", "VLOOKUP(A2,B2:C5,2,FALSE)"),
            formula("E1", "VLOOKUP(A2,B2:C5,2,0)"),
            formula("F1", "VLOOKUP(A2,B2:C5,2,)"),
        ],
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "formula advisory: Model!A1 calls VLOOKUP with 3 arguments (4th match-mode argument omitted, defaulting to approximate match)"
        ]
    );
}

#[test]
fn single_take_drop_advisory_is_narrow_and_ignores_structured_at_refs() {
    let rows = row(
        1,
        &[
            formula("A1", "_xlfn.SINGLE(_xlfn.TAKE(A2:A5,1))"),
            formula("B1", "SINGLE(DROP(A2:A5,1))"),
            formula("C1", "_xlfn.TAKE(A2:A5,1)"),
            formula("D1", "_xlfn.SINGLE(A2:A5)"),
            formula("E1", "SUM(Sales[@AccountCode])"),
            formula("F1", "SINGLE(TAKE(Sales[@AccountCode],1))"),
        ],
    );
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .table(0, "Sales", "A2:B5")
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "formula advisory: Model!A1 wraps TAKE() in implicit intersection SINGLE(), which takes only the top-left cell of the result",
            "formula advisory: Model!B1 wraps DROP() in implicit intersection SINGLE(), which takes only the top-left cell of the result",
        ]
    );
}

#[test]
fn sheet_scoped_defined_name_shadowing_flags_non_builtin_collisions() {
    let names = concat!(
        r#"<definedName name="oz.Taxλ">_xlfn.LAMBDA(_xlpm.x,_xlpm.x*0.3)</definedName>"#,
        r#"<definedName name="oz.Taxλ" localSheetId="0">_xlfn.LAMBDA(_xlpm.x,_xlpm.x*0.25)</definedName>"#,
        r#"<definedName name="Rate">Model!$A$1</definedName>"#,
        r#"<definedName name="rate" localSheetId="0">Model!$A$1</definedName>"#,
        r#"<definedName name="rate" localSheetId="99">Model!$A$2</definedName>"#,
        r#"<definedName name="OnlyLocal" localSheetId="0">Model!$A$1</definedName>"#,
        // All 7 built-in sheet-scoped names are excluded even if a workbook name exists.
        r#"<definedName name="_xlnm.Print_Area">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm.Print_Area" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
        r#"<definedName name="_xlnm.Print_Titles">Model!$1:$1</definedName>"#,
        r#"<definedName name="_xlnm.Print_Titles" localSheetId="0">Model!$1:$2</definedName>"#,
        r#"<definedName name="_xlnm._FilterDatabase">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm._FilterDatabase" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
        r#"<definedName name="_xlnm.Criteria">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm.Criteria" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
        r#"<definedName name="_xlnm.Extract">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm.Extract" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
        r#"<definedName name="_xlnm.Consolidate_Area">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm.Consolidate_Area" localSheetId="0">Model!$A$1:$B$2</definedName>"#,
        r#"<definedName name="_xlnm.Sheet_Title">Model!$A$1</definedName>"#,
        r#"<definedName name="_xlnm.Sheet_Title" localSheetId="0">Model!$A$1</definedName>"#,
    );
    let rows = row(
        1,
        &[
            number("A1"),
            number("A2"),
            formula("B1", "[0]!Rate+Rate+OnlyLocal"),
        ],
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).names(names).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "unused name: rate, which no formula uses",
            "shadowed name: oz.Taxλ (sheet Model) shadows workbook-scoped Ozzit name oz.Taxλ, with a different definition",
            "shadowed name: rate (sheet Model) shadows workbook-scoped name Rate",
            "shadowed name: rate (localSheetId 99) shadows workbook-scoped name Rate, with a different definition",
        ]
    );
}

#[test]
fn clean_deleted_and_malformed_what_if_data_tables_are_not_flagged() {
    let clean = [
        row(1, &[number("A1"), number("A2")]),
        row(
            2,
            &[
                formula("B2", "A1*A2"),
                number("C2"),
                formula("D2", "Z9+1"),
                r#"<c r="A1"><f t="dataTable" ref="A1:B2" dt2D="1" r1="A1" r2="A2"/><v>0</v></c>"#
                    .to_owned(),
            ],
        ),
        row(
            3,
            &[
                number("B3"),
                r#"<c r="C3"><f t="dataTable" ref="C3:D4" dt2D="1" r1="A1" r2="A2"/><v>0</v></c>"#
                    .to_owned(),
            ],
        ),
        row(4, &[number("B4")]),
        row(6, &[formula("C6", "A1+1")]),
        row(
            7,
            &[
                formula("B7", "A2+1"),
                r#"<c r="C7"><f t="dataTable" ref="C7:C7" dt2D="1" r1="A1" r2="A2" del1="1" del2="1"/><v>0</v></c>"#
                    .to_owned(),
            ],
        ),
        row(
            9,
            &[r#"<c r="C9"><f t="dataTable" r1="NOTAREF"/><v>0</v></c>"#.to_owned()],
        ),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &clean).audited();
    assert_eq!((code, findings(&text)), (0, vec![]), "{text}");
}

fn data_table(at: &str, attrs: &str) -> String {
    format!(r#"<c r="{at}"><f t="dataTable" {attrs}/><v>0</v></c>"#)
}

#[test]
fn what_if_data_table_flags_axis_headers_referencing_inputs() {
    let names = r#"<definedName name="InputRate">Model!$A$1</definedName>"#;
    let hazard = [
        row(1, &[number("A1"), number("A2")]),
        row(
            2,
            &[
                formula("B2", "A1*A2"),
                formula("C2", "A1+0.01"),
                number("D2"),
            ],
        ),
        row(
            3,
            &[
                formula("B3", "A2+1"),
                data_table("C3", r#"ref="C3:D4" dt2D="1" r1="A1" r2="A2""#),
            ],
        ),
        row(4, &[number("B4")]),
        row(6, &[formula("C6", "A1*2"), number("D6")]),
        row(7, &[data_table("C7", r#"ref="C7:D7" dtr="1" r1="A1""#)]),
        row(
            10,
            &[
                formula("B10", "InputRate+1"),
                data_table("C10", r#"ref="C10:C11" r1="A1""#),
            ],
        ),
        row(11, &[number("B11")]),
    ]
    .concat();
    let (code, text) = Book::new()
        .sheet("Model", "", &hazard)
        .names(names)
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        [
            "Potential Data Table input/axis dependency hazard: Model!C2 (axis header of Data Table Model!C3:D4) references Data Table input Model!A1",
            "Potential Data Table input/axis dependency hazard: Model!B3 (axis header of Data Table Model!C3:D4) references Data Table input Model!A2",
            "Potential Data Table input/axis dependency hazard: Model!C6 (axis header of Data Table Model!C7:D7) references Data Table input Model!A1",
            "Potential Data Table input/axis dependency hazard: Model!B10 (axis header of Data Table Model!C10:C11) references Data Table input Model!A1",
        ]
    );
}

#[test]
fn malformed_data_tables_and_position_only_axis_headers_do_not_panic_or_false_flag() {
    let rows = [
        row(1, &[number("A1")]),
        row(2, &[formula("B2", "ROW(A1)+COLUMN(A1)")]),
        row(
            3,
            &[
                formula("B3", "ROWS(A1:A1)"),
                data_table("C3", r#"ref="C3:C4" r1="A1""#),
            ],
        ),
        row(4, &[number("B4")]),
        // Reversed ref, missing ref, anchor outside ref, and multi-cell r1 must be skipped safely.
        row(
            6,
            &[
                formula("B6", "A1+1"),
                data_table("C6", r#"ref="C6:C5" r1="A1""#),
                data_table("D6", r#"r1="A1""#),
                data_table("E6", r#"ref="G6:G7" r1="A1""#),
                data_table("F6", r#"ref="F6:F7" r1="A1:A2""#),
                data_table("H6", r#"ref="H6:H7" r1="not_a_cell""#),
            ],
        ),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).audited();
    assert_eq!(code, 0, "{text}");
    assert!(findings(&text).is_empty(), "{text}");
}

#[test]
fn data_table_axis_headers_retain_trim_range_and_alias_dependencies() {
    let rows = [
        row(1, &[number("A1")]),
        row(
            3,
            &[
                formula("B3", "ROWS(A1.:.A2)"),
                data_table("C3", r#"ref="C3:C4" r1="A1""#),
            ],
        ),
        row(4, &[number("B4")]),
        row(
            6,
            &[
                formula("B6", "ROWS(AliasTrim)"),
                data_table("C6", r#"ref="C6:C7" r1="A1""#),
            ],
        ),
        row(7, &[number("B7")]),
    ]
    .concat();
    let names = concat!(
        r#"<definedName name="TrimCodes">Model!$A$1.:.$A$2</definedName>"#,
        r#"<definedName name="AliasTrim">TrimCodes</definedName>"#,
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).names(names).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        vec![
            "Potential Data Table input/axis dependency hazard: Model!B3 (axis header of Data Table Model!C3:C4) references Data Table input Model!A1",
            "Potential Data Table input/axis dependency hazard: Model!B6 (axis header of Data Table Model!C6:C7) references Data Table input Model!A1",
        ]
    );
}

#[test]
fn coercion_checks_skip_relational_cell_criteria_and_indirect_range_expressions() {
    let rows = [
        row(
            1,
            &[
                label("A1", "0100"),
                label("B1", "&gt;50"),
                number("C1"),
                number("D1"),
            ],
        ),
        row(2, &[r#"<c r="A2"><v>100</v></c>"#.to_owned()]),
        row(
            4,
            &[
                formula("A4", "COUNTIF(A1:A2,B1)"),
                formula("B4", "COUNTIF(A1:A2,\"&gt;\"&amp;C1)"),
                formula("C4", "COUNTIF(INDEX(A1:A2,2),100)"),
                formula("D4", "COUNTIF(Sales[Status],100)"),
                formula("E4", "COUNTIF(A1:A2,B1:B2)"),
                formula("F4", "COUNTIF(Codes,100)"),
                formula("G4", "COUNTIF(MissingName,100)"),
                formula("H4", "COUNTIF(CalcCodes,100)"),
                formula("I4", "COUNTIF(A1:A2,C1&gt;0)"),
                formula("J4", "COUNTIF(BadTable,100)"),
                formula("K4", "COUNTIF(BadRef,100)"),
                formula("L4", "COUNTIF(A1:A2,NotACell)"),
                formula("M4", "COUNTIF(A1:A2-1,100)"),
            ],
        ),
    ]
    .concat();
    let names = concat!(
        r#"<definedName name="Codes">Model!$A$1:$A$2</definedName>"#,
        r#"<definedName name="CalcCodes">INDEX(Model!$A$1:$A$2,2)</definedName>"#,
        r#"<definedName name="BadRef">Model!$A$3:$A$2</definedName>"#,
    );
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .names(names)
        .table(0, "Sales", "A1:B2")
        .table(0, "BadTable", "A3:A2")
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        vec![
            r#"formula trap: Model!F4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
        ]
    );
}

#[test]
fn coercion_checks_support_quoted_ampersand_and_unicode_sheet_names() {
    let rows = [
        row(1, &[label("A1", "0100")]),
        row(2, &[r#"<c r="A2"><v>100</v></c>"#.to_owned()]),
        row(
            4,
            &[
                formula("A4", "COUNTIF('Profit &amp; Loss'!A1:A2,100)"),
                formula("B4", "COUNTIF(A1:A2,État!C1)"),
                formula("C4", "COUNTIF([0]Model!A1:A2,100)"),
                formula("D4", "COUNTIF(A1:A2,[0]État!C1)"),
                formula("E4", "COUNTIF([0]!Codes,100)"),
                formula("F4", "COUNTIF(Model!LocalCodes,100)"),
                formula("G4", "COUNTIF(XFE1,100)"),
                formula("H4", "COUNTIF(Model!XFE1,100)"),
            ],
        ),
    ]
    .concat();
    let pl_rows = [
        row(1, &[label("A1", "0100")]),
        row(2, &[r#"<c r="A2"><v>100</v></c>"#.to_owned()]),
    ]
    .concat();
    let etat_rows = row(1, &[label("C1", "0100")]);
    let names = concat!(
        r#"<definedName name="Codes">Model!$A$1:$A$2</definedName>"#,
        r#"<definedName name="LocalCodes" localSheetId="0">Model!$A$1:$A$2</definedName>"#,
        r#"<definedName name="XFE1">Model!$A$1:$A$2</definedName>"#,
    );
    let (code, text) = Book::new()
        .sheet("Model", "", &rows)
        .sheet("Profit &amp; Loss", "", &pl_rows)
        .sheet("État", "", &etat_rows)
        .names(names)
        .audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        vec![
            r#"formula trap: Model!A4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!B4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!C4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!D4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!E4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!F4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!G4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
            r#"formula trap: Model!H4 uses COUNTIF on a criteria range with observed identifier coercion collision (100 and "0100" coerce identically)"#,
        ]
    );
}

#[test]
fn sheet_scoped_shadowing_of_trim_name_does_not_create_false_cycle() {
    let rows = [
        row(1, &[formula("A1", "ROWS(TrimCodes)")]),
        row(2, &[formula("A2", "ROWS(LocalAlias)")]),
    ]
    .concat();
    let names = concat!(
        r#"<definedName name="TrimCodes">Model!$A$1.:.$A$2</definedName>"#,
        r#"<definedName name="TrimCodes" localSheetId="0">Model!$A$1</definedName>"#,
        r#"<definedName name="LocalAlias" localSheetId="0">TrimCodes</definedName>"#,
    );
    let (code, text) = Book::new().sheet("Model", "", &rows).names(names).audited();
    assert_eq!(code, 1, "{text}");
    // Only the sheet-scoped shadowing finding fires; no false circular reference on A1 or A2.
    assert!(
        findings(&text)
            .iter()
            .all(|f| !f.contains("circular reference")),
        "{text}"
    );
}

#[test]
fn ordinary_range_with_out_of_bounds_defined_name_preserves_independent_normalisation() {
    let names = r#"<definedName name="XFE1">Model!$E$1</definedName>"#;
    let rows = [
        row(1, &[number("A1"), number("B1"), number("C1"), number("E1")]),
        row(
            2,
            &[
                formula("A2", "SUM(A1:XFE1)"),
                number("B2"),
                formula("C2", "SUM(C1:XFE1)"),
            ],
        ),
    ]
    .concat();
    let (code, text) = Book::new().sheet("Model", "", &rows).names(names).audited();
    assert_eq!(code, 1, "{text}");
    assert_eq!(
        findings(&text),
        ["hard-coded number: Model!B2 holds 1 between A2 and C2, formulas of one pattern"]
    );
}
