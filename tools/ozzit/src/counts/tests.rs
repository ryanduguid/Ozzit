// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn a_git_command_that_gives_no_output_says_why() {
    let exited = |code, stdout: &str, stderr: &str| Dump::Exited {
        code,
        stdout: stdout.into(),
        stderr: stderr.into(),
    };
    assert_eq!(
        git_output("git tag", exited(0, "v1.0.0\n", "")),
        Ok("v1.0.0\n".into())
    );
    assert_eq!(
        git_output(
            "git tag",
            exited(128, "", "fatal: not a git repository\nmore")
        ),
        Err("git tag exited 128: fatal: not a git repository".into())
    );
    assert_eq!(
        git_output("git tag", Dump::NotFound),
        Err("git is not installed".into())
    );
    assert_eq!(
        git_output("git ls-files -z", Dump::TimedOut),
        Err("git ls-files -z took longer than 30 seconds".into())
    );
}
