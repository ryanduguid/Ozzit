// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Every postbuild pass reports "already applied" on the committed workbook,
//! `src/` and functions.csv, and leaves all three byte for byte unchanged.
use std::path::Path;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
    }
}

fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for name in ["ozzit.xlsx", "functions.csv"] {
        out.push((name.to_string(), std::fs::read(dir.join(name)).unwrap()));
    }
    let mut src = std::fs::read_dir(dir.join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    src.sort();
    for path in src {
        out.push((path.display().to_string(), std::fs::read(path).unwrap()));
    }
    out
}

/// The passes that take the workbook, `src/` and functions.csv, in run order.
const FUNCTION_PASSES: [&str; 35] = [
    "aasb16_leases",
    "rate_date_helpers",
    "working_capital_days",
    "ato_benchmarks_rate_lookup",
    "variance_fy_periods",
    "level_payment_corkscrew_rate",
    "payg_withholding",
    "finance_journals",
    "cgt_parcels",
    "income_tax",
    "div7a_min_repayment",
    "margin_scheme_gst",
    "fbt_gross_up",
    "depreciation_pools",
    "index_factor_bullet_loan",
    "valuation_sensitivity",
    "check_rollup",
    "ageing_difference",
    "balancing_adjustment",
    "division_296",
    "lump_sum_arrears",
    "income_tests",
    "div7a_schedule",
    "profit_allocation",
    "division_296_projection",
    "fbt_car",
    "termination_pay",
    "meal_entertainment",
    "bonus_and_tax_total",
    "super_catch_up",
    "cpi_inflation",
    "commercial_fbt_packaging",
    "psi_results_test",
    "main_residence_cgt",
    "recovery_rate",
];

#[test]
fn every_pass_is_already_applied_to_the_committed_workbook() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(root.join("ozzit.xlsx"), dir.path().join("ozzit.xlsx")).unwrap();
    std::fs::copy(root.join("functions.csv"), dir.path().join("functions.csv")).unwrap();
    copy_dir(&root.join("src"), &dir.path().join("src"));
    let before = snapshot(dir.path());
    let book = dir.path().join("ozzit.xlsx").display().to_string();
    let src = dir.path().join("src").display().to_string();
    let index = dir.path().join("functions.csv").display().to_string();
    for (pass, args) in [
        ("cover_label", vec![book.clone()]),
        ("sheet_names", vec![book.clone()]),
        ("remove_residue", vec![book.clone()]),
        ("workbook_palette", vec![book.clone()]),
        ("help_links", vec![book.clone(), src.clone()]),
        ("fy27_help_text", vec![book.clone(), src.clone()]),
        ("gst_help_text", vec![book.clone(), src.clone()]),
        ("strip_revision_history", vec![book.clone(), src.clone()]),
        ("help_corrections", vec![book.clone(), src.clone()]),
    ]
    .into_iter()
    .chain(FUNCTION_PASSES.map(|pass| (pass, vec![book.clone(), src.clone(), index.clone()])))
    {
        let mut argv = vec![pass.to_string()];
        argv.extend(args);
        for _ in 0..2 {
            let output = ozzit::dispatch(&argv);
            assert_eq!(output.code, 0, "{pass}: {:?} {:?}", output.out, output.err);
            assert!(
                output.out.iter().any(|l| l.contains("already")),
                "{pass}: {:?}",
                output.out
            );
            assert!(before == snapshot(dir.path()), "{pass} changed a store");
        }
    }
}

#[test]
fn index_rows_read_as_dictreader_does() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(root.join("ozzit.xlsx"), dir.path().join("ozzit.xlsx")).unwrap();
    copy_dir(&root.join("src"), &dir.path().join("src"));
    let book = dir.path().join("ozzit.xlsx").display().to_string();
    let src = dir.path().join("src").display().to_string();
    let index = dir.path().join("index.csv");
    let run = |pass: &str| {
        let argv = [pass, &book, &src, &index.display().to_string()].map(String::from);
        ozzit::dispatch(&argv).code
    };
    let header = "module,previous_name,signature,description,function\n";
    // A short row leaves its function as None, which Python cannot sort: nothing is written.
    let short = format!("{header}Financial,,Sig,Desc\n");
    std::fs::write(&index, &short).unwrap();
    assert_eq!(run("aasb16_leases"), 1);
    assert_eq!(std::fs::read_to_string(&index).unwrap(), short);
    // An explicitly empty function sorts first and is written back.
    std::fs::write(&index, format!("{header}Financial,,Sig,Desc,\n")).unwrap();
    assert_eq!(run("aasb16_leases"), 0);
    // A blank first record is DictReader's (empty) header, so the stores disagree.
    let committed = std::fs::read(root.join("functions.csv")).unwrap();
    std::fs::write(&index, [b"\n".as_slice(), &committed].concat()).unwrap();
    assert_eq!(run("working_capital_days"), 1);
    std::fs::write(&index, [&committed, b"\n\n".as_slice()].concat()).unwrap();
    assert_eq!(run("working_capital_days"), 0);
}

#[test]
fn the_hue_remap_matches_python_colorsys() {
    use ozzit::postbuild::workbook_palette::hue_map;
    // Python: workbook_palette.hue_map on each input.
    for (input, expected) in [
        ("3F656F", Some("624C59")),
        ("66A1AF", Some("9B7A8D")),
        ("D7876B", Some("ADA095")),
        ("888888", None),
        ("FF0000", None),
    ] {
        assert_eq!(hue_map(input).as_deref(), expected, "{input}");
    }
}

#[test]
fn a_missing_part_is_a_key_error_and_a_repeated_sheet_keeps_its_last_target() {
    use ozzit::{archive::Parts, postbuild};
    let mut parts = Parts::new();
    assert_eq!(
        postbuild::part(&parts, "xl/workbook.xml").unwrap_err(),
        "'xl/workbook.xml'"
    );
    parts.insert(
        "xl/workbook.xml".into(),
        br#"<sheets><sheet name="A" r:id="rId1"/><sheet name="B" r:id="rId2"/><sheet name="A" r:id="rId3"/></sheets>"#.to_vec(),
    );
    parts.insert(
        "xl/_rels/workbook.xml.rels".into(),
        concat!(
            r#"<Relationship Id="rId1" Target="worksheets/sheet1.xml"/>"#,
            r#"<Relationship Id="rId2" Target="worksheets/sheet2.xml"/>"#,
            r#"<Relationship Id="rId3" Target="worksheets/sheet3.xml"/>"#,
        )
        .as_bytes()
        .to_vec(),
    );
    assert_eq!(
        postbuild::sheet_targets(&parts).unwrap(),
        [
            ("A".to_owned(), "xl/worksheets/sheet3.xml".to_owned()),
            ("B".to_owned(), "xl/worksheets/sheet2.xml".to_owned()),
        ]
    );
}
