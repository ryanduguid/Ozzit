// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The native self-test's size is stated twice: the README's last run and
//! RELEASING.md's acceptance baseline. Both describe the same run, so they give
//! the same totals, RELEASING.md's split adds up to its total, and its generated
//! share is the number of assertions in `tools/selftest_examples.ps1`. Up to
//! 29 November 2026 the baseline still read 3,118 assertions whilst the README
//! read 3,179.

use super::read;
use ozzit::common::re;

/// The count in the pattern's first group, thousands separators removed.
fn count(text: &str, pattern: &str) -> usize {
    let found = re(pattern).captures(text).expect("a valid pattern");
    let groups = found.unwrap_or_else(|| panic!("no statement matches {pattern}"));
    groups[1].replace(',', "").parse().expect("a whole number")
}

const NUMBER: &str = r"((?:\d|,)+)";

#[test]
fn readme_and_releasing_state_the_same_self_test_run() {
    let readme = read("README.md");
    let releasing = read("RELEASING.md");
    let generated_file = read("tools/selftest_examples.ps1");

    let run = count(
        &readme,
        &format!(r"ran {NUMBER} self-test assertions with 0 failures"),
    );
    let total = count(
        &releasing,
        &format!(r"and {NUMBER} assertions run with zero failures"),
    );
    let written = count(
        &releasing,
        &format!(r"the {NUMBER} hand-written assertions"),
    );
    let generated = count(
        &releasing,
        &format!(r"and the {NUMBER} that `ozzit generate_selftest_examples` derives"),
    );
    let generated_lines = generated_file
        .lines()
        .filter(|line| line.starts_with("Near ") || line.starts_with("Same "))
        .count();

    assert_eq!(
        total, run,
        "RELEASING.md's baseline total differs from the README's run"
    );
    assert_eq!(
        written + generated,
        total,
        "RELEASING.md's split does not add up"
    );
    assert_eq!(
        generated, generated_lines,
        "RELEASING.md's generated count differs from tools/selftest_examples.ps1"
    );
}

#[test]
fn releasing_counts_the_randomised_checks_and_the_readme_s_formulas() {
    let readme = read("README.md");
    let releasing = read("RELEASING.md");
    let randomised = read("tools/excel_selftest.ps1")
        .lines()
        .filter(|line| line.trim_start().starts_with("Fuzz '"))
        .count();
    assert_eq!(
        count(&releasing, &format!(r"{NUMBER} of them randomised checks")),
        randomised,
        "RELEASING.md's randomised count differs from the Fuzz calls in tools/excel_selftest.ps1"
    );
    assert_eq!(
        count(
            &releasing,
            &format!(r"baseline is {NUMBER} formulas recalculated")
        ),
        count(
            &readme,
            &format!(r"recalculated {NUMBER} formulas in the tracked workbook")
        ),
        "RELEASING.md and the README give different formula counts"
    );
}
