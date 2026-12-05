// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The function-adding passes that compile through `compile_sources`:
//! working-capital days, rate and date helpers, ATO benchmark and rate lookup,
//! variance and financial-year periods, the level payment and rate corkscrew, PAYG
//! withholding, the lease and hire purchase journals and finance comparison, and
//! the CGT parcels and net capital gain, income tax, the Division 7A minimum
//! yearly repayment, margin scheme GST, the FBT gross-up, the depreciation pools, the index
//! factor and bullet loan, the valuation and sensitivity functions, the check
//! roll-up, the debtor ageing and difference check, the balancing adjustment,
//! the Division 296 tax, the lump sum payment in arrears tax offset, the
//! income test measures, the Division 7A loan schedule, the PCG 2021/4 professional
//! firm profit allocation risk assessment, the Division 296 projection and the
//! statutory formula and operating cost taxable values of a car fringe benefit, the
//! tax-free part of a redundancy payment and the employment termination payment caps.
//!
//! Each adds functions and About rows to `src/`, the defined names and the About
//! tables to the workbook, and rows to functions.csv, in one recoverable step.
//! A second run reports "already applied"; a store holding part of a change fails.
use super::*;
use crate::compiler;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    /// Blocks appended, keeping whether the module ended in a newline.
    AppendKeepEnding,
    /// Blocks appended after a guaranteed newline, ending in one.
    Append,
    /// Blocks inserted before the first block an earlier pass appended.
    BeforeFollower,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IndexRule {
    /// A named index must exist, and applying needs one.
    Required,
    /// A missing index is "no index"; applying notes it and carries on.
    Optional,
}

struct Spec {
    stem: &'static str,
    data: &'static str,
    what: &'static str,
    rows: &'static str,
    layout: Layout,
    index: IndexRule,
    /// Always list the index among the changes once applied.
    always_index: bool,
}

/// A pass that inserts its blocks before a follower, needs the index and always lists it.
macro_rules! added {
    ($stem:literal, $what:literal, $rows:literal) => {
        Spec {
            stem: $stem,
            data: include_str!(concat!("../data/postbuild/", $stem, ".json")),
            what: $what,
            rows: $rows,
            layout: Layout::BeforeFollower,
            index: IndexRule::Required,
            always_index: true,
        }
    };
}

const SPECS: [Spec; 26] = [
    Spec {
        stem: "working_capital_days",
        data: include_str!("../data/postbuild/working_capital_days.json"),
        what: "working-capital days functions",
        rows: "working-capital",
        layout: Layout::AppendKeepEnding,
        index: IndexRule::Required,
        always_index: false,
    },
    Spec {
        stem: "rate_date_helpers",
        data: include_str!("../data/postbuild/rate_date_helpers.json"),
        what: "rate and date helpers",
        rows: "helper",
        layout: Layout::Append,
        index: IndexRule::Optional,
        always_index: false,
    },
    added!(
        "ato_benchmarks_rate_lookup",
        "benchmark and rate functions",
        "benchmark and rate"
    ),
    added!(
        "variance_fy_periods",
        "variance and financial-year period functions",
        "variance and period"
    ),
    added!(
        "level_payment_corkscrew_rate",
        "level payment and rate corkscrew functions",
        "level payment and corkscrew"
    ),
    added!(
        "payg_withholding",
        "PAYG withholding function",
        "PAYG withholding"
    ),
    added!(
        "finance_journals",
        "lease and hire purchase journal and finance comparison functions",
        "finance contract"
    ),
    added!(
        "cgt_parcels",
        "CGT parcel and net capital gain functions",
        "capital gains"
    ),
    added!("income_tax", "income tax function", "income tax"),
    added!(
        "div7a_min_repayment",
        "Division 7A minimum yearly repayment function",
        "Division 7A"
    ),
    added!(
        "margin_scheme_gst",
        "margin scheme GST function",
        "margin scheme GST"
    ),
    added!("fbt_gross_up", "FBT gross-up function", "FBT gross-up"),
    added!(
        "depreciation_pools",
        "depreciation pool functions",
        "depreciation pools"
    ),
    added!(
        "index_factor_bullet_loan",
        "index factor and bullet loan functions",
        "index factor and bullet loan"
    ),
    added!(
        "valuation_sensitivity",
        "valuation and sensitivity functions",
        "valuation and sensitivity"
    ),
    added!("check_rollup", "check roll-up functions", "check roll-up"),
    added!(
        "ageing_difference",
        "debtor ageing and difference check functions",
        "debtor ageing and difference check"
    ),
    added!(
        "balancing_adjustment",
        "balancing adjustment function",
        "balancing adjustment"
    ),
    added!(
        "division_296",
        "Division 296 tax function",
        "Division 296 tax"
    ),
    added!(
        "lump_sum_arrears",
        "lump sum payment in arrears tax offset function",
        "lump sum payment in arrears tax offset"
    ),
    added!(
        "income_tests",
        "income test measures function",
        "income test measures"
    ),
    added!(
        "div7a_schedule",
        "Division 7A loan schedule function",
        "Division 7A loan schedule"
    ),
    added!(
        "profit_allocation",
        "professional firm profit allocation function",
        "professional firm profit allocation"
    ),
    added!(
        "division_296_projection",
        "Division 296 projection function",
        "Division 296 projection"
    ),
    added!(
        "fbt_car",
        "car fringe benefit taxable value functions",
        "car fringe benefit taxable value"
    ),
    added!(
        "termination_pay",
        "termination pay functions",
        "termination pay"
    ),
];

struct Function {
    module: String,
    name: String,
    about: String,
    block: String,
}

struct About {
    anchor: String,
    heading: Option<String>,
    width: usize,
    follower: Option<String>,
    /// About rows the pass rewords to keep the table under the name limit: (old, new).
    swaps: Vec<(String, String)>,
}

struct Tables {
    functions: Vec<Function>,
    about: Vec<(String, About)>,
}

fn check_source_blocks(functions: &[Function]) -> Result<()> {
    check_blocks(functions, false)
}

fn check_blocks(functions: &[Function], ato: bool) -> Result<()> {
    for f in functions {
        for bad in ["&amp;", "&lt;", "&gt;", "__ATO_PAGE__"] {
            if bad == "__ATO_PAGE__" && !ato {
                continue;
            }
            if f.block.contains(bad) {
                let reason = if ato {
                    "does not belong in the source"
                } else {
                    "is already escaped in the source"
                };
                return Err(format!("{}: {bad} {reason}", f.name));
            }
        }
        if f.block.contains('\t') {
            return Err(format!("{}: tabs do not belong in the source", f.name));
        }
        if !f.block.contains(&format!("\n{} = LAMBDA(", f.name)) {
            return Err(format!("{}: the source block does not declare it", f.name));
        }
    }
    Ok(())
}

fn tables(spec: &Spec) -> Tables {
    let data = data(spec.data);
    let functions = data["functions"]
        .as_array()
        .expect("functions")
        .iter()
        .map(|f| {
            let f = strings(f);
            Function {
                module: f[0].clone(),
                name: f[1].clone(),
                about: f[2].clone(),
                block: f[3].clone(),
            }
        })
        .collect();
    let about = data["about"]
        .as_object()
        .expect("about")
        .iter()
        .map(|(module, v)| {
            (
                module.clone(),
                About {
                    anchor: v[0].as_str().expect("anchor").into(),
                    heading: v[1].as_str().map(String::from),
                    width: v[2].as_u64().expect("width") as usize,
                    follower: v[3].as_str().map(String::from),
                    swaps: v.get(4).and_then(serde_json::Value::as_array).map_or_else(
                        Vec::new,
                        |pairs| {
                            pairs
                                .iter()
                                .map(|pair| {
                                    let pair = strings(pair);
                                    (pair[0].clone(), pair[1].clone())
                                })
                                .collect()
                        },
                    ),
                },
            )
        })
        .collect();
    Tables { functions, about }
}

impl Tables {
    fn qualified(&self) -> Vec<String> {
        self.functions
            .iter()
            .map(|f| format!("oz.{}", f.name))
            .collect()
    }
    fn of(&self, module: &str) -> Vec<&Function> {
        self.functions
            .iter()
            .filter(|f| f.module == module)
            .collect()
    }
    fn about_row(&self, module: &str, f: &Function) -> String {
        let width = lookup_about(&self.about, module).width;
        format!("\"{}→{}¶\"", pad(&f.name, width), f.about)
    }
}

fn lookup_about<'a>(about: &'a [(String, About)], module: &str) -> &'a About {
    &about.iter().find(|(m, _)| m == module).expect("module").1
}

/// Applies the About-row swaps, each of which must be found exactly once.
fn reword_about_rows(text: &str, place: &str, swaps: &[(String, String)]) -> Result<String> {
    for (old, _) in swaps {
        let hits = count(text, old);
        if hits != 1 {
            return Err(format!(
                "{place}: About row to reword found {hits} times, expected 1"
            ));
        }
    }
    Ok(apply_swaps(text, swaps))
}

fn add_to_src(spec: &Spec, t: &Tables, module: &str, text: &str) -> Result<String> {
    let about = lookup_about(&t.about, module);
    let functions = t.of(module);
    let rows = functions
        .iter()
        .map(|f| t.about_row(module, f))
        .collect::<Vec<_>>();
    let place = format!("src/{module}.txt");
    let text = reword_about_rows(text, &place, &about.swaps)?;
    let text = insert_about_rows(
        &text,
        &place,
        &about.anchor,
        &rows,
        about.heading.as_deref(),
    )?;
    let joined = functions
        .iter()
        .map(|f| f.block.as_str())
        .collect::<Vec<_>>()
        .join("\n\n\n");
    Ok(match spec.layout {
        Layout::AppendKeepEnding => format!(
            "{}\n\n\n{joined}{}",
            text.trim_end_matches('\n'),
            if text.ends_with('\n') { "\n" } else { "" }
        ),
        Layout::Append => {
            let text = if text.ends_with('\n') {
                text
            } else {
                format!("{text}\n")
            };
            format!("{text}\n\n\n{joined}\n")
        }
        Layout::BeforeFollower => {
            let follower = about.follower.as_deref().expect("follower");
            let hits = count(&text, follower);
            if hits != 1 {
                let name = follower.split_whitespace().last().unwrap_or_default();
                return Err(format!(
                    "{place}: {name} block found {hits} times, expected 1"
                ));
            }
            let start = text.find(follower).expect("one follower");
            let before = text[..start].trim_end_matches('\n');
            let gap = &text[before.len()..start];
            text.replacen(follower, &format!("{joined}{gap}{follower}"), 1)
        }
    })
}

type Sources = Vec<(String, py::PyPath, String)>;
/// Each module the pass extends: its name, its path and its current text.
fn read_sources(t: &Tables, src: &py::PyPath) -> Result<Sources> {
    let mut texts = Vec::new();
    for (module, _) in &t.about {
        let path = src.join(&format!("{module}.txt"));
        if !path.fs().is_file() {
            return Err(format!("src: missing {path}"));
        }
        texts.push((module.clone(), path.clone(), read_text(&path.fs())?));
    }
    Ok(texts)
}

/// Whether the stores already hold the pass; an error when they disagree.
fn applied(spec: &Spec, texts: &Sources, book: &str, index: Option<&py::PyPath>) -> Result<bool> {
    let t = tables(spec);
    let qualified = t.qualified();
    let mut states: Vec<(String, &str)> = Vec::new();
    for (module, _, text) in texts {
        let rows = t
            .of(module)
            .iter()
            .map(|f| (f.name.clone(), t.about_row(module, f)))
            .collect::<Vec<_>>();
        states.push((
            module.clone(),
            source_state(&format!("src/{module}.txt"), text, &rows)?,
        ));
    }
    states.push((
        "workbook".into(),
        workbook_state(book, &qualified, None, "defined names")?,
    ));
    if let (Some(path), Some(state)) = (index, index_state(index, &qualified, spec.rows)?) {
        states.push((path.name().to_string(), state));
    }
    if states.iter().any(|(_, s)| *s != states[0].1) {
        let detail = states
            .iter()
            .map(|(store, state)| format!("{store} {state}"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "the stores disagree ({detail}); the views must not be applied separately"
        ));
    }
    Ok(states
        .iter()
        .any(|(store, s)| store == "workbook" && *s == "applied"))
}

/// Puts back every store the failed pass may have written.
fn restore(
    texts: &Sources,
    index: Option<&py::PyPath>,
    index_before: Option<&[u8]>,
    step: &mut impl FnMut(Step, &Path) -> Result<()>,
) -> Result<()> {
    for (_, path, text) in texts {
        step(Step::Source, &path.fs())?;
        write_text(&path.fs(), text)?;
    }
    if let (Some(path), Some(before)) = (index, index_before) {
        write_bytes(&path.fs(), before)?;
    }
    Ok(())
}

/// Regenerates the index when there is one; true when it was rewritten.
fn refresh_index(
    index: Option<&py::PyPath>,
    given: Option<&py::PyPath>,
    compiled: &[compiler::Compiled],
    book: &str,
    notes: &mut Vec<String>,
) -> Result<bool> {
    if let Some(path) = index {
        let modules = compiled
            .iter()
            .map(|c| (c.name.clone(), c.module.clone()))
            .collect();
        // The pass runs only when `index_state` found none of its names in the
        // index, and `compile_book` refuses unless it added them all to the
        // book, so the rendered index always differs from the file.
        let text = compiler::render_index(&path.fs(), book, &modules)?
            .expect("the pass adds names the index lacks");
        write_bytes(&path.fs(), text.as_bytes())?;
        return Ok(true);
    } else if let Some(path) = given {
        notes.push(format!("note: {path} not found, index not updated"));
    }
    Ok(false)
}

fn run(
    spec: &Spec,
    workbook: &Path,
    src: &py::PyPath,
    index: Option<&py::PyPath>,
    notes: &mut Vec<String>,
) -> Result<Vec<String>> {
    run_with_steps(spec, workbook, src, index, notes, &mut |_, _| Ok(()))
}

fn compile_book(
    src: &Path,
    book: &str,
    qualified: &[String],
) -> Result<(String, Vec<compiler::Compiled>)> {
    let compiled = compiler::compile_sources(src)?;
    let missing = qualified
        .iter()
        .filter(|name| !compiled.iter().any(|c| &c.name == *name))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "src/ does not declare {} after the pass added them",
            missing.join(", ")
        ));
    }
    let added = compiled
        .iter()
        .filter(|c| qualified.contains(&c.name))
        .cloned()
        .collect::<Vec<_>>();
    let book = compiler::insert_names(book, &added)?;
    let (book, _) = compiler::apply(&book, &compiled)?;
    Ok((book, compiled))
}

/// Private observation points let tests interrupt the real recovery sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Source,
    Compile,
    Workbook,
}

fn run_with_steps(
    spec: &Spec,
    workbook: &Path,
    src: &py::PyPath,
    index: Option<&py::PyPath>,
    notes: &mut Vec<String>,
    step: &mut impl FnMut(Step, &Path) -> Result<()>,
) -> Result<Vec<String>> {
    let t = checked_tables(spec)?;
    let qualified = t.qualified();
    let texts = read_sources(&t, src)?;
    let mut parts = read_parts(workbook)?;
    let book = read_book(&parts)?;
    let given = index;
    let index = match spec.index {
        IndexRule::Optional => index.filter(|i| i.fs().is_file()),
        IndexRule::Required => index,
    };
    if applied(spec, &texts, &book, index)? {
        return Ok(vec![]);
    }
    if spec.index == IndexRule::Required && index.is_none() {
        return Err(format!(
            "functions.csv is required to apply the {}",
            spec.what
        ));
    }

    // src/ first (the compiler reads it from disk), then the index, then the
    // workbook, which marks the pass applied. A failure restores every store.
    let index_before = index.map(|i| read_bytes(&i.fs())).transpose()?;
    let mut changed = Vec::new();
    let mut indexed = false;
    let mut apply = || -> Result<()> {
        for (module, path, text) in &texts {
            let after = add_to_src(spec, &t, module, text)?;
            step(Step::Source, &path.fs())?;
            write_text(&path.fs(), &after)?;
            changed.push(format!("src/{module}.txt"));
        }
        step(Step::Compile, &src.fs())?;
        let (book, compiled) = compile_book(&src.fs(), &book, &qualified)?;
        indexed = refresh_index(index, given, &compiled, &book, notes)?;
        parts.insert(BOOK.into(), book.into_bytes());
        step(Step::Workbook, workbook)?;
        write_deterministic(workbook, &parts)
    };
    if let Err(e) = apply() {
        restore(&texts, index, index_before.as_deref(), step)?;
        return Err(e);
    }
    changed.push("workbook".into());
    if let Some(path) = index
        && (indexed || spec.always_index)
    {
        changed.push(path.name().to_string());
    }
    Ok(changed)
}

fn checked_tables(spec: &Spec) -> Result<Tables> {
    let t = tables(spec);
    if matches!(spec.stem, "working_capital_days" | "rate_date_helpers") {
        check_source_blocks(&t.functions)?;
    } else if spec.stem == "ato_benchmarks_rate_lookup" {
        check_blocks(&t.functions, true)?;
    }
    Ok(t)
}

fn command(spec: &Spec, args: &[String]) -> Output {
    if args.len() > 3 {
        return Output::stderr(format!(
            "FAIL: usage: ozzit {} [workbook] [src dir] [functions.csv]",
            spec.stem
        ));
    }
    let workbook = py::PyPath::new(args.first().map_or("ozzit.xlsx", String::as_str));
    let src = py::PyPath::new(args.get(1).map_or("src", String::as_str));
    let default = workbook.parent().join("functions.csv");
    let index = match (args.get(2), spec.index) {
        (Some(path), _) => Some(py::PyPath::new(path)),
        (None, IndexRule::Optional) => Some(default),
        (None, IndexRule::Required) => default.fs().is_file().then_some(default),
    };
    if !workbook.fs().is_file() {
        return Output::stderr(format!("FAIL: no such workbook: {workbook}"));
    }
    let mut notes = Vec::new();
    match run(spec, &workbook.fs(), &src, index.as_ref(), &mut notes) {
        Err(e) => {
            let mut output = Output::stderr(format!("FAIL: {e}"));
            output.out = notes;
            output
        }
        Ok(changed) => {
            let mut out = notes;
            out.push(if changed.is_empty() {
                format!("{} already applied; no changes", spec.what)
            } else {
                format!("added the {} to: {}", spec.what, changed.join(", "))
            });
            out.push(format!("OK: {workbook}"));
            Output::ok(out)
        }
    }
}

pub fn working_capital_days(args: &[String]) -> Output {
    command(&SPECS[0], args)
}
pub fn rate_date_helpers(args: &[String]) -> Output {
    command(&SPECS[1], args)
}
pub fn ato_benchmarks_rate_lookup(args: &[String]) -> Output {
    command(&SPECS[2], args)
}
pub fn variance_fy_periods(args: &[String]) -> Output {
    command(&SPECS[3], args)
}
pub fn level_payment_corkscrew_rate(args: &[String]) -> Output {
    command(&SPECS[4], args)
}
pub fn payg_withholding(args: &[String]) -> Output {
    command(&SPECS[5], args)
}
pub fn finance_journals(args: &[String]) -> Output {
    command(&SPECS[6], args)
}
pub fn cgt_parcels(args: &[String]) -> Output {
    command(&SPECS[7], args)
}
pub fn income_tax(args: &[String]) -> Output {
    command(&SPECS[8], args)
}
pub fn div7a_min_repayment(args: &[String]) -> Output {
    command(&SPECS[9], args)
}
pub fn margin_scheme_gst(args: &[String]) -> Output {
    command(&SPECS[10], args)
}
pub fn fbt_gross_up(args: &[String]) -> Output {
    command(&SPECS[11], args)
}
pub fn depreciation_pools(args: &[String]) -> Output {
    command(&SPECS[12], args)
}
pub fn index_factor_bullet_loan(args: &[String]) -> Output {
    command(&SPECS[13], args)
}
pub fn valuation_sensitivity(args: &[String]) -> Output {
    command(&SPECS[14], args)
}
pub fn check_rollup(args: &[String]) -> Output {
    command(&SPECS[15], args)
}
pub fn ageing_difference(args: &[String]) -> Output {
    command(&SPECS[16], args)
}
pub fn balancing_adjustment(args: &[String]) -> Output {
    command(&SPECS[17], args)
}
pub fn division_296(args: &[String]) -> Output {
    command(&SPECS[18], args)
}
pub fn lump_sum_arrears(args: &[String]) -> Output {
    command(&SPECS[19], args)
}
pub fn income_tests(args: &[String]) -> Output {
    command(&SPECS[20], args)
}
pub fn div7a_schedule(args: &[String]) -> Output {
    command(&SPECS[21], args)
}
pub fn profit_allocation(args: &[String]) -> Output {
    command(&SPECS[22], args)
}
pub fn division_296_projection(args: &[String]) -> Output {
    command(&SPECS[23], args)
}
pub fn fbt_car(args: &[String]) -> Output {
    command(&SPECS[24], args)
}

pub fn termination_pay(args: &[String]) -> Output {
    command(&SPECS[25], args)
}

#[cfg(test)]
mod tests;
