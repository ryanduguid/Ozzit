// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Physical cache command refusals that never reach a process launcher.
use std::process::Command;

fn refusal(dir: &std::path::Path, args: &[&str], expected: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_ozzit"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        expected
    );
    assert_eq!(output.stderr, b"");
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
}

#[test]
fn an_explicit_missing_workbook_is_a_physical_command_refusal() {
    let dir = tempfile::tempdir().unwrap();
    refusal(
        dir.path(),
        &["verify_cache", "missing.xlsx"],
        "FAIL: no such workbook: missing.xlsx\n",
    );
}

#[test]
fn the_default_missing_workbook_is_a_physical_command_refusal() {
    let dir = tempfile::tempdir().unwrap();
    refusal(
        dir.path(),
        &["verify_cache"],
        "FAIL: no such workbook: ozzit.xlsx\n",
    );
}

#[test]
fn a_second_workbook_is_refused_rather_than_ignored() {
    for command in ["verify_cache", "refresh_cache"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ozzit"))
            .args([command, "missing.xlsx", "second.xlsx"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, b"");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap().trim_end(),
            format!("FAIL: usage: ozzit {command} [workbook]")
        );
    }
}

#[cfg(unix)]
#[test]
fn an_unusable_temporary_directory_fails_before_excel_is_driven() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("book.xlsx"), b"workbook").unwrap();
    let missing = dir.path().join("missing");
    let output = Command::new(env!("CARGO_BIN_EXE_ozzit"))
        .current_dir(dir.path())
        .args(["verify_cache", "book.xlsx"])
        .env("TMPDIR", &missing)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.starts_with("FAIL: No such file or directory (os error 2)")
            && stdout.contains(&missing.display().to_string()),
        "{stdout}"
    );
    assert_eq!(output.stderr, b"");
    assert!(!missing.exists());
}
