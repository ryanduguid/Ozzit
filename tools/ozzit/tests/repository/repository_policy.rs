// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Repository policy: contributor guidance, the verify workflow's commands,
//! Dependabot, the type-check pin, `.editorconfig`, the README, the workbook's
//! creator, the release-attestation workflow and `CITATION.cff`.
//!
//! The attestation workflow and the citation parse as YAML 1.2, in which
//! duplicate keys and invalid YAML are errors. Complete signatures on the
//! Python tools are `mypy.ini`'s `disallow_untyped_defs`.
use super::{json, parts, read_raw, root, search, spaced};
use ozzit::{common, py};
use saphyr::{LoadableYamlNode, Yaml};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::Command;

const VERIFY_WORKFLOW: &str = ".github/workflows/verify.yml";

const EXPECTED_VERIFY_COMMANDS: [&str; 23] = [
    "python -m pip install --only-binary ':all:' --require-hashes --requirement requirements-ruff.txt",
    "python -m ruff check .",
    "python -m pip install --only-binary ':all:' --require-hashes --requirement requirements-mypy.txt",
    "python -m mypy --config-file mypy.ini",
    "curl --proto '=https' --proto-redir '=https' -sSLO https://github.com/koalaman/shellcheck/releases/download/v0.11.0/shellcheck-v0.11.0.linux.x86_64.tar.xz && echo \"8c3be12b05d5c177a04c29e3c78ce89ac86f1595681cab149b65b97c4e227198  shellcheck-v0.11.0.linux.x86_64.tar.xz\" | sha256sum --check && tar -xJf shellcheck-v0.11.0.linux.x86_64.tar.xz shellcheck-v0.11.0/shellcheck",
    "curl --proto '=https' --proto-redir '=https' -sSLO https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz && echo \"8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8  actionlint_1.7.12_linux_amd64.tar.gz\" | sha256sum --check && tar -xzf actionlint_1.7.12_linux_amd64.tar.gz actionlint",
    "./actionlint -shellcheck ./shellcheck-v0.11.0/shellcheck",
    "python -m unittest discover -s tools/tests -v",
    "rustup toolchain install",
    "cargo fmt --manifest-path tools/ozzit/Cargo.toml --check",
    "cargo clippy --locked --manifest-path tools/ozzit/Cargo.toml --all-targets -- -D warnings",
    "cargo fetch --locked --manifest-path tools/ozzit/fuzz/Cargo.toml",
    "cargo test --locked --manifest-path tools/ozzit/Cargo.toml",
    "tools/ozzit/target/debug/ozzit verify_workbook ozzit.xlsx",
    "tools/ozzit/target/debug/ozzit verify_sources ozzit.xlsx src",
    "tools/ozzit/target/debug/ozzit verify_signatures src",
    "tools/ozzit/target/debug/ozzit verify_previous_names functions.csv",
    "tools/ozzit/target/debug/ozzit verify_index ozzit.xlsx src functions.csv",
    "tools/ozzit/target/debug/ozzit verify_cover ozzit.xlsx functions.csv CHANGELOG.md",
    "tools/ozzit/target/debug/ozzit verify_counts",
    "tools/ozzit/target/debug/ozzit verify_afe ozzit.xlsx src",
    "tools/ozzit/target/debug/ozzit verify_help_spills ozzit.xlsx",
    "tools/ozzit/target/debug/ozzit verify_native_evidence",
];

const DEPENDABOT_CANONICAL: &str = r#"version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    open-pull-requests-limit: 2
    groups:
      # init and analyze are separate dependencies to Dependabot but must
      # move together: a job running one release against the other's config
      # fails outright. Grouped so the pair can never arrive split.
      codeql-action:
        patterns:
          - "github/codeql-action*"
    ignore:
      # The release-policy pin is an immutable full commit SHA, advanced only
      # by a reviewed re-pin of its workflow family. A Dependabot bump adds an
      # unapproved SHA to the portfolio audit without changing the workflow,
      # so re-pin by hand instead.
      - dependency-name: "ryanduguid/release-policy/.github/workflows/*"
      # The secrets scan fails when .github/secrets-rules.toml differs from the
      # action's own rules. Pull requests are scanned with the base's pin, so an
      # update that changes the rules passes, then fails every pull request after
      # it. Move this pin by hand, then copy the new rules.
      - dependency-name: "ryanduguid/release-policy/.github/actions/*"

  # pip is how the verify workflow installs its Python tools, from the
  # hash-pinned requirements-*.txt files in the repository root. Dependabot
  # reads those files and bumps their pins, such as ruff, mypy and coverage.
  # Grouped into one pull request a week, as the sibling repositories group
  # their Python updates. pyproject.toml carries tool configuration only and
  # declares no dependencies.
  - package-ecosystem: pip
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    open-pull-requests-limit: 2
    groups:
      python-dependencies:
        patterns:
          - "*"

  - package-ecosystem: cargo
    directories:
      - /tools/ozzit
      - /.github/mutation-score
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    open-pull-requests-limit: 2
    groups:
      rust-dependencies:
        patterns:
          - "*"

  - package-ecosystem: cargo
    directory: /tools/ozzit/fuzz
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    open-pull-requests-limit: 2
    groups:
      rust-dependencies:
        patterns:
          - "*"

  - package-ecosystem: rust-toolchain
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
"#;

/// The number of leading characters `str.lstrip()` removes.
fn indent(line: &str) -> usize {
    line.chars().take_while(|c| py::is_space(*c)).count()
}

fn rstrip(line: &str) -> &str {
    line.trim_end_matches(py::is_space)
}

/// The block scalar's body: its lines from `content_indent`, until a line indented less.
fn block_body(lines: &[&str], mut cursor: usize, content_indent: usize) -> (Vec<String>, usize) {
    let mut body = vec![];
    while let Some(line) = lines.get(cursor) {
        let blank = py::strip(line).is_empty();
        if !blank && indent(line) < content_indent {
            break;
        }
        if !blank {
            body.push(rstrip(&line.chars().skip(content_indent).collect::<String>()).to_owned());
        }
        cursor += 1;
    }
    (body, cursor)
}

/// Every scalar and block `run` gate, read without a YAML dependency.
pub fn workflow_commands(workflow: &str) -> Vec<String> {
    // The aggregate job checks job results, not the repository, so its scripts
    // are not contributor commands; nor are the CI-only coverage jobs after it.
    let end = common::re(r"(?m)^  (?:\w|-)+-gates:$")
        .find(workflow)
        .expect("regular expression execution")
        .map_or(workflow.len(), |m| m.start());
    let lines = py::splitlines(&workflow[..end]);
    let mut commands = vec![];
    let mut index = 0;
    while index < lines.len() {
        let Some(groups) = super::search(r"^\s*(?:-\s+)?run:\s*(.*?)\s*$", lines[index]) else {
            index += 1;
            continue;
        };
        let value = &groups[1];
        if !common::fullmatch(r"[|>][+-]?", value) {
            commands.push(value.clone());
            index += 1;
            continue;
        }
        let at = lines[index].find("run:").expect("a run key");
        let key_indent = lines[index][..at].chars().count();
        let mut cursor = index + 1;
        while cursor < lines.len() && py::strip(lines[cursor]).is_empty() {
            cursor += 1;
        }
        if cursor == lines.len() {
            commands.push(String::new());
            break;
        }
        let content_indent = indent(lines[cursor]);
        if content_indent <= key_indent {
            commands.push(String::new());
            index = cursor;
            continue;
        }
        let (body, next) = block_body(&lines, cursor, content_indent);
        commands.push(body.join(if value.starts_with('|') { "\n" } else { " " }));
        index = next;
    }
    commands
}

#[test]
fn a_block_run_at_the_end_of_the_file_is_empty() {
    assert_eq!(workflow_commands("      - run: |\n\n"), [""]);
}

#[test]
fn a_block_run_without_an_indented_body_is_empty() {
    let workflow = "      - run: |\n      - name: next\n        run: python b.py\n";
    assert_eq!(workflow_commands(workflow), ["", "python b.py"]);
}

#[test]
fn a_block_run_ends_at_the_first_line_indented_less() {
    let workflow = concat!(
        "      - run: |\n          echo a\n\n          echo b\n",
        "      - run: >-\n          python c.py\n          --check\n",
        "      - name: next\n",
    );
    assert_eq!(
        workflow_commands(workflow),
        ["echo a\necho b", "python c.py --check"]
    );
}

#[test]
fn cross_runtime_contributor_guidance_preserves_workbook_authority() {
    for name in ["AGENTS.md", "CLAUDE.md", "CONTRIBUTING.md"] {
        assert!(root().join(name).is_file(), "{name} is required");
    }
    let agents = read_raw("AGENTS.md");
    let contributing = read_raw("CONTRIBUTING.md");
    assert!(agents.contains("`ozzit.xlsx` is the shipped authority"));
    assert!(agents.contains("Never fabricate Excel recalculation or cached-value evidence."));
    assert!(agents.contains("native Excel"));
    assert!(agents.contains("no macros"));
    assert!(agents.contains("RELEASING.md"));
    for document in [&agents, &contributing] {
        let normalised = spaced(document);
        assert!(normalised.contains("`tools/postbuild/README.md`"));
        assert!(normalised.contains("sync the AFE store after any `src/` change"));
        assert!(normalised.contains("sanitise the workbook last"));
    }
    assert_eq!(read_raw("CLAUDE.md"), "@AGENTS.md\n");
    assert!(contributing.contains("`ozzit.xlsx` is the shipped authority"));
    assert!(
        contributing
            .replace('\n', " ")
            .contains("`src/*.txt`, the AFE store and `functions.csv`")
    );
    assert!(contributing.contains(
        "Cached formula results may change only with Excel-backed recalculation evidence."
    ));
}

#[test]
fn the_contributor_guidance_names_every_verify_command() {
    let workflow = read_raw(VERIFY_WORKFLOW);
    let commands = workflow_commands(&workflow);
    assert_eq!(commands, EXPECTED_VERIFY_COMMANDS);
    let mutated = workflow.replacen(
        "tools/ozzit/target/debug/ozzit verify_afe ozzit.xlsx src",
        "tools/ozzit/target/debug/ozzit verify_afe ozzit.xlsx changed-src",
        1,
    );
    assert_ne!(commands, workflow_commands(&mutated));
    for document in ["AGENTS.md", "CONTRIBUTING.md"] {
        let text = read_raw(document);
        for command in &commands {
            assert!(
                text.contains(command.as_str()),
                "{document} does not name {command:?}"
            );
        }
    }
}

#[test]
fn workflow_command_parser_detects_non_python_and_multiline_gates() {
    let workflow = read_raw(VERIFY_WORKFLOW);
    let marker = "        run: tools/ozzit/target/debug/ozzit verify_native_evidence";
    let added = concat!(
        "\n      - name: Check PowerShell policy\n",
        "        run: pwsh -File tools/check_policy.ps1\n",
        "      - name: Check frontend assets\n",
        "        run: |\n",
        "          npm ci\n",
        "          npm test",
    );
    let mutated = workflow.replacen(marker, &format!("{marker}{added}"), 1);
    let commands = workflow_commands(&mutated);
    assert_eq!(
        commands[commands.len() - 2..],
        ["pwsh -File tools/check_policy.ps1", "npm ci\nnpm test"]
    );
}

#[test]
fn security_and_releasing_docs_exist_and_name_the_reporting_path() {
    let security = read_raw("SECURITY.md");
    let releasing = read_raw("RELEASING.md");
    assert!(root().join("SECURITY.md").is_file());
    assert!(root().join("RELEASING.md").is_file());
    assert!(
        security
            .to_lowercase()
            .contains("private vulnerability reporting")
    );
    assert!(security.to_lowercase().contains("synthetic"));
    assert!(releasing.contains("SHA256SUMS"));
    assert!(releasing.to_lowercase().contains("git archive"));
    assert!(releasing.contains("exactly 5 files"));
    assert!(releasing.contains("4. `LICENSE`"));
    assert!(releasing.contains("5. `NOTICE`"));
    assert!(releasing.contains("tools/ozzit/target/release/ozzit prepare_release_bundle create"));
    assert!(releasing.contains("tools/ozzit/target/release/ozzit prepare_release_bundle verify"));
    assert!(!releasing.contains("Ozzit-<version>-source.zip"));
    assert!(!releasing.contains("Ozzit-<version>-verification.txt"));
}

#[test]
fn workflow_and_dependabot_match_reviewed_controls() {
    let workflow = read_raw(VERIFY_WORKFLOW);
    for control in [
        "persist-credentials: false",
        "fetch-depth: 0",
        "tools/ozzit/target/debug/ozzit verify_workbook ozzit.xlsx",
        "tools/ozzit/target/debug/ozzit verify_sources ozzit.xlsx src",
        "python -m unittest discover -s tools/tests -v",
    ] {
        assert!(workflow.contains(control), "{control}");
    }
    assert_eq!(
        read_raw(".github/dependabot.yml").replace("\r\n", "\n"),
        DEPENDABOT_CANONICAL
    );
}

#[test]
fn production_type_check_is_pinned_and_rejects_untyped_definitions() {
    let workflow = read_raw(VERIFY_WORKFLOW);
    let config = read_raw("mypy.ini");
    assert!(workflow.contains(
        "python -m pip install --only-binary ':all:' --require-hashes --requirement requirements-mypy.txt"
    ));
    assert!(
        common::matches(
            r"(?m)^mypy==[0-9][0-9A-Za-z.+!_-]* \\\r?$",
            &read_raw("requirements-mypy.txt")
        ),
        "requirements-mypy.txt must pin mypy to an exact version"
    );
    assert!(workflow.contains("python -m mypy --config-file mypy.ini"));
    assert!(config.contains("files = tools"));
    assert!(config.contains(r"exclude = ^tools[/\\]tests[/\\]"));
    assert!(config.contains("disallow_untyped_defs = True"));
    assert!(config.contains("check_untyped_defs = True"));
    assert!(!config.contains("disable_error_code"));
}

#[test]
fn editorconfig_exempts_the_bytes_the_afe_gate_compares() {
    // ozzit verify_afe compares src/*.txt with the workbook's store byte for byte.
    // Under the [*] rules, saving a module in any editorconfig-honouring editor
    // rewrites exactly those bytes and fails the gate with no hint why.
    let config = read_raw(".editorconfig");
    let scoped = config
        .find("[src/*.txt]")
        .expect(".editorconfig does not scope src/*.txt");
    let after = &config[scoped + "[src/*.txt]".len()..];
    let next = common::re(r"(?m)^\[")
        .find(after)
        .expect("regular expression execution");
    let section = &after[..next.map_or(after.len(), |m| m.start())];
    assert!(scoped > config.find("[*]").expect("a [*] section"));
    assert!(section.contains("trim_trailing_whitespace = false"));
    assert!(section.contains("insert_final_newline = false"));
    let modules: Vec<String> = common::txt_files(&root().join("src"))
        .unwrap_or_else(|e| panic!("{e}"))
        .iter()
        .map(|path| common::read_raw(path).unwrap_or_else(|e| panic!("{e}")))
        .collect();
    assert!(modules.len() >= 6, "{} modules", modules.len());
    let padded = modules
        .iter()
        .flat_map(|module| module.split('\n'))
        .filter(|line| *line != rstrip(line))
        .count();
    assert!(
        padded > 1000,
        "the exemption is only needed while padding is"
    );
    assert!(
        modules.iter().any(|module| !module.ends_with('\n')),
        "at least one module ends without a final newline"
    );
}

#[test]
fn readme_links_the_disclaimer() {
    // The disclaimer states what the library is not advice about. A reader who
    // never reaches it is the reader it was written for, so the README links it.
    assert!(
        root().join("DISCLAIMER.md").is_file(),
        "DISCLAIMER.md is required"
    );
    assert!(read_raw("README.md").contains("[DISCLAIMER.md](DISCLAIMER.md)"));
}

#[test]
fn readme_publishes_the_tracked_workbook_digest_as_well_as_the_release_asset() {
    // The release asset and the tracked workbook are different files whenever
    // main is ahead of the tag. Publishing only the asset digest left readers
    // unable to check the file they clone, so the README states both and this
    // test keeps the tracked one equal to the manifest the gates already check.
    let base = json(&read_raw("release/workbook-base.json"));
    let readme = read_raw("README.md");
    let digest = base["sha256"].as_str().expect("a digest");
    let size = base["size"].as_u64().expect("a size in bytes");
    assert!(readme.contains(&format!(
        "`{digest}` ({} bytes)",
        ozzit::sanitise::thousands(size)
    )));
    assert!(readme.contains("release/workbook-base.json"));
}

#[test]
fn workbook_creator_credits_the_project() {
    let core = &parts("ozzit.xlsx")["docProps/core.xml"];
    let creator = b"<dc:creator>Ozzit project</dc:creator>";
    assert!(core.windows(creator.len()).any(|window| window == creator));
}

const LICENSE_URL: &str = "https://github.com/ryanduguid/Ozzit/blob/main/LICENSE";

/// The text's only YAML document.
fn load(text: &str) -> Result<Yaml<'_>, String> {
    let documents = Yaml::load_from_str(text).map_err(|error| error.to_string())?;
    <[Yaml; 1]>::try_from(documents)
        .map(|[document]| document)
        .map_err(|documents| format!("{} YAML documents, not 1", documents.len()))
}

/// A key as ruamel.yaml's safe loader read it: a plain string. saphyr keeps a
/// custom tag that loader refused and leaves the `<<` merge key it flattened.
fn plain_key<'a>(key: &'a Yaml) -> Option<&'a str> {
    key.as_str().filter(|key| *key != "<<")
}

/// A mapping's keys, in order; panics on a key that is not a plain string.
fn keys<'a>(node: &'a Yaml) -> Vec<&'a str> {
    node.as_mapping()
        .expect("a mapping")
        .keys()
        .map(|key| plain_key(key).expect("a plain string key"))
        .collect()
}

/// A mapping compared as Python compares dicts: by entries, in any order.
fn entries(node: &Yaml) -> BTreeMap<String, String> {
    node.as_mapping()
        .expect("a mapping")
        .iter()
        .map(|(key, value)| (format!("{key:?}"), format!("{value:?}")))
        .collect()
}

fn mapping(text: &str) -> BTreeMap<String, String> {
    entries(&load(text).expect("valid YAML"))
}

/// `node.get(key)` with a string key, or `None` when the node is not a mapping;
/// panics on a key that is not a plain string.
fn get<'a, 'input>(node: &'a Yaml<'input>, key: &str) -> Option<&'a Yaml<'input>> {
    let mut entries = node.as_mapping()?.iter();
    entries
        .find(|(name, _)| plain_key(name).expect("a plain string key") == key)
        .map(|(_, value)| value)
}

/// The string at `key`, or `None` when it is missing or not a string.
fn string<'a>(node: &'a Yaml, key: &str) -> Option<&'a str> {
    get(node, key)?.as_str()
}

#[test]
fn release_attestation_signs_the_tagged_workbook_on_a_draft_only() {
    // Scorecard's Signed-Releases check needs a provenance asset, and an
    // immutable release accepts none once published.
    let text = read_raw(".github/workflows/attest-release.yml");
    let workflow = load(&text).expect("valid YAML");
    assert_eq!(keys(&workflow["on"]), ["workflow_dispatch"]);
    assert_eq!(entries(&workflow["permissions"]), mapping("contents: read"));
    let attest = &workflow["jobs"]["attest"];
    assert_eq!(
        attest["needs"].as_sequence().expect("a list"),
        load("[checks, build]")
            .expect("valid YAML")
            .as_sequence()
            .expect("a list"),
    );
    // Compilation runs without write or OIDC permissions; the privileged job
    // only checks the built binary's digest and runs it.
    let build = &workflow["jobs"]["build"];
    assert_eq!(entries(&build["permissions"]), mapping("contents: read"));
    let build_steps = format!("{:?}", build["steps"]);
    let attest_steps = format!("{:?}", attest["steps"]);
    assert!(build_steps.contains("cargo build --locked --release"));
    assert!(!attest_steps.contains("cargo"));
    assert!(!attest_steps.contains("setup-python"));
    assert!(attest_steps.contains("needs.build.outputs.sha256"));
    assert!(attest_steps.contains("sha256sum --check --strict"));
    assert_eq!(
        entries(&attest["permissions"]),
        mapping("{attestations: write, contents: write, id-token: write}"),
    );
    let attestation = attest["steps"]
        .as_sequence()
        .expect("a list")
        .iter()
        .find(|step| string(step, "name") == Some("Attest the tagged workbook"))
        .expect("the attestation step");
    assert_eq!(
        attestation["uses"].as_str(),
        Some("actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6"),
    );
    assert_eq!(
        entries(&attestation["with"]),
        mapping(r#"subject-path: "${{ runner.temp }}/subject/ozzit.xlsx""#),
    );
}

#[test]
fn release_attestation_uploads_to_the_verified_draft_by_id() {
    let text = read_raw(".github/workflows/attest-release.yml");
    for needle in [
        r#"git show "$GITHUB_SHA:ozzit.xlsx""#,
        r#""$RUNNER_TEMP/native/ozzit" prepare_release_bundle verify"#,
        ".verification.verified == true",
        ".github/workflows/verify.yml: verify-gates",
        "ozzit-${GITHUB_REF_NAME#v}.intoto.jsonl",
    ] {
        assert!(text.contains(needle), "{needle}");
    }
    assert_eq!(text.matches(".draft == true").count(), 3);
    assert!(!text.contains("gh release edit"));
    assert!(!text.contains("--clobber"));
    // The signed name must match the ref, and the upload must reach the verified
    // release by ID, after the draft and its assets are compared with the snapshot.
    assert!(text.contains(".tag == $tag"));
    assert!(!text.contains("gh release upload"));
    assert!(text.contains("releases/$RELEASE_ID/assets"));
    assert_eq!(text.matches("cmp -s - snapshot.json").count(), 2);
    let releasing = read_raw("RELEASING.md");
    assert!(releasing.contains("gh workflow run attest-release.yml --ref vX.Y.Z"));
    assert!(releasing.contains("sits outside the checksum set"));
    assert!(releasing.contains("gh api repos/ryanduguid/Ozzit/immutable-releases"));
}

fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.to_owned())
    }
}

/// The workbook keeps its cut date even when the release is published later.
fn publication_date(changelog: &str, heading: &[String], readme: &str) -> Result<String, String> {
    let date =
        |text: &str| jiff::civil::Date::strptime("%d %B %Y", text).map_err(|e| e.to_string());
    let cut = date(&heading[2])?;
    let first = changelog
        .lines()
        .skip_while(|line| !line.starts_with(&heading[0]))
        .skip(1)
        .find(|line| !line.trim().is_empty());
    let note = first.and_then(|line| line.strip_prefix("Published on "));
    let written = note
        .map(|s| {
            s.split_once('.')
                .map(|(day, _)| day)
                .ok_or("missing publication date")
        })
        .transpose()?;
    let published = written
        .map(date)
        .transpose()
        .map_err(|_| "invalid publication date")?
        .unwrap_or(cut);
    require(published >= cut, "publication before the workbook cut")?;

    readme_matches(readme, heading, written)?;
    Ok(published.to_string())
}

/// Check the release and download dates only in paragraphs for this exact tag.
fn readme_matches(readme: &str, heading: &[String], written: Option<&str>) -> Result<(), String> {
    let release = format!("releases/tag/v{}", heading[1]);
    let entries: Vec<_> = py::universal_newlines(readme)
        .split("\n\n")
        .map(spaced)
        .filter(|p| p.split([' ', ')']).any(|word| word.ends_with(&release)))
        .collect();
    require(!entries.is_empty(), "README release link")?;
    let cut_date = format!("dated {}", heading[2]);
    require(
        entries.iter().any(|p| p.contains(&cut_date)),
        "README release date",
    )?;
    let mut dates = entries
        .iter()
        .flat_map(|p| p.split("publication on ").skip(1))
        .filter_map(|tail| tail.split('.').next());
    require(
        dates.next() == written && dates.next().is_none(),
        "README publication date",
    )?;
    let mut downloads = entries
        .iter()
        .flat_map(|p| p.split(", published ").skip(1))
        .filter_map(|tail| tail.split([',', '.']).next());
    let expected = format!("{} from the cut {cut_date}", written.unwrap_or(&heading[2]));
    let download = downloads.next();
    require(
        (download == Some(expected.as_str()) || (written.is_none() && download.is_none()))
            && downloads.next().is_none(),
        "README download date",
    )
}

/// Whether the citation, changelog, README and the tags at the commit agree on the release.
fn citation_matches_history(
    changelog: &str,
    citation: &str,
    readme: &str,
    tags: &[&str],
) -> Result<(), String> {
    let metadata =
        load(citation).map_err(|error| format!("CITATION.cff is invalid YAML: {error}"))?;
    require(
        metadata
            .as_mapping()
            .is_some_and(|entries| entries.keys().all(|key| plain_key(key).is_some())),
        "CITATION.cff must be a mapping with plain string keys",
    )?;

    let heading = search(r"(?m)^## v(\d+\.\d+\.\d+), (\d{1,2} \w+ \d{4}),", changelog)
        .ok_or("CHANGELOG.md has no dated release heading")?;
    let released = publication_date(changelog, &heading, readme)?;

    let candidate = search(
        r"(?m)^## Unreleased: v(\d+\.\d+\.\d+) candidate$",
        changelog,
    );
    if let Some(candidate) = &candidate {
        require(
            string(&metadata, "version") == Some(&candidate[1]),
            "candidate version",
        )?;
        require(
            get(&metadata, "date-released").is_none(),
            "a candidate has no release date",
        )?;
        require(
            citation.contains("unreleased"),
            "a candidate is marked unreleased",
        )?;
        require(
            get(&metadata, "license").is_none(),
            "a candidate names no licence",
        )?;
        require(
            string(&metadata, "license-url") == Some(LICENSE_URL),
            "licence URL",
        )?;
        let unreleased = format!("v{} candidate is unreleased", candidate[1]);
        require(readme.contains(&unreleased), "README candidate")?;
        require(readme.contains("under MIT"), "README historical licence")?;
    } else {
        require(
            string(&metadata, "version") == Some(&heading[1]),
            "release version",
        )?;
        require(
            string(&metadata, "date-released") == Some(&released),
            "release date",
        )?;
    }

    release_tags_match(&heading[1], candidate.is_some(), tags)
}

/// At a release commit the tag is the last word on which release this is.
fn release_tags_match(version: &str, candidate: bool, tags: &[&str]) -> Result<(), String> {
    let releases: Vec<&str> = tags
        .iter()
        .copied()
        .filter(|tag| common::fullmatch(r"v\d+\.\d+\.\d+", tag))
        .collect();
    require(
        !candidate || releases.is_empty(),
        "an unreleased candidate must not have a release tag",
    )?;
    let tag = format!("v{version}");
    require(
        releases.iter().all(|release| *release == tag),
        "the tagged commit publishes another version",
    )
}

#[test]
fn citation_distinguishes_an_unreleased_candidate_from_release_history() {
    let output = Command::new("git")
        .args(["tag", "--points-at", "HEAD"])
        .current_dir(root())
        .output()
        .expect("git runs");
    assert!(output.status.success());
    let tags = String::from_utf8(output.stdout).expect("UTF-8 tags");
    let tags: Vec<&str> = tags.split_whitespace().collect();
    citation_matches_history(
        &read_raw("CHANGELOG.md"),
        &read_raw("CITATION.cff"),
        &read_raw("README.md"),
        &tags,
    )
    .unwrap();
}

#[test]
fn citation_policy_checks_published_metadata_and_candidate_tags() {
    let changelog = "## v1.2.3, 9 May 2024, synthetic release\n";
    let citation = "version: 1.2.3\ndate-released: 2024-05-09\n";
    let readme = "releases/tag/v1.2.3 dated 9 May 2024\n";
    citation_matches_history(changelog, citation, readme, &["unrelated-tag", "v1.2.3"]).unwrap();
    assert!(citation_matches_history(changelog, citation, readme, &["v1.2.4"]).is_err());
    let moved = citation.replace("2024-05-09", "2024-05-10");
    assert!(citation_matches_history(changelog, &moved, readme, &[]).is_err());

    let changelog = format!("## Unreleased: v1.3.0 candidate\n{changelog}");
    let citation = format!("version: 1.3.0\nlicense-url: {LICENSE_URL}\nabstract: unreleased\n");
    let readme = format!("{readme}v1.3.0 candidate is unreleased; historical version under MIT\n");
    citation_matches_history(&changelog, &citation, &readme, &[]).unwrap();
    assert!(citation_matches_history(&changelog, &citation, &readme, &["v1.3.0"]).is_err());
}

#[test]
fn citation_uses_only_the_latest_publication_date() {
    let heading = "## v1.2.3, 9 May 2024, synthetic release\n";
    let history = "## v1.2.2, 1 May 2024, earlier release\n\nPublished on 2 May 2024.\n";
    let readme = concat!(
        "releases/tag/v1.2.3)**, published\n  12 May 2024 from the cut dated 9 May 2024, with fixes.\n\n",
        "Citation records publication on 12 May 2024. (releases/tag/v1.2.3)",
    );
    let citation = "version: 1.2.3\ndate-released: 2024-05-12\n";
    let cut = citation.replace("05-12", "05-09");
    let current = format!("{heading}\nPublished on 12 May 2024. More text.\n{history}");
    let check = |log: &str, cff: &str, doc: &str| citation_matches_history(log, cff, doc, &[]);

    check(&current, citation, readme).unwrap();
    assert!(check(&current, &cut, readme).is_err());
    let older = format!("{heading}\n{history}");
    let plain = "releases/tag/v1.2.3 dated 9 May 2024";
    assert!(check(&current, citation, plain).is_err());
    assert!(check(&older, &cut, readme).is_err());
    check(&older, &cut, plain).unwrap();
    let legacy = "releases/tag/v1.2.3)**, published 9 May 2024 from the cut dated 9 May 2024.";
    check(&older, &cut, legacy).unwrap();
    let other = readme.replace("v1.2.3", "v1.2.30");
    check(&current, citation, &format!("{readme}\n\n{other}")).unwrap();
    for (doc, expected) in [
        (other, "README release link"),
        (
            readme.replacen("12 May", "11 May", 1),
            "README download date",
        ),
        (
            format!("{readme} Conflicting publication on 11 May 2024."),
            "README publication date",
        ),
    ] {
        assert_eq!(check(&current, citation, &doc).unwrap_err(), expected);
    }
    let unfinished = format!("{heading}Published on 12 May 2024");
    assert_eq!(
        check(&unfinished, citation, readme).unwrap_err(),
        "missing publication date",
    );
    for (bad, expected) in [
        ("8 May 2024", "publication before the workbook cut"),
        ("32 May 2024", "invalid publication date"),
    ] {
        let entry = current.replace("12 May 2024", bad);
        let doc = readme.replace("12 May 2024", bad);
        assert_eq!(check(&entry, citation, &doc).unwrap_err(), expected);
    }
}

#[test]
fn candidate_citation_rejects_quoted_release_dates() {
    let changelog = "## Unreleased: v1.3.0 candidate\n## v1.2.3, 9 May 2024, synthetic release\n";
    let citation = format!("version: 1.3.0\nlicense-url: {LICENSE_URL}\nabstract: unreleased\n");
    let readme = concat!(
        "releases/tag/v1.2.3 dated 9 May 2024\n",
        "v1.3.0 candidate is unreleased; historical version under MIT\n",
    );
    for key in [
        r#""date-released""#,
        "'date-released'",
        r#""date-\x72eleased""#,
    ] {
        let dated = format!("{citation}{key}: 2024-05-09\n");
        assert!(
            citation_matches_history(changelog, &dated, readme, &[]).is_err(),
            "{key}"
        );
    }
}

#[test]
fn citation_rejects_tagged_and_merged_keys() {
    // ruamel.yaml's safe loader refused an unknown tag and flattened `<<`, so
    // neither spelling may hide a key from the check.
    let changelog = "## Unreleased: v1.3.0 candidate\n## v1.2.3, 9 May 2024, synthetic release\n";
    let citation = format!("version: 1.3.0\nlicense-url: {LICENSE_URL}\nabstract: unreleased\n");
    let readme = concat!(
        "releases/tag/v1.2.3 dated 9 May 2024\n",
        "v1.3.0 candidate is unreleased; historical version under MIT\n",
    );
    for line in [
        "!x date-released: 2024-05-09",
        "<<: {date-released: 2024-05-09}",
        "!x license: MIT",
        "<<: {license: MIT}",
        "1: x",
    ] {
        let hidden = format!("{citation}{line}\n");
        assert!(
            citation_matches_history(changelog, &hidden, readme, &[]).is_err(),
            "{line}"
        );
    }
    let changelog = "## v1.2.3, 9 May 2024, synthetic release\n";
    let released = "version: 1.2.3\ndate-released: 2024-05-09\n!x version: 9.9.9\n";
    let readme = "releases/tag/v1.2.3 dated 9 May 2024\n";
    assert!(citation_matches_history(changelog, released, readme, &[]).is_err());
}

#[test]
fn workflow_keys_reject_tagged_merged_and_non_string_keys() {
    for text in [
        "workflow_dispatch:\n!x push:\n",
        "workflow_dispatch:\n1: x\n",
        "workflow_dispatch:\n<<: {push: }\n",
    ] {
        let node = load(text).expect("valid YAML");
        let caught = catch_unwind(AssertUnwindSafe(|| keys(&node).len()));
        assert!(caught.is_err(), "{text:?}");
    }
    let step = load("!x name: Attest the tagged workbook\n").expect("valid YAML");
    assert!(catch_unwind(AssertUnwindSafe(|| get(&step, "name").is_some())).is_err());
}

#[test]
fn citation_policy_rejects_invalid_or_duplicate_yaml() {
    let changelog = "## v1.2.3, 9 May 2024, synthetic release\n";
    let citation = "version: 1.2.3\ndate-released: 2024-05-09\n";
    let readme = "releases/tag/v1.2.3 dated 9 May 2024\n";
    for invalid in [
        String::new(),
        "[]".to_owned(),
        format!("{citation}broken: ["),
        format!("{citation}\"version\": 1.2.3\n"),
    ] {
        assert!(
            citation_matches_history(changelog, &invalid, readme, &[]).is_err(),
            "{invalid:?}"
        );
    }
    citation_matches_history(
        changelog,
        "\"version\": 1.2.3\n\"date-released\": \"2024-05-09\"\n",
        readme,
        &[],
    )
    .unwrap();
}
