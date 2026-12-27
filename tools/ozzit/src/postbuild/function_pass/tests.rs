// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate as tooling;
#[path = "../../../tests/working_capital_retirement/mod.rs"]
mod fixtures;
use fixtures::*;

mod ato;

fn absent() -> Fixture {
    let f = Fixture::absent();
    assert_eq!(
        add_to_src(&SPECS[0], &tables(&SPECS[0]), "Ratios", &f.source()).unwrap(),
        std::fs::read_to_string(root().join("src/Ratios.txt")).unwrap(),
        "Ratios.txt does not round-trip through the pass"
    );
    f
}

fn failing(stage: Step, message: &str) -> Vec<Step> {
    let f = absent();
    let before = f.snapshot();
    let source_before = std::fs::read(f.src.join("Ratios.txt")).unwrap();
    let index_before = std::fs::read(&f.index).unwrap();
    let mut calls = Vec::new();
    let mut failed = false;
    let result = run_with_steps(
        &SPECS[0],
        &f.book,
        &py::PyPath::new(&display(&f.src)),
        Some(&py::PyPath::new(&display(&f.index))),
        &mut vec![],
        &mut |step, path| {
            calls.push(step);
            if step == Step::Source {
                assert_eq!(path.file_name().unwrap(), "Ratios.txt");
            }
            if !failed && step == Step::Compile {
                assert_ne!(
                    std::fs::read(f.src.join("Ratios.txt")).unwrap(),
                    source_before
                );
                assert_eq!(std::fs::read(&f.index).unwrap(), index_before);
            }
            if !failed && step == Step::Workbook {
                assert_ne!(
                    std::fs::read(f.src.join("Ratios.txt")).unwrap(),
                    source_before
                );
                assert_ne!(std::fs::read(&f.index).unwrap(), index_before);
                assert_eq!(
                    std::fs::read(&f.book).unwrap(),
                    before.iter().find(|(p, _)| p == &f.book).unwrap().1
                );
            }
            if !failed && step == stage {
                failed = true;
                return Err(message.into());
            }
            Ok(())
        },
    );
    assert_eq!(result.unwrap_err(), message);
    assert_eq!(f.snapshot(), before);
    calls
}

mod rate_date;

#[test]
fn a_failed_source_write_restores_every_store() {
    assert_eq!(
        failing(Step::Source, "synthetic failure on the source write"),
        [Step::Source, Step::Source]
    );
}
#[test]
fn a_failed_compile_restores_every_store() {
    assert_eq!(
        failing(Step::Compile, "synthetic compilation failure"),
        [Step::Source, Step::Compile, Step::Source]
    );
}
#[test]
fn a_failed_workbook_write_restores_every_store() {
    assert_eq!(
        failing(Step::Workbook, "synthetic workbook failure"),
        [Step::Source, Step::Compile, Step::Workbook, Step::Source]
    );
}
#[test]
fn the_source_guard_accepts_the_shipped_blocks() {
    check_source_blocks(&tables(&SPECS[0]).functions).unwrap();
}
#[test]
fn the_source_guard_refuses_each_malformed_block() {
    for (block, message) in [
        (
            "\nXλ = LAMBDA(a, a &amp; b)",
            "Xλ: &amp; is already escaped in the source",
        ),
        (
            "\nXλ = LAMBDA(a, a &lt; b)",
            "Xλ: &lt; is already escaped in the source",
        ),
        (
            "\nXλ = LAMBDA(a, a &gt; b)",
            "Xλ: &gt; is already escaped in the source",
        ),
        (
            "\nXλ = LAMBDA(a,\tb)",
            "Xλ: tabs do not belong in the source",
        ),
        (
            "\nYλ = LAMBDA(a, a)",
            "Xλ: the source block does not declare it",
        ),
    ] {
        let functions = [Function {
            module: "Ratios".into(),
            name: "Xλ".into(),
            about: "about".into(),
            block: block.into(),
        }];
        assert_eq!(check_source_blocks(&functions).unwrap_err(), message);
    }
}
#[test]
fn add_to_src_needs_exactly_one_about_anchor() {
    let t = tables(&SPECS[0]);
    for (text, hits) in [(String::new(), 0), (anchor().repeat(2), 2)] {
        assert_eq!(
            add_to_src(&SPECS[0], &t, "Ratios", &text).unwrap_err(),
            format!("src/Ratios.txt: About anchor found {hits} times, expected 1")
        );
    }
}
#[test]
fn unapply_source_leaves_an_absent_module_unchanged() {
    let text = format!("{} &\n", anchor());
    assert_eq!(unapply_source(&text), text);
}
#[test]
fn add_to_src_preserves_both_module_ending_states() {
    let t = tables(&SPECS[0]);
    for ending in ["", "\n"] {
        let text = format!("{} &\nbase{ending}", anchor());
        let after = add_to_src(&SPECS[0], &t, "Ratios", &text).unwrap();
        assert_eq!(after.ends_with('\n'), text.ends_with('\n'));
        assert!(after.contains(&format!("{} &\n", t.about_row("Ratios", &t.functions[0]))));
        assert!(after.ends_with(&format!("{}{ending}", t.functions[3].block)));
    }
}
#[test]
fn level_payment_pass_reproduces_the_published_financial_module() {
    let t = tables(&SPECS[4]);
    let current = std::fs::read_to_string(root().join("src/Financial.txt")).unwrap();
    let about = lookup_about(&t.about, "Financial");
    let at = current.find(&about.anchor).unwrap();
    let indent = &current[current[..at].rfind('\n').unwrap() + 1..at];
    let heading = about.heading.as_deref().unwrap();
    let inserted = [
        "\"→¶\"".to_string(),
        format!("\"{heading}¶\""),
        t.about_row("Financial", &t.functions[0]),
        t.about_row("Financial", &t.functions[1]),
    ]
    .map(|line| format!("\n{indent}{line} &"))
    .concat();
    let mut absent = current.replacen(
        &format!("{} &{inserted}", about.anchor),
        &format!("{} &", about.anchor),
        1,
    );
    let joined = format!("{}\n\n\n{}", t.functions[0].block, t.functions[1].block);
    let start = absent.find(&joined).unwrap();
    let follower = absent.find(about.follower.as_deref().unwrap()).unwrap();
    assert!(absent[start + joined.len()..follower].trim().is_empty());
    absent.replace_range(start..follower, "");
    // HPScheduleλ calls LevelPaymentλ by name, so look for the definitions.
    assert!(
        !absent.contains("LevelPaymentλ = LAMBDA(") && !absent.contains("CorkscrewRateλ = LAMBDA(")
    );
    assert_eq!(
        add_to_src(&SPECS[4], &t, "Financial", &absent).unwrap(),
        current
    );
}
#[test]
fn payg_withholding_pass_reproduces_the_published_financial_module() {
    // BonusWithholdingλ calls PAYGWithholdingλ, and SalaryPackageλ/NovatedLeaseλ call IndividualTaxTotalλ.
    reproduces_the_module_before(&SPECS[5], "Financial", &[&SPECS[27], &SPECS[30]]);
}
/// Removing a Financial pass's About rows and blocks, then applying it, gives the
/// published module back.
fn reproduces_the_financial_module(spec: &Spec) {
    reproduces_the_module(spec, "Financial");
}

fn reproduces_the_module(spec: &Spec, module: &str) {
    reproduces_the_module_before(spec, module, &[]);
}

/// As `reproduces_the_module`, on the module with the later passes that write
/// inside this pass's rows and blocks removed first, newest first.
fn reproduces_the_module_before(spec: &Spec, module: &str, later: &[&Spec]) {
    let published = std::fs::read_to_string(root().join(format!("src/{module}.txt"))).unwrap();
    let current = later
        .iter()
        .rev()
        // Historical pass tables already emit the shorter meal-entertainment wording.
        .fold(published, |text, &s| {
            without(s, module, &text, s.stem != "meal_entertainment")
        });
    let absent = without(spec, module, &current, true);
    assert_eq!(
        add_to_src(spec, &tables(spec), module, &absent).unwrap(),
        current
    );
}

/// Remove the added rows and blocks; optionally restore the original row wording.
fn without(spec: &Spec, module: &str, current: &str, restore_wording: bool) -> String {
    let t = tables(spec);
    let about = lookup_about(&t.about, module);
    let at = current.find(&about.anchor).unwrap();
    let indent = &current[current[..at].rfind('\n').unwrap() + 1..at];
    // A pass without a heading adds its rows straight after the anchor.
    let inserted = about
        .heading
        .as_deref()
        .map_or_else(Vec::new, |h| {
            vec!["\"→¶\"".to_string(), format!("\"{h}¶\"")]
        })
        .into_iter()
        .chain(t.of(module).into_iter().map(|f| t.about_row(module, f)))
        .map(|line| format!("\n{indent}{line} &"))
        .collect::<String>();
    let mut absent = current.replacen(
        &format!("{} &{inserted}", about.anchor),
        &format!("{} &", about.anchor),
        1,
    );
    let joined = t
        .of(module)
        .iter()
        .map(|f| f.block.as_str())
        .collect::<Vec<_>>()
        .join("\n\n\n");
    let start = absent.find(&joined).unwrap();
    let follower = absent.find(about.follower.as_deref().unwrap()).unwrap();
    assert!(absent[start + joined.len()..follower].trim().is_empty());
    absent.replace_range(start..follower, "");
    for f in t.of(module) {
        assert!(
            !absent.contains(&f.name),
            "{} is still in the module",
            f.name
        );
    }
    if restore_wording {
        for (old, new) in &about.swaps {
            absent = absent.replacen(new, old, 1);
        }
    }
    absent
}

#[test]
fn finance_journals_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[6]);
}

#[test]
fn cgt_parcels_pass_reproduces_the_published_financial_module() {
    // MainResidenceCGTλ anchors its About row directly after NetCapitalGainλ.
    reproduces_the_module_before(&SPECS[7], "Financial", &[&SPECS[32]]);
}

#[test]
fn income_tax_pass_reproduces_the_published_financial_module() {
    // MainResidenceCGTλ sits between NetCapitalGainλ and INCOME TAX, ProfitAllocationλ follows IncomeTaxλ, PSIResultsTestλ follows ProfitAllocationλ, IndividualTaxTotalλ calls IncomeTaxλ, and SPECS[30] calls IndividualTaxTotalλ.
    reproduces_the_module_before(
        &SPECS[8],
        "Financial",
        &[&SPECS[22], &SPECS[27], &SPECS[30], &SPECS[31], &SPECS[32]],
    );
}

#[test]
fn div7a_min_repayment_pass_reproduces_the_published_financial_module() {
    // The schedule's row and block follow the minimum repayment's, and PSIResultsTestλ follows ProfitAllocationλ.
    reproduces_the_module_before(
        &SPECS[9],
        "Financial",
        &[&SPECS[22], &SPECS[21], &SPECS[31]],
    );
}

#[test]
fn margin_scheme_gst_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[10]);
}

#[test]
fn fbt_gross_up_pass_reproduces_the_published_financial_module() {
    // The schedule's row sits between this pass's anchor and heading, and NovatedLeaseλ calls FBTCarStatutoryλ.
    reproduces_the_module_before(
        &SPECS[11],
        "Financial",
        &[&SPECS[24], &SPECS[21], &SPECS[25], &SPECS[26], &SPECS[30]],
    );
}

#[test]
fn depreciation_pools_pass_reproduces_the_published_financial_module() {
    // The car functions' About rows sit after this pass's anchor, and NovatedLeaseλ calls FBTCarStatutoryλ.
    reproduces_the_module_before(
        &SPECS[12],
        "Financial",
        &[&SPECS[24], &SPECS[25], &SPECS[26], &SPECS[30]],
    );
}

#[test]
fn index_factor_bullet_loan_pass_reproduces_the_published_financial_module() {
    // The CPI and inflation pass anchors its About rows directly after IndexFactorλ.
    reproduces_the_module_before(&SPECS[13], "Financial", &[&SPECS[29]]);
}

#[test]
fn valuation_sensitivity_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[14]);
}

#[test]
fn check_rollup_pass_reproduces_the_published_essentials_and_utilities_modules() {
    reproduces_the_module(&SPECS[15], "Essentials");
    reproduces_the_module(&SPECS[15], "Utilities");
}

#[test]
fn ageing_difference_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[16]);
}

#[test]
fn balancing_adjustment_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[17]);
}

#[test]
fn division_296_pass_reproduces_the_published_financial_module() {
    // The projection's row and block follow the Division 296 tax's.
    reproduces_the_module_before(&SPECS[18], "Financial", &[&SPECS[23]]);
}

#[test]
fn lump_sum_arrears_pass_reproduces_the_published_financial_module() {
    // The projection and superannuation catch-up rows sit between this pass's anchor and heading.
    reproduces_the_module_before(&SPECS[19], "Financial", &[&SPECS[23], &SPECS[28]]);
}

#[test]
fn reword_about_rows_needs_each_row_exactly_once() {
    let swaps = [("a".to_string(), "b".to_string())];
    assert_eq!(reword_about_rows("xa", "src/M.txt", &swaps).unwrap(), "xb");
    assert_eq!(reword_about_rows("xb", "src/M.txt", &swaps).unwrap(), "xb");
    for text in ["x", "aa", "bb", "ab"] {
        let hits = text.matches(['a', 'b']).count();
        assert_eq!(
            reword_about_rows(text, "src/M.txt", &swaps).unwrap_err(),
            format!("src/M.txt: About row to reword found {hits} times, expected 1")
        );
    }
}

#[test]
fn income_tests_pass_reproduces_the_published_financial_module() {
    // The car functions' About swap rewords a row this pass rewrote, IndividualTaxTotalλ calls IncomeTestλ, and SPECS[30] calls both.
    reproduces_the_module_before(
        &SPECS[20],
        "Financial",
        &[&SPECS[24], &SPECS[25], &SPECS[26], &SPECS[27], &SPECS[30]],
    );
}

#[test]
fn div7a_schedule_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[21]);
}

#[test]
fn profit_allocation_pass_reproduces_the_published_financial_module() {
    // PSIResultsTestλ anchors its About row directly after ProfitAllocationλ.
    reproduces_the_module_before(&SPECS[22], "Financial", &[&SPECS[31]]);
}

#[test]
fn division_296_projection_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[23]);
}

#[test]
fn fbt_car_pass_reproduces_the_published_financial_module() {
    // The termination pay rows and blocks sit before the same follower, and NovatedLeaseλ calls FBTCarStatutoryλ.
    reproduces_the_module_before(
        &SPECS[24],
        "Financial",
        &[&SPECS[25], &SPECS[26], &SPECS[30]],
    );
}

#[test]
fn termination_pay_pass_reproduces_the_published_financial_module() {
    // The meal entertainment rows and blocks sit before the same follower, after this pass's.
    reproduces_the_module_before(&SPECS[25], "Financial", &[&SPECS[26]]);
}

#[test]
fn meal_entertainment_pass_reproduces_the_published_financial_module() {
    // The FBT and salary packaging pass anchors its About rows directly after FBTMealActualλ.
    reproduces_the_module_before(&SPECS[26], "Financial", &[&SPECS[30]]);
}

#[test]
fn bonus_and_tax_total_pass_reproduces_the_published_financial_module() {
    // SalaryPackageλ and NovatedLeaseλ call IndividualTaxTotalλ.
    reproduces_the_module_before(&SPECS[27], "Financial", &[&SPECS[30]]);
}

#[test]
fn super_catch_up_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[28]);
}

#[test]
fn cpi_inflation_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[29]);
}

#[test]
fn commercial_fbt_packaging_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[30]);
}

#[test]
fn psi_results_test_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[31]);
}

#[test]
fn main_residence_cgt_pass_reproduces_the_published_financial_module() {
    reproduces_the_financial_module(&SPECS[32]);
}

#[test]
fn recovery_rate_pass_reproduces_the_published_ratios_module() {
    reproduces_the_module(&SPECS[33], "Ratios");
}
