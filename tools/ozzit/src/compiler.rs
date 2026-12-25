// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::{archive::*, common::*, formula::*, py};
use indexmap::IndexMap;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write as _,
    path::Path,
};

const DEFINED_NAME_OPEN: &str = "<definedName name=\"oz.";
const DEFINED_NAME_CLOSE: &str = "</definedName>";

struct DefinedNameMatch<'a> {
    start: usize,
    end: usize,
    name: &'a str,
    attrs: &'a str,
    body_start: usize,
    body_end: usize,
}

/// Find the next match of `formula::NAME_RE` at or after `from`.
fn next_defined_name(book: &str, from: usize) -> Option<DefinedNameMatch<'_>> {
    let mut pos = from;
    while let Some(rel) = book[pos..].find(DEFINED_NAME_OPEN) {
        let start = pos + rel;
        let name_start = start + DEFINED_NAME_OPEN.len() - 3;
        let name_end = name_start + book[name_start..].find('"')?;
        if name_end == name_start + 3 {
            pos = name_end + 1;
            continue;
        }
        let attrs_start = name_end + 1;
        let attrs_end = attrs_start + book[attrs_start..].find('>')?;
        let body_start = attrs_end + 1;
        let body_end = body_start + book[body_start..].find(DEFINED_NAME_CLOSE)?;
        return Some(DefinedNameMatch {
            start,
            end: body_end + DEFINED_NAME_CLOSE.len(),
            name: &book[name_start..name_end],
            attrs: &book[attrs_start..attrs_end],
            body_start,
            body_end,
        });
    }
    None
}

fn attr_value<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let start = attrs.find(key)? + key.len();
    let end = start + attrs[start..].find('"')?;
    Some(&attrs[start..end])
}

fn strip_comment_attrs(attrs: &str) -> String {
    let mut out = String::with_capacity(attrs.len());
    let mut rest = attrs;
    while let Some(start) = rest.find(" comment=\"") {
        let val_start = start + " comment=\"".len();
        let Some(val_len) = rest[val_start..].find('"') else {
            break;
        };
        out.push_str(&rest[..start]);
        rest = &rest[val_start + val_len + 1..];
    }
    out.push_str(rest);
    out
}

#[derive(Debug, Clone)]
pub struct Compiled {
    pub name: String,
    pub module: String,
    pub body: String,
    pub stored: String,
    pub comment: String,
}
/// One declaration rendered into the form the workbook stores, proved to reproduce its source.
fn compile_one(
    bare: String,
    module: &str,
    body: String,
    comment: String,
    library: &BTreeSet<String>,
) -> Result<Compiled> {
    let stored = if body.contains("LAMBDA(") {
        render(&body, library)
    } else {
        render(&format!("LAMBDA({body})"), library)
            .map(|s| py::strip(&s[13..s.len() - 1]).to_string())
    }
    .map_err(|e| format!("{bare}: {e}"))?;
    let length = stored.chars().count();
    if length > NAME_LIMIT {
        return Err(format!(
            "{bare}: the stored definition is {length} characters, over the library's limit of {NAME_LIMIT}; Excel refuses to open a workbook with a defined name over 8192"
        ));
    }
    let want = canonical(&qualify(&body, "oz", library));
    let got = canonical(&stored);
    if want != got {
        let cut = crate::common::first_diff_char(&want, &got);
        return Err(format!(
            "{bare}: the rendering does not reproduce its source at character {cut}\n  src   : {}\n  stored: {}",
            char_slice(&want, cut.saturating_sub(40), cut + 60),
            char_slice(&got, cut.saturating_sub(40), cut + 60)
        ));
    }
    Ok(Compiled {
        name: format!("oz.{bare}"),
        module: module.into(),
        body,
        stored,
        comment,
    })
}
pub fn compile_sources(src: &Path) -> Result<Vec<Compiled>> {
    let mut declared = Vec::new();
    for module in MODULES {
        let path = src.join(format!("{module}.txt"));
        if !path.is_file() {
            return Err(format!("missing source module {}", display(&path)));
        }
        let text = read_raw(&path)?;
        let comments = header_comments(&text);
        for st in statements(&text) {
            for m in captures(NAME, &st) {
                let bare = m[1].clone();
                let Some(comment) = comments.get(&bare) else {
                    return Err(format!(
                        "{bare}: no FUNCTION NAME / DESCRIPTION header in {}",
                        basename(&path)
                    ));
                };
                declared.push((bare, module, py::strip(&m[2]).to_string(), comment.clone()));
            }
        }
    }
    let library = declared
        .iter()
        .map(|(bare, _, _, _)| bare.clone())
        .collect::<BTreeSet<_>>();
    declared
        .into_iter()
        .map(|(bare, module, body, comment)| compile_one(bare, module, body, comment, &library))
        .collect()
}
pub fn shipped_names(book: &str) -> Result<IndexMap<String, (String, String)>> {
    let mut out = IndexMap::new();
    let mut pos = 0;
    while let Some(m) = next_defined_name(book, pos) {
        pos = m.end;
        out.insert(
            m.name.to_owned(),
            (
                m.attrs.to_owned(),
                unescape(&book[m.body_start..m.body_end])?,
            ),
        );
    }
    Ok(out)
}
pub fn workbook_names(path: &Path) -> Result<BTreeSet<String>> {
    let parts = read_parts(path).map_err(|e| format!("cannot read workbook names: {e}"))?;
    let book = read_book(&parts).map_err(|e| format!("cannot read workbook names: {e}"))?;
    Ok(
        captures(r#"<definedName\b[^>]*\bname="([^"]+)"[^>]*>"#, &book)
            .into_iter()
            .map(|m| unescape(&m[1]))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|s| s.starts_with("oz."))
            .collect(),
    )
}
fn format_element(item: &Compiled) -> String {
    format!(
        "<definedName name=\"{}\" comment=\"{}\">{}</definedName>",
        escape(&item.name),
        escape_attr(&item.comment),
        escape(&item.stored)
    )
}

fn existing_name_positions(book: &str) -> (Vec<(&str, String)>, HashMap<&str, usize>) {
    let mut first_end = HashMap::new();
    let mut existing = Vec::new();
    let mut pos = 0;
    while let Some(rel) = book[pos..].find(DEFINED_NAME_OPEN) {
        let start = pos + rel;
        let name_start = start + DEFINED_NAME_OPEN.len() - 3;
        let Some(name_rel) = book[name_start..].find('"') else {
            break;
        };
        let name_end = name_start + name_rel;
        if name_end > name_start + 3 {
            let name = &book[name_start..name_end];
            if let Some(close_rel) = book[start..].find(DEFINED_NAME_CLOSE) {
                first_end
                    .entry(name)
                    .or_insert(start + close_rel + DEFINED_NAME_CLOSE.len());
            }
            existing.push((name, name.to_lowercase()));
        }
        pos = name_end + 1;
    }
    existing.sort_by(|a, b| a.1.cmp(&b.1));
    (existing, first_end)
}

type InsertionBuckets = BTreeMap<usize, Vec<(String, Option<usize>)>>;

fn plan_insertions(
    existing: &[(&str, String)],
    first_end: &HashMap<&str, usize>,
    items: &[(&Compiled, String)],
) -> Result<(InsertionBuckets, usize)> {
    let mut buckets: InsertionBuckets = BTreeMap::new();
    let mut extra = 0usize;
    let mut existing_idx = 0usize;
    let mut last_bucket_end = None;
    let mut prev_lower: Option<&str> = None;
    let mut anchor = 0usize;
    let mut prev_last_id = 0usize;
    for (item, lower) in items {
        while existing_idx < existing.len() && existing[existing_idx].1.as_str() < lower.as_str() {
            existing_idx += 1;
        }
        let Some(&(prior, _)) = existing_idx.checked_sub(1).and_then(|j| existing.get(j)) else {
            return Err(format!(
                "{} sorts before every shipped name, which is not expected",
                item.name
            ));
        };
        let end = first_end
            .get(escape(prior).as_str())
            .copied()
            .ok_or("substring not found")?;
        if last_bucket_end != Some(end) {
            anchor = 0;
            prev_last_id = 0;
            last_bucket_end = Some(end);
            prev_lower = None;
        }
        if prev_lower != Some(lower.as_str()) {
            anchor = prev_last_id;
            prev_lower = Some(lower.as_str());
        }
        let xml = format_element(item);
        extra += xml.len();
        let bucket = buckets
            .entry(end)
            .or_insert_with(|| vec![(String::new(), None)]);
        let new_id = bucket.len();
        let next = bucket[anchor].1;
        bucket.push((xml, next));
        bucket[anchor].1 = Some(new_id);
        prev_last_id = new_id;
    }
    Ok((buckets, extra))
}

pub fn insert_names(book: &str, compiled: &[Compiled]) -> Result<String> {
    let (existing, first_end) = existing_name_positions(book);
    let mut items = compiled
        .iter()
        .map(|item| (item, item.name.to_lowercase()))
        .collect::<Vec<_>>();
    items.sort_by(|a, b| a.1.cmp(&b.1));
    let (buckets, extra) = plan_insertions(&existing, &first_end, &items)?;
    let mut out = String::with_capacity(book.len() + extra);
    let mut last = 0;
    for (end, bucket) in buckets {
        out.push_str(&book[last..end]);
        let mut next = bucket[0].1;
        while let Some(id) = next {
            out.push_str(&bucket[id].0);
            next = bucket[id].1;
        }
        last = end;
    }
    out.push_str(&book[last..]);
    Ok(out)
}
fn undeclared(
    shipped: &IndexMap<String, (String, String)>,
    declared: &BTreeSet<&str>,
) -> Result<()> {
    let missing = shipped
        .keys()
        .filter(|n| !declared.contains(n.as_str()))
        .cloned()
        .collect::<BTreeSet<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "{} ship in the workbook but are not declared in src/",
            missing.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(())
}
fn rewrite_defined_names(
    book: &str,
    mut updates: HashMap<&str, (&Compiled, bool, &str)>,
) -> String {
    let mut out = String::with_capacity(book.len());
    let mut last = 0;
    let mut pos = 0;
    while !updates.is_empty()
        && let Some(m) = next_defined_name(book, pos)
    {
        pos = m.end;
        let Some((item, same, target_attrs)) = updates.get(m.name).copied() else {
            continue;
        };
        if m.attrs != target_attrs {
            continue;
        }
        updates.remove(m.name);
        out.push_str(&book[last..m.start]);
        let stripped = strip_comment_attrs(m.attrs);
        let body = if same {
            std::borrow::Cow::Borrowed(&book[m.body_start..m.body_end])
        } else {
            std::borrow::Cow::Owned(escape(&item.stored))
        };
        let _ = write!(
            out,
            "<definedName name=\"{}\"{stripped} comment=\"{}\">{body}</definedName>",
            item.name,
            escape_attr(&item.comment)
        );
        last = m.end;
    }
    out.push_str(&book[last..]);
    out
}

pub fn apply(book: &str, compiled: &[Compiled]) -> Result<(String, Vec<String>)> {
    let shipped = shipped_names(book)?;
    let declared = compiled
        .iter()
        .map(|c| c.name.as_str())
        .collect::<BTreeSet<_>>();
    undeclared(&shipped, &declared)?;
    let mut updates = HashMap::new();
    let mut changed = Vec::new();
    for item in compiled {
        let Some((attrs, current)) = shipped.get(&item.name) else {
            return Err(format!(
                "{} is declared in src/ but does not ship; add it first",
                item.name
            ));
        };
        let same_comment = match attr_value(attrs, " comment=\"") {
            Some(old) => unescape(old)? == item.comment,
            None => false,
        };
        let same = tight(current) == tight(&item.stored);
        if same && same_comment {
            continue;
        }
        changed.push(item.name.clone());
        updates.insert(item.name.as_str(), (item, same, attrs.as_str()));
    }
    if changed.is_empty() {
        return Ok((book.to_string(), changed));
    }
    Ok((rewrite_defined_names(book, updates), changed))
}
pub fn index_fields(attrs: &str, body: &str, bare: &str) -> Result<(String, String)> {
    let pattern = re(r"FUNCTION:\s*+(?:→\s*+)?(.*?)¶");
    let sig = pattern.captures(body).expect("signature matching");
    let (mut text, mut end) = if let Some(m) = sig {
        (
            py::strip(&m[1]).to_string(),
            m.get(0).expect("signature").end(),
        )
    } else {
        (bare.into(), 0)
    };
    while count(&text, "(") > count(&text, ")") {
        let row = re(r"→(.*?)¶");
        let Some(m) = row.captures(&body[end..]).expect("row matching") else {
            break;
        };
        text = py::strip(&format!("{text} {}", py::strip(&m[1]))).to_string();
        end += m.get(0).expect("row").end();
    }
    let comment = captures(r#"comment="([^"]*)""#, attrs);
    let fallback = captures(r"DESCRIPTION:\s*→(.*?)¶", body);
    let blurb = match comment.first() {
        Some(m) => unescape(&m[1])?,
        None => fallback
            .first()
            .map_or(String::new(), |m| py::strip(&m[1]).into()),
    };
    let blurb = blurb.replace("_x000a_", " ").replace("_x000D_", " ");
    Ok((
        text,
        sub(r"\s{2,}", py::strip(blurb.trim_start_matches('→')), " "),
    ))
}
pub fn source_modules(src: &Path) -> Result<BTreeMap<String, String>> {
    let mut modules = BTreeMap::new();
    for path in txt_files(src)? {
        for st in statements(&read_text(&path)?) {
            for m in captures(NAME, &st) {
                modules.insert(
                    format!("oz.{}", m[1]),
                    path.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    Ok(modules)
}
fn index_header(csv: &Csv, fields: &[String], path: &Path) -> Result<()> {
    // DictReader's previous-name map is read before Python validates the header.
    if !csv.rows.is_empty() && !csv.headers.iter().any(|h| h == "function") {
        return Err(py::repr_str("function"));
    }
    if csv.headers != fields {
        return Err(format!(
            "{} has unexpected columns: [{}]",
            display(path),
            csv.headers
                .iter()
                .map(|s| py::repr_str(s))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(())
}
pub fn render_index(
    path: &Path,
    book: &str,
    modules: &BTreeMap<String, String>,
) -> Result<Option<String>> {
    let csv = Csv::read(path)?;
    let fields = [
        "function",
        "module",
        "previous_name",
        "signature",
        "description",
    ]
    .map(String::from)
    .to_vec();
    index_header(&csv, &fields, path)?;
    let previous = csv
        .rows
        .iter()
        .map(|r| {
            (
                csv.get(r, "function").unwrap_or(""),
                csv.get(r, "previous_name").unwrap_or(""),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let names = shipped_names(book)?.into_iter().collect::<BTreeMap<_, _>>();
    let mut after = csv_row(&fields);
    for (name, (attrs, body)) in names {
        let (sig, desc) = index_fields(&attrs, &body, name.rsplit('.').next().unwrap_or(""))?;
        after.push_str(&csv_row(&[
            name.clone(),
            modules.get(&name).cloned().unwrap_or_default(),
            previous.get(name.as_str()).copied().unwrap_or("").into(),
            sig,
            desc,
        ]));
    }
    Ok(if read_sig(path)? == after {
        None
    } else {
        Some(after)
    })
}
pub fn run(workbook: &Path, src: &Path, check: bool, index: Option<&Path>) -> Result<Vec<String>> {
    let compiled = compile_sources(src)?;
    let mut parts = read_parts(workbook)?;
    let book = read_book(&parts)?;
    let (new_book, mut changed) = apply(&book, &compiled)?;
    if check {
        return Ok(changed);
    }
    let modules = compiled
        .iter()
        .map(|c| (c.name.clone(), c.module.clone()))
        .collect();
    let new_index = if let Some(path) = index {
        render_index(path, &new_book, &modules)?
    } else {
        None
    };
    if !changed.is_empty() {
        parts.insert(BOOK.into(), new_book.into_bytes());
        write_deterministic(workbook, &parts)?;
    }
    if let (Some(path), Some(text)) = (index, new_index) {
        write_bytes(path, text.as_bytes())?;
        changed.push(basename(path));
    }
    Ok(changed)
}
fn summary(changed: &[String], check: bool, workbook: &Path, src: &Path) -> Vec<String> {
    let first = if changed.is_empty() {
        if check {
            "every defined name already matches src/".into()
        } else {
            "every defined name already matches src/; no changes".into()
        }
    } else {
        format!(
            "{}: {}",
            if check {
                "would recompile"
            } else {
                "recompiled"
            },
            changed.join(", ")
        )
    };
    let last = if check {
        format!(
            "OK: {} checked against {}/",
            display(workbook),
            display(src)
        )
    } else {
        format!("OK: {}", display(workbook))
    };
    vec![first, last]
}
pub fn command(args: &[String]) -> Output {
    let mut paths = Vec::new();
    let mut check = false;
    let mut index = None;
    for arg in args {
        if arg == "--check" {
            check = true;
        } else if let Some(p) = arg.strip_prefix("--index=") {
            index = Some(Path::new(p));
        } else if arg.starts_with("--") {
            return Output::stderr(
                "FAIL: usage: ozzit compile_sources [workbook] [src dir] [--check] [--index=functions.csv]",
            );
        } else {
            paths.push(arg);
        }
    }
    if paths.len() > 2 {
        return Output::stderr("FAIL: usage: ozzit compile_sources [workbook] [src dir] [--check]");
    }
    let workbook = Path::new(paths.first().map_or("ozzit.xlsx", |s| s.as_str()));
    let src = Path::new(paths.get(1).map_or("src", |s| s.as_str()));
    if !workbook.is_file() {
        return Output::stderr(format!("FAIL: no such workbook: {}", display(workbook)));
    }
    match run(workbook, src, check, index) {
        Err(e) => Output::stderr(format!("FAIL: {e}")),
        Ok(changed) => Output::ok(summary(&changed, check, workbook, src)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, stored: &str, comment: &str) -> Compiled {
        Compiled {
            name: name.into(),
            module: "Test".into(),
            body: stored.into(),
            stored: stored.into(),
            comment: comment.into(),
        }
    }

    #[test]
    fn defined_name_scanner_skips_empty_oz_name() {
        let book = "<definedName name=\"oz.\">0</definedName><definedName name=\"oz.Alpha\">1</definedName>";
        let shipped = shipped_names(book).unwrap();
        assert_eq!(shipped.len(), 1);
        assert_eq!(shipped["oz.Alpha"].1, "1");
    }

    #[test]
    fn strip_comment_attrs_handles_single_multiple_and_unclosed() {
        assert_eq!(
            strip_comment_attrs(" localSheetId=\"0\""),
            " localSheetId=\"0\""
        );
        assert_eq!(
            strip_comment_attrs(" comment=\"a\" hidden=\"1\" comment=\"b\""),
            " hidden=\"1\""
        );
        assert_eq!(
            strip_comment_attrs(" comment=\"unclosed"),
            " comment=\"unclosed"
        );
    }

    #[test]
    fn insert_names_preserves_case_collision_splice_order_and_errors() {
        let book = "<definedNames><definedName name=\"oz.\">0</definedName><definedName name=\"oz.Alpha\">1</definedName><definedName name=\"oz.Zeta\">2</definedName></definedNames>";
        let out = insert_names(
            book,
            &[
                item("oz.Beta", "1", "b1"),
                item("oz.beta", "2", "b2"),
                item("oz.Gamma", "3", "g"),
            ],
        )
        .unwrap();
        let names = captures(r#"name="(oz\.[^"]+)""#, &out)
            .into_iter()
            .map(|m| m[1].clone())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            ["oz.Alpha", "oz.beta", "oz.Gamma", "oz.Beta", "oz.Zeta"]
        );

        let broken = "<definedName name=\"oz.Alpha\">1";
        assert_eq!(
            insert_names(broken, &[item("oz.Beta", "1", "")]).unwrap_err(),
            "substring not found"
        );
        let unclosed_attr = "<definedName name=\"oz.Alpha";
        assert!(
            insert_names(unclosed_attr, &[item("oz.Beta", "1", "")])
                .unwrap_err()
                .contains("sorts before every shipped name")
        );
    }

    #[test]
    fn apply_handles_duplicate_attrs_unchanged_and_comment_only_update() {
        let book = concat!(
            "<definedNames>",
            "<definedName name=\"oz.Alpha\" localSheetId=\"0\">1</definedName>",
            "<definedName name=\"oz.Alpha\" comment=\"old\"> 1 </definedName>",
            "<definedName name=\"oz.Beta\" comment=\"same\">2</definedName>",
            "</definedNames>"
        );
        let (out, changed) = apply(
            book,
            &[item("oz.Alpha", "1", "new"), item("oz.Beta", "2", "same")],
        )
        .unwrap();
        assert_eq!(changed, ["oz.Alpha"]);
        assert!(out.contains("<definedName name=\"oz.Alpha\" localSheetId=\"0\">1</definedName>"));
        assert!(out.contains("<definedName name=\"oz.Alpha\" comment=\"new\"> 1 </definedName>"));
        assert!(out.contains("<definedName name=\"oz.Beta\" comment=\"same\">2</definedName>"));

        let (noop, changed_noop) = apply(
            &out,
            &[item("oz.Alpha", "1", "new"), item("oz.Beta", "2", "same")],
        )
        .unwrap();
        assert!(changed_noop.is_empty());
        assert_eq!(noop, out);
    }

    #[test]
    fn apply_reports_declared_name_missing_from_workbook() {
        assert_eq!(
            apply("<definedNames/>", &[item("oz.Missing", "1", "")]).unwrap_err(),
            "oz.Missing is declared in src/ but does not ship; add it first"
        );
    }
}
