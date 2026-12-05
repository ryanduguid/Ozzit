// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The release command end to end in an owned Git checkout, run by a copy of the
//! binary inside it so the checkout is the repository it finds.
use ozzit::{native_evidence::sha256, pyjson::Json, release};
use std::{fs, path::Path, process::Command};

struct Checkout {
    _dir: tempfile::TempDir,
    root: std::path::PathBuf,
    exe: std::path::PathBuf,
}

impl Checkout {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir(root.join("empty-hooks")).unwrap();
        let exe = root
            .join("bin")
            .join(Path::new(env!("CARGO_BIN_EXE_ozzit")).file_name().unwrap());
        fs::copy(env!("CARGO_BIN_EXE_ozzit"), &exe).unwrap();
        let checkout = Self {
            _dir: dir,
            root,
            exe,
        };
        checkout.git(&["init", "--quiet"]);
        fs::write(checkout.root.join(".gitignore"), "/bin/\n").unwrap();
        fs::write(checkout.root.join("ozzit.xlsx"), b"not a workbook\n").unwrap();
        for name in ["LICENSE", "NOTICE"] {
            fs::write(checkout.root.join(name), format!("Fixture {name}\n")).unwrap();
        }
        checkout.commit();
        let workbook = checkout.root.join("ozzit.xlsx");
        let text = |value: String| Json::str_obj(&value);
        let base = Json::Object(vec![
            (
                "git_blob_sha1".into(),
                text(release::git_blob_sha1(&workbook).unwrap()),
            ),
            ("last_workbook_commit".into(), text(checkout.head())),
            ("path".into(), text("ozzit.xlsx".into())),
            ("schema".into(), Json::Int(1.into())),
            ("sha256".into(), text(sha256(&workbook).unwrap())),
            ("size".into(), Json::Int(15.into())),
        ]);
        let manifest = checkout.root.join(release::BASE_MANIFEST);
        fs::create_dir(manifest.parent().unwrap()).unwrap();
        fs::write(manifest, release::canonical_json(&base)).unwrap();
        checkout.commit();
        checkout
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(["-c", "maintenance.auto=false", "-c"])
            .arg(format!(
                "core.hooksPath={}",
                self.root.join("empty-hooks").display()
            ))
            .args(args)
            .current_dir(&self.root)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}");
        String::from_utf8(output.stdout).unwrap().trim().into()
    }

    fn commit(&self) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "-m", "fixture"]);
    }

    fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    /// The exit code and the one stderr line, run from outside the checkout.
    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let output = Command::new(&self.exe)
            .arg("prepare_release_bundle")
            .args(args)
            .current_dir(self.root.parent().unwrap())
            .output()
            .unwrap();
        assert_eq!(output.stdout, b"");
        let stderr = String::from_utf8(output.stderr).unwrap();
        (output.status.code(), stderr.trim_end().into())
    }

    fn bundle(&self, name: &str, files: &[&str]) {
        let bundle = self.root.parent().unwrap().join(name);
        fs::create_dir(&bundle).unwrap();
        for file in files {
            fs::write(bundle.join(file), b"").unwrap();
        }
    }
}

#[test]
fn the_release_command_checks_its_own_checkout_before_each_subcommand() {
    let checkout = Checkout::new();
    let refused = |message: &str| (Some(1), format!("ERROR: {message}"));

    fs::write(checkout.root.join("untracked.txt"), b"").unwrap();
    assert_eq!(
        checkout.run(&["verify", "--bundle", "absent"]),
        refused("candidate checkout must be clean before staging a release bundle")
    );
    fs::remove_file(checkout.root.join("untracked.txt")).unwrap();

    checkout.bundle("legacy", &["SHA256SUMS", "ozzit.xlsx", "provenance.json"]);
    assert_eq!(
        checkout.run(&["verify", "--bundle", "legacy"]),
        refused("verify older bundles with the tool from their own tag")
    );
    let current = [
        "LICENSE",
        "NOTICE",
        "SHA256SUMS",
        "ozzit.xlsx",
        "provenance.json",
    ];
    checkout.bundle("current", &current);
    assert_eq!(
        checkout.run(&["verify", "--bundle", "current"]),
        refused("SHA256SUMS must use canonical LF-terminated lines")
    );

    // Staging reaches the gates, which run as this binary and refuse the fixture workbook.
    let (code, error) = checkout.run(&["create", "--version", "3.2.0", "--output", "new"]);
    assert_eq!(code, Some(1));
    assert!(
        error.starts_with(&format!(
            "ERROR: {} failed with exit code ",
            release::GATE_COMMANDS[0]
        )),
        "{error}"
    );
    assert!(!checkout.root.parent().unwrap().join("new").exists());
}

#[test]
fn a_binary_outside_any_checkout_uses_the_working_directory() {
    let checkout = Checkout::new();
    let elsewhere = tempfile::tempdir().unwrap();
    let exe = elsewhere.path().join(checkout.exe.file_name().unwrap());
    fs::copy(&checkout.exe, &exe).unwrap();
    fs::write(checkout.root.join("untracked.txt"), b"").unwrap();
    let output = Command::new(&exe)
        .args(["prepare_release_bundle", "verify", "--bundle", "absent"])
        .current_dir(&checkout.root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim_end(),
        "ERROR: candidate checkout must be clean before staging a release bundle"
    );
}
