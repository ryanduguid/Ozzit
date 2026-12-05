// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text_inputs() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("src")).unwrap();
    for module in ozzit::formula::MODULES {
        let name = format!("src/{module}.txt");
        fs::copy(repo().join(&name), temp.path().join(name)).unwrap();
    }
    fs::copy(
        repo().join("release/workbook-source.json"),
        temp.path().join("layout.json"),
    )
    .unwrap();
    temp
}

fn invoke(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ozzit"))
        .current_dir(dir)
        .arg("workbook_source")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn clean_text_inputs_regenerate_the_shipped_bytes_and_round_trip() {
    let temp = text_inputs();
    let dir = temp.path();
    let build = ["build", "layout.json", "src", "result.xlsx"];
    let result = invoke(dir, &build);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(dir.join("result.xlsx")).unwrap();
    assert!(
        bytes == fs::read(repo().join("ozzit.xlsx")).unwrap(),
        "regenerated workbook differs"
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(repo().join("release/workbook-base.json")).unwrap())
            .unwrap();
    assert_eq!(manifest["sha256"], ozzit::common::sha256_hex(&bytes));
    assert!(
        !invoke(dir, &build).status.success(),
        "must refuse an existing output"
    );
    assert!(bytes == fs::read(dir.join("result.xlsx")).unwrap());
    let snapshot = invoke(dir, &["capture", "result.xlsx", "src", "recaptured.json"]);
    assert!(
        snapshot.status.success(),
        "{}",
        String::from_utf8_lossy(&snapshot.stderr)
    );
    assert!(
        fs::read(dir.join("layout.json")).unwrap()
            == fs::read(dir.join("recaptured.json")).unwrap(),
        "baseline capture drifted"
    );
}

#[test]
fn stale_formulas_and_invalid_layouts_leave_no_workbook() {
    let temp = text_inputs();
    let dir = temp.path();
    let changed = dir.join("src/Financial.txt");
    let original = fs::read_to_string(&changed).unwrap();
    let modified = original.replacen("LAMBDA(", "LAMBDA(InspectedParameter,", 1);
    assert_ne!(original, modified);
    fs::write(changed, modified).unwrap();
    let build = ["build", "layout.json", "src", "changed.xlsx"];
    let stale = invoke(dir, &build);
    assert_eq!(stale.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&stale.stderr).contains("changed: capture the verified workbook")
    );
    assert!(!dir.join("changed.xlsx").exists());
    fs::write(dir.join("layout.json"), r#"{"afe":[],"parts":{}}"#).unwrap();
    let result = invoke(dir, &build);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing AFE files"));
    assert!(!dir.join("changed.xlsx").exists());
}

#[test]
fn recorded_windows_spills_match_the_shared_compatibility_cases() {
    let cases = fs::read(repo().join("tools/compatibility-cases.json")).unwrap();
    let evidence: Value = serde_json::from_slice(
        &fs::read(repo().join("docs/compatibility-windows-2026-11-23.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(evidence["cases_sha256"], ozzit::common::sha256_hex(&cases));
    for (field, path) in [
        ("workbook_sha256", "ozzit.xlsx"),
        ("helper_sha256", "tools/excel_eval_formulas.ps1"),
        (
            "evidence_helper_sha256",
            "tools/excel_eval_formulas_verified.ps1",
        ),
    ] {
        let committed = Command::new("git")
            .current_dir(repo())
            .args([
                "show",
                &format!("4db806839abc83466f575807c275b6182bb558c5:{path}"),
            ])
            .output()
            .unwrap();
        assert!(
            committed.status.success(),
            "missing historical input {path}"
        );
        assert_eq!(
            evidence[field],
            ozzit::common::sha256_hex(&committed.stdout)
        );
    }
    let cases: Vec<Value> = serde_json::from_slice(&cases).unwrap();
    let office = fs::read_to_string(repo().join("tools/excel_compatibility.ts")).unwrap();
    let embedded = office
        .split_once("const probes: ProbeCase[] = ")
        .unwrap()
        .1
        .split_once(';')
        .unwrap()
        .0;
    assert_eq!(serde_json::from_str::<Vec<Value>>(embedded).unwrap(), cases);
    assert_eq!(cases.len(), 4);
    assert_eq!(evidence["results"].as_object().unwrap().len(), cases.len());
    for case in cases {
        let id = case["id"].as_str().unwrap();
        assert_eq!(evidence["results"][id], case["expected"], "{id}");
    }
}

fn run(args: &[&str]) -> ozzit::common::Output {
    let args = args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    ozzit::workbook_source::command(&args)
}

fn path(dir: &Path, name: &str) -> String {
    dir.join(name).display().to_string()
}

/// Build from an edited copy of the layout and return the refusal, checking
/// that no workbook was written.
fn refused_build(dir: &Path, edit: impl FnOnce(&mut Value)) -> String {
    let mut layout: Value =
        serde_json::from_slice(&fs::read(dir.join("layout.json")).unwrap()).unwrap();
    edit(&mut layout);
    fs::write(dir.join("edited.json"), layout.to_string()).unwrap();
    let output = run(&[
        "build",
        &path(dir, "edited.json"),
        &path(dir, "src"),
        &path(dir, "edited.xlsx"),
    ]);
    assert_eq!(output.code, 1);
    assert!(!dir.join("edited.xlsx").exists());
    output.err.join("\n")
}

/// Replace the workbook part's text in a layout with `edit` of it.
fn edit_book(layout: &mut Value, edit: impl FnOnce(&str) -> String) {
    let rows = &mut layout["parts"]["xl/workbook.xml"];
    let book: String = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    *rows = serde_json::json!([edit(&book)]);
}

const FIRST: &str = r#"<definedName name="oz.AboutDatesλ""#;

/// The first defined name's element, and its `hash:mask` body.
fn first_name(book: &str) -> (&str, &str) {
    let start = book.find(FIRST).unwrap();
    let end = start + book[start..].find("</definedName>").unwrap() + "</definedName>".len();
    let element = &book[start..end];
    let body = &element[element.find('>').unwrap() + 1..element.len() - "</definedName>".len()];
    (element, body)
}

fn with_mask(book: &str, mask: &str) -> String {
    let (_, body) = first_name(book);
    let hash = body.split_once(':').unwrap().0;
    book.replacen(body, &format!("{hash}:{mask}"), 1)
}

type Edit = Box<dyn FnOnce(&mut Value)>;

fn afe_files(layout: &mut Value) -> &mut Vec<Value> {
    layout["afe"]["files"].as_array_mut().unwrap()
}

#[test]
fn malformed_formula_layouts_are_refused() {
    let temp = text_inputs();
    let dir = temp.path();
    let source = ozzit::compiler::compile_sources(&dir.join("src"))
        .unwrap()
        .into_iter()
        .find(|c| c.name == "oz.AboutDatesλ")
        .map(|c| ozzit::formula::tight(&c.stored))
        .unwrap();
    let quote = source.find('"').unwrap() + 1;
    let split_literal = format!("{quote} {}", source.len() - quote);
    let cases: Vec<(Edit, String)> = vec![
        (
            Box::new(|l| edit_book(l, |b| with_mask(b, "x"))),
            "FAIL: invalid formula layout".into(),
        ),
        (
            Box::new(|l| edit_book(l, |b| with_mask(b, "1"))),
            "FAIL: incomplete formula layout".into(),
        ),
        (
            Box::new(|l| edit_book(l, |b| with_mask(b, "1x"))),
            "FAIL: unexpected formula layout character".into(),
        ),
        (
            Box::new(move |l| edit_book(l, |b| with_mask(b, &split_literal))),
            "FAIL: layout changes the formula for oz.AboutDatesλ".into(),
        ),
    ];
    for (edit, expected) in cases {
        assert_eq!(refused_build(dir, edit), expected);
    }
}

#[test]
fn defined_names_that_differ_from_the_sources_are_refused() {
    let temp = text_inputs();
    let dir = temp.path();
    let cases: Vec<(Edit, String)> = vec![
        (
            Box::new(|l| {
                edit_book(l, |b| {
                    let element = first_name(b).0;
                    b.replacen(element, &element.repeat(2), 1)
                });
            }),
            "FAIL: unexpected or duplicate defined name oz.AboutDatesλ".into(),
        ),
        (
            Box::new(|l| {
                edit_book(l, |b| {
                    b.replacen(
                        r#"comment="Displays this module's"#,
                        r#"comment="Shows this module's"#,
                        1,
                    )
                });
            }),
            "FAIL: oz.AboutDatesλ comment differs from the source header".into(),
        ),
        (
            Box::new(|l| {
                edit_book(l, |b| {
                    let body = first_name(b).1;
                    b.replacen(body, body.split_once(':').unwrap().0, 1)
                });
            }),
            "FAIL: missing formula layout for oz.AboutDatesλ".into(),
        ),
        (
            Box::new(|l| edit_book(l, |b| b.replacen(first_name(b).0, "", 1))),
            "FAIL: source name oz.AboutDatesλ missing from workbook layout".into(),
        ),
    ];
    for (edit, expected) in cases {
        assert_eq!(refused_build(dir, edit), expected);
    }
}

#[test]
fn layouts_with_wrong_afe_modules_or_parts_are_refused() {
    let temp = text_inputs();
    let dir = temp.path();
    let cases: Vec<(Edit, String)> = vec![
        (
            Box::new(|l| {
                let rows = &mut l["parts"]["customXml/item1.xml"];
                *rows = serde_json::json!(["<AFEJSONBlob/>"]);
            }),
            "FAIL: expected exactly one AFE payload".into(),
        ),
        (
            Box::new(|l| afe_files(l).retain(|f| f["path"] != "/projects/Dates")),
            "FAIL: missing AFE module Dates".into(),
        ),
        (
            Box::new(|l| {
                let files = afe_files(l);
                let dates = files
                    .iter()
                    .find(|f| f["path"] == "/projects/Dates")
                    .cloned();
                files.push(dates.unwrap());
            }),
            "FAIL: duplicate AFE module Dates".into(),
        ),
        (
            Box::new(|l| {
                let files = afe_files(l);
                let dates = files.iter_mut().find(|f| f["path"] == "/projects/Dates");
                dates.unwrap()["text"] = "stale".into();
            }),
            "FAIL: duplicate source text for Dates".into(),
        ),
        (
            Box::new(|l| l["parts"]["../outside.xml"] = serde_json::json!(["<x/>"])),
            "FAIL: invalid XML part name: ../outside.xml".into(),
        ),
        (
            Box::new(|l| {
                l["parts"]
                    .as_object_mut()
                    .unwrap()
                    .shift_remove("customXml/item1.xml");
            }),
            "FAIL: missing workbook or AFE part".into(),
        ),
    ];
    for (edit, expected) in cases {
        assert_eq!(refused_build(dir, edit), expected);
    }
}

#[test]
fn unusable_arguments_and_inputs_are_refused() {
    let temp = text_inputs();
    let dir = temp.path();
    let usage = run(&["build", "layout.json"]);
    assert_eq!(usage.code, 1);
    assert_eq!(
        usage.err,
        ["usage: ozzit workbook_source <build|capture> <input> <src dir> <new output>"]
    );
    let mode = run(&["check", "layout.json", "src", "out.xlsx"]);
    assert_eq!(mode.code, 1);
    assert_eq!(mode.err, ["FAIL: expected build or capture"]);
    fs::write(dir.join("broken.json"), "{").unwrap();
    let broken = run(&[
        "build",
        &path(dir, "broken.json"),
        &path(dir, "src"),
        &path(dir, "out.xlsx"),
    ]);
    assert_eq!(broken.code, 1);
    assert!(
        broken.err[0].starts_with("FAIL: EOF while parsing"),
        "{:?}",
        broken.err
    );
    assert!(!dir.join("out.xlsx").exists());
}

/// Capture `bytes` written as a workbook, returning the refusal.
fn refused_capture(dir: &Path, bytes: &[u8]) -> String {
    fs::write(dir.join("input.xlsx"), bytes).unwrap();
    let output = run(&[
        "capture",
        &path(dir, "input.xlsx"),
        &path(dir, "src"),
        &path(dir, "captured.json"),
    ]);
    assert_eq!(output.code, 1);
    assert!(!dir.join("captured.json").exists());
    output.err.join("\n")
}

fn rewritten(
    parts: &ozzit::archive::Parts,
    name: &str,
    edit: impl FnOnce(&str) -> String,
) -> Vec<u8> {
    let mut parts = parts.clone();
    let text = String::from_utf8(parts[name].clone()).unwrap();
    parts.insert(name.to_owned(), edit(&text).into_bytes());
    ozzit::archive::deterministic_bytes(&parts).unwrap()
}

/// The workbook built from the shipped layout, as `built.xlsx`.
fn built(dir: &Path) -> Vec<u8> {
    let built = run(&[
        "build",
        &path(dir, "layout.json"),
        &path(dir, "src"),
        &path(dir, "built.xlsx"),
    ]);
    assert_eq!(built.code, 0, "{:?}", built.err);
    fs::read(dir.join("built.xlsx")).unwrap()
}

#[test]
fn captures_refuse_archives_that_do_not_round_trip() {
    let temp = text_inputs();
    let dir = temp.path();
    let bytes = built(dir);

    // A ZIP comment survives reading but not the deterministic rebuild.
    let mut commented = bytes.clone();
    let at = commented.len() - 2;
    commented.splice(at.., [1, 0, b'!']);
    assert_eq!(
        refused_capture(dir, &commented),
        "FAIL: capture did not regenerate the input workbook byte for byte"
    );

    // Two members renamed to one name.
    let mut pair = ozzit::archive::Parts::new();
    pair.insert("xl/a.xml".into(), b"<a/>".to_vec());
    pair.insert("xl/b.xml".into(), b"<b/>".to_vec());
    let pair = ozzit::archive::deterministic_bytes(&pair).unwrap();
    let mut duplicated = Vec::with_capacity(pair.len());
    let mut rest = &pair[..];
    while let Some(at) = rest.windows(8).position(|w| w == b"xl/b.xml") {
        duplicated.extend_from_slice(&rest[..at]);
        duplicated.extend_from_slice(b"xl/a.xml");
        rest = &rest[at + 8..];
    }
    duplicated.extend_from_slice(rest);
    assert_eq!(
        refused_capture(dir, &duplicated),
        "FAIL: duplicate ZIP member"
    );
}

#[test]
fn captures_refuse_contents_that_differ_from_the_sources() {
    let temp = text_inputs();
    let dir = temp.path();
    let bytes = built(dir);
    let (parts, _) = ozzit::archive::read_inventory(&dir.join("built.xlsx")).unwrap();
    let afe = "customXml/item1.xml";
    let twice = rewritten(&parts, afe, |xml| {
        let blob = std::str::from_utf8(ozzit::afe::find_blob(xml.as_bytes()).unwrap()).unwrap();
        format!("{xml}<!--{blob}-->")
    });
    assert_eq!(
        refused_capture(dir, &twice),
        "FAIL: expected exactly one AFE payload"
    );

    let changed = rewritten(&parts, "xl/workbook.xml", |xml| {
        let start = xml.find(FIRST).unwrap();
        let at = start + xml[start..].find("LAMBDA").unwrap();
        format!("{}LAMBDX{}", &xml[..at], &xml[at + 6..])
    });
    assert_eq!(
        refused_capture(dir, &changed),
        "FAIL: oz.AboutDatesλ differs from the compiled source"
    );

    let module = dir.join("src/Dates.txt");
    let text = fs::read_to_string(&module).unwrap();
    fs::write(&module, format!("{text}\n")).unwrap();
    assert_eq!(
        refused_capture(dir, &bytes),
        "FAIL: AFE module Dates differs from src/"
    );
}
