// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The command-line entry point: version, usage, help and exit codes.
use std::process::Command;

fn ozzit(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ozzit"));
    command.args(args);
    command
}
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn version_names_the_crate_version() {
    let output = ozzit::dispatch(&args(&["--version"]));
    assert_eq!(output.code, 0);
    assert_eq!(output.out, [format!("ozzit {}", env!("CARGO_PKG_VERSION"))]);
    assert!(output.err.is_empty());
}

#[test]
fn help_lists_every_command_on_stdout() {
    for flag in ["--help", "-h"] {
        let output = ozzit::dispatch(&args(&[flag]));
        assert_eq!(output.code, 0);
        assert!(output.err.is_empty());
        let [usage] = output.out.as_slice() else {
            panic!("one usage block expected: {:?}", output.out)
        };
        assert!(usage.starts_with("usage: ozzit <command> [arguments]\ncommands: check_gates, "));
        assert!(usage.contains(", verify_afe, sync_afe_store, "));
    }
}

#[test]
fn an_argument_that_is_not_unicode_is_a_usage_error() {
    #[cfg(unix)]
    let argument: std::ffi::OsString = std::os::unix::ffi::OsStringExt::from_vec(vec![b'a', 0xff]);
    #[cfg(windows)]
    let argument: std::ffi::OsString = std::os::windows::ffi::OsStringExt::from_wide(&[97, 0xd800]);
    for (binary, expected) in [
        (
            env!("CARGO_BIN_EXE_ozzit"),
            "FAIL: an argument is not valid Unicode: a\u{fffd}",
        ),
        (
            env!("CARGO_BIN_EXE_build_practice_calculators"),
            "usage: build_practice_calculators (--out <path> | <path> | --force)",
        ),
    ] {
        let output = Command::new(binary)
            .args([argument.as_os_str(), "second".as_ref()])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8(output.stderr).unwrap().trim_end(),
            expected
        );
    }
}

#[test]
fn unknown_or_missing_commands_print_usage_to_stderr_with_code_2() {
    for argv in [args(&["no_such_command"]), args(&[])] {
        let output = ozzit::dispatch(&argv);
        assert_eq!(output.code, 2);
        assert!(output.out.is_empty());
        assert_eq!(output.err.len(), 1);
        assert!(output.err[0].starts_with("usage: ozzit <command> [arguments]\n"));
    }
}

#[test]
fn binary_exits_with_the_dispatch_code_and_streams() {
    let output = ozzit(&["--version"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    let newline = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("ozzit {}{newline}", env!("CARGO_PKG_VERSION"))
    );
    let output = ozzit(&[]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let usage = String::from_utf8(output.stderr).unwrap();
    assert!(usage.starts_with(&format!(
        "usage: ozzit <command> [arguments]{newline}commands: "
    )));
}

#[test]
fn afe_commands_reject_an_unsupported_output_encoding_with_code_2() {
    for command in ["verify_afe", "sync_afe_store"] {
        let output = ozzit(&[command])
            .env("PYTHONIOENCODING", "ebcdic")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8(output.stderr).unwrap().trim_end(),
            "unsupported PYTHONIOENCODING for AFE output: \"ebcdic\"; use utf-8, ascii, latin-1 or cp1252"
        );
    }
}

/// A stdout that refuses every write (Linux's `/dev/full`) makes the binary
/// fail rather than report success.
#[cfg(target_os = "linux")]
#[test]
fn an_unwritable_stdout_fails_the_run() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let status = ozzit(&["--version"]).stdout(full).status().unwrap();
    assert_eq!(status.code(), Some(1));
}

#[test]
fn a_supported_output_encoding_runs_the_afe_command_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let plain = ozzit(&["verify_afe", "ozzλ.xlsx"])
        .current_dir(dir.path())
        .env_remove("PYTHONIOENCODING")
        .output()
        .unwrap();
    let utf8 = ozzit(&["verify_afe", "ozzλ.xlsx"])
        .current_dir(dir.path())
        .env("PYTHONIOENCODING", "utf-8")
        .output()
        .unwrap();
    assert_eq!(utf8.status.code(), Some(1));
    let text = String::from_utf8([utf8.stdout.clone(), utf8.stderr.clone()].concat()).unwrap();
    assert!(text.contains("AFE problem(s) in ozzλ.xlsx"), "{text}");
    assert_eq!(utf8.status.code(), plain.status.code());
    assert_eq!(utf8.stdout, plain.stdout);
    assert_eq!(utf8.stderr, plain.stderr);
}
