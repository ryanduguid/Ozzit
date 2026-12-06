# Contributing to Ozzit

`ozzit.xlsx` is the shipped authority. `src/*.txt`, the AFE store and
`functions.csv` are bound publication views and must agree with the same
workbook commit. Do not hand-edit or submit one view alone; follow the
source-owning process in `tools/postbuild/README.md` for a formula change: sync
the AFE store after any `src/` change, and sanitise the workbook last.

Cached formula results may change only with Excel-backed recalculation evidence.
Do not claim a cache refresh from XML tooling: it has no formula engine. Before
the native Excel gates, ensure no user Excel process is running and do not close
or attach to one. Follow the evidence, hash and Excel-version requirements in
`RELEASING.md`.

Run the CI sequence exactly before submitting a change. The first 4 commands
are the `lint` job; the next runs on Python 3.14 and 3.15; the rest are the
`rust` job, which builds the native tools in `tools/ozzit` once and runs the
gates with them. Install the git
hooks once with `python -m pip install pre-commit && pre-commit install`; they
run the pinned ruff check on staged files.

```powershell
python -m pip install --only-binary ':all:' --require-hashes --requirement requirements-ruff.txt
python -m ruff check .
python -m pip install --only-binary ':all:' --require-hashes --requirement requirements-mypy.txt
python -m mypy --config-file mypy.ini
python -m unittest discover -s tools/tests -v
rustup toolchain install
cargo fmt --manifest-path tools/ozzit/Cargo.toml --check
cargo clippy --locked --manifest-path tools/ozzit/Cargo.toml --all-targets -- -D warnings
cargo fetch --locked --manifest-path tools/ozzit/fuzz/Cargo.toml
cargo test --locked --manifest-path tools/ozzit/Cargo.toml
tools/ozzit/target/debug/ozzit verify_workbook ozzit.xlsx
tools/ozzit/target/debug/ozzit verify_sources ozzit.xlsx src
tools/ozzit/target/debug/ozzit verify_signatures src
tools/ozzit/target/debug/ozzit verify_previous_names functions.csv
tools/ozzit/target/debug/ozzit verify_index ozzit.xlsx src functions.csv
tools/ozzit/target/debug/ozzit verify_cover ozzit.xlsx functions.csv CHANGELOG.md
tools/ozzit/target/debug/ozzit verify_counts
tools/ozzit/target/debug/ozzit verify_afe ozzit.xlsx src
tools/ozzit/target/debug/ozzit verify_help_spills ozzit.xlsx
tools/ozzit/target/debug/ozzit verify_native_evidence
```

`cargo test` and `ozzit verify_counts` read the release tags; in a clone without
them, run `git fetch --tags` first.

After mypy, the `lint` job checks the workflows on Linux with pinned ShellCheck
and actionlint, then checks `llms.txt` with pinned release-policy:

```bash
curl --proto '=https' --proto-redir '=https' -sSLO https://github.com/koalaman/shellcheck/releases/download/v0.11.0/shellcheck-v0.11.0.linux.x86_64.tar.xz && echo "8c3be12b05d5c177a04c29e3c78ce89ac86f1595681cab149b65b97c4e227198  shellcheck-v0.11.0.linux.x86_64.tar.xz" | sha256sum --check && tar -xJf shellcheck-v0.11.0.linux.x86_64.tar.xz shellcheck-v0.11.0/shellcheck
curl --proto '=https' --proto-redir '=https' -sSLO https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz && echo "8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8  actionlint_1.7.12_linux_amd64.tar.gz" | sha256sum --check && tar -xzf actionlint_1.7.12_linux_amd64.tar.gz actionlint
./actionlint -shellcheck ./shellcheck-v0.11.0/shellcheck
curl --proto '=https' --proto-redir '=https' -fsSL --retry 3 -o release-policy-0.9.0-x86_64-unknown-linux-musl.tar.gz https://github.com/ryanduguid/release-policy/releases/download/v0.9.0/release-policy-0.9.0-x86_64-unknown-linux-musl.tar.gz && echo "d181319a7ac28508f138c138275458185f51a616eb3ba1f1c30cb6b06a431677  release-policy-0.9.0-x86_64-unknown-linux-musl.tar.gz" | sha256sum --check && tar -xzf release-policy-0.9.0-x86_64-unknown-linux-musl.tar.gz release-policy
./release-policy check-llms --repository ryanduguid/Ozzit
```

CI's `dependency-audit` job runs `cargo audit` on `tools/ozzit` and its fuzz crate. A
vulnerability or an unsound or yanked crate fails any run; an unmaintained crate fails
only the weekly scheduled run (Ryan's decision, 18 November 2026).

For a workbook change, also run the native Excel self-test and cached-value
gate named in `RELEASING.md`. Release preparation, tagging and publication are
governed solely by that document and require the stated human approval.

For a change to `templates/13-week-cash-flow-forecast.xlsx`, also run its separate
native gate after confirming no Excel process is running:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\excel_cash_flow_selftest.ps1
```

For `templates/practice-calculators.xlsx`, run
`tools/excel_practice_selftest.ps1` in native Excel and refresh
`docs/practice-native-evidence.json`. Follow the builder, native-link preparation
and sanitising order in [the companion guide](docs/practice-improvements.md#native-preparation-and-checks).
Its portable tests bind the saved workbook, authoring tools and native runner to
that receipt; they do not recalculate formulas without Excel.

Contributions are accepted under the Apache License, Version 2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE).
