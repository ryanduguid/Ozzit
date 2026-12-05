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

#[test]
fn only_the_sweep_phrases_need_fancy_regex_and_they_run_through_any_text() {
    // fancy-regex hands a pattern with no lookaround, backreference or atomic
    // group wholly to `regex`, which cannot fail whilst matching.
    let fancy = ["(?=", "(?!", "(?<=", "(?<!", "(?>", "\\1", "\\k<"];
    for (_, _, _, pattern) in STATEMENTS {
        assert!(!fancy.iter().any(|f| pattern.contains(f)), "{pattern}");
    }
    // The sweep phrases add 2 fixed-width lookbehinds to such a pattern.
    let text =
        "x1 native functions -2 help tables .3 names ".repeat(10_000) + "4 help tables 5 names";
    for pattern in [SIZE_PHRASE, HELP_PHRASE] {
        let found = re(pattern)
            .captures_iter(&text)
            .map(|found| found.map(|c| c.name("n").unwrap().as_str().to_owned()))
            .collect::<std::result::Result<Vec<_>, _>>();
        let expected = if pattern == SIZE_PHRASE { "5" } else { "4" };
        assert_eq!(found.unwrap(), [expected]);
    }
}
