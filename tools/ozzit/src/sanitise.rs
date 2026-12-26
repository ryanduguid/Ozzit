// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Strip the parts Excel adds on save and rebuild the archive deterministically.
//!
//! An Excel save adds printer settings, the save path, always-calculate flags,
//! empty relationship parts, rewritten content types, session state and
//! `_xlfn._LONGTEXT` splits of long literals. All of it is removed or pinned and
//! the archive is rewritten sorted at a fixed timestamp, so 2 saves of the same
//! content produce the same bytes. No formula or cached value is evaluated.
use crate::{archive::*, common::*, py};
use std::path::Path;

const CUSTOMPROP_CT: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.customProperty";
const FIXED_STAMP: &str = "2026-01-01T00:00:00Z";
/// The Excel window every save records: maximised at the origin, a common size.
const FIXED_WINDOW: &str = r#"xWindow="0" yWindow="0" windowWidth="28800" windowHeight="16000""#;
/// Excel's own split of a string literal over 255 characters.
const LONGTEXT: &str = r#"_xlfn\._LONGTEXT\(("(?:[^"]|"")*"(?:,"(?:[^"]|"")*")+)\)"#;

/// `parts[name].decode("utf-8")`; a missing part fails as Python's `KeyError`.
fn part(parts: &Parts, name: &str) -> Result<String> {
    decode(parts.get(name).ok_or_else(|| py::repr_str(name))?)
}

fn count(pattern: &str, text: &str) -> usize {
    re(pattern).find_iter(text).count()
}

/// Join each `_xlfn._LONGTEXT("a","b")` back into `"ab"`; return the text and the count.
pub fn fold_longtext(text: &str) -> (String, usize) {
    let folded = count(LONGTEXT, text);
    let text = sub_fn(LONGTEXT, text, |m| {
        let joined = captures(r#""((?:[^"]|"")*)""#, &m[1])
            .into_iter()
            .map(|c| c[1].clone())
            .collect::<String>();
        format!("\"{joined}\"")
    });
    (text, folded)
}

/// `rb"<Relationships[^>]*>\s*</Relationships>"`, searched in the raw bytes.
fn empty_relationships(bytes: &[u8]) -> bool {
    const OPEN: &[u8] = b"<Relationships";
    const CLOSE: &[u8] = b"</Relationships>";
    let mut pos = 0;
    while let Some(rel) = bytes[pos..].iter().position(|&b| b == b'<') {
        let i = pos + rel;
        if bytes[i..].starts_with(OPEN) {
            let Some(end) = bytes[i + OPEN.len()..].iter().position(|&b| b == b'>') else {
                return false;
            };
            let rest = &bytes[i + OPEN.len() + end + 1..];
            let body = rest
                .iter()
                .position(|b| !b" \t\n\r\x0b\x0c".contains(b))
                .unwrap_or(rest.len());
            if rest[body..].starts_with(CLOSE) {
                return true;
            }
        }
        pos = i + 1;
    }
    false
}

fn drop_printers(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // Printer settings: parts, then the relationships, then the pageSetup
    // attributes that referenced them.
    let before = parts.len();
    parts.retain(|n, _| !n.starts_with("xl/printerSettings/"));
    let removed = before - parts.len();
    if removed > 0 {
        log.push(format!("removed {removed} printerSettings parts"));
    }
    for name in parts
        .keys()
        .filter(|n| n.ends_with(".rels"))
        .cloned()
        .collect::<Vec<_>>()
    {
        let text = part(parts, &name)?;
        let new = sub(
            r#"<Relationship[^>]*Target="[^"]*printerSettings[^"]*"[^>]*/>"#,
            &text,
            "",
        );
        if new != text {
            parts.insert(name, new.into_bytes());
        }
    }
    Ok(())
}

fn clear_page_setup(parts: &mut Parts, sheets: &[String], log: &mut Vec<String>) -> Result<()> {
    let mut cleared = 0;
    for name in sheets {
        let text = part(parts, name)?;
        if !text.contains("r:id=") {
            continue;
        }
        let new = sub_fn(
            &bounded(r#"(<pageSetup\b[^>]*?)\s+r:id="[^"]*""#),
            &text,
            |m| m[1].to_string(),
        );
        if new != text {
            parts.insert(name.clone(), new.into_bytes());
            cleared += 1;
        }
    }
    if cleared > 0 {
        log.push(format!("cleared pageSetup r:id on {cleared} sheets"));
    }
    Ok(())
}

fn pin_content_types(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // Content types: printer Overrides gone, .bin default back at custom
    // properties, per-part customProperty Overrides dropped.
    let types = "[Content_Types].xml";
    let ct = part(parts, types)?;
    let before = py::char_len(&ct);
    let mut ct = sub(
        r#"<Override[^>]*PartName="/xl/printerSettings/[^"]*"[^>]*/>"#,
        &ct,
        "",
    );
    if ct.contains(r#"<Default Extension="bin""#) {
        ct = sub(
            r#"<Default Extension="bin"[^>]*/>"#,
            &ct,
            &format!(r#"<Default Extension="bin" ContentType="{CUSTOMPROP_CT}"/>"#),
        );
        ct = sub(
            r#"<Override[^>]*PartName="/xl/customProperty\d+\.bin"[^>]*/>"#,
            &ct,
            "",
        );
    }
    let after = py::char_len(&ct);
    parts.insert(types.into(), ct.into_bytes());
    if after != before {
        log.push(format!("{types} {before} -> {after} bytes"));
    }
    Ok(())
}

fn drop_save_path(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // The save path.
    let wb = part(parts, BOOK)?;
    let absolute = count(r"<x15ac:absPath[^>]*/>", &wb);
    if absolute > 0 {
        let wb = sub(r"<x15ac:absPath[^>]*/>", &wb, "");
        let wb = sub(
            r"<mc:AlternateContent[^>]*>\s*<mc:Choice[^>]*>\s*</mc:Choice>\s*</mc:AlternateContent>",
            &wb,
            "",
        );
        parts.insert(BOOK.into(), wb.into_bytes());
        log.push(format!("removed {absolute} x15ac:absPath"));
    }
    Ok(())
}

fn fold_book_longtext(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // Long string literals Excel split on save.
    let (wb, folded) = fold_longtext(&part(parts, BOOK)?);
    if folded > 0 {
        parts.insert(BOOK.into(), wb.into_bytes());
        log.push(format!(
            "folded {folded} _LONGTEXT literal(s) in defined names"
        ));
    }
    Ok(())
}

fn is_word_after(bytes: &[u8], pos: usize) -> bool {
    let Some(&b) = bytes.get(pos) else {
        return false;
    };
    if b.is_ascii() {
        b.is_ascii_alphanumeric() || b == b'_'
    } else {
        std::str::from_utf8(&bytes[pos..])
            .ok()
            .and_then(|s| s.chars().next())
            .is_some_and(py::is_word)
    }
}

fn find_cell_open(bytes: &[u8], from: usize) -> Option<usize> {
    let mut pos = from;
    while pos + 2 <= bytes.len() {
        let rel = bytes[pos..].iter().position(|&b| b == b'<')?;
        let at = pos + rel;
        if bytes.get(at + 1) == Some(&b'c') && !is_word_after(bytes, at + 2) {
            return Some(at);
        }
        pos = at + 1;
    }
    None
}

/// From `body`, return the end offset of `</c>` if it precedes any later `<c\b`.
fn find_cell_close(bytes: &[u8], body: usize) -> Option<usize> {
    let mut pos = body;
    while let Some(rel) = bytes[pos..].iter().position(|&b| b == b'<') {
        let at = pos + rel;
        if bytes[at..].starts_with(b"</c>") {
            return Some(at + 4);
        }
        if bytes.get(at + 1) == Some(&b'c') && !is_word_after(bytes, at + 2) {
            return None;
        }
        pos = at + 1;
    }
    None
}

/// Next match span of `(?s)<c\b(?:(?!</c>|<c\b).)*?</c>|<c\b[^>]*/>` from `from`.
fn next_cell_span(text: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut search = from;
    while let Some(start) = find_cell_open(bytes, search) {
        let body = start + 2;
        if let Some(end) = find_cell_close(bytes, body) {
            return Some((start, end));
        }
        let gt = body + bytes[body..].iter().position(|&b| b == b'>')?;
        if gt > body && bytes[gt - 1] == b'/' {
            return Some((start, gt + 1));
        }
        search = body;
    }
    None
}

fn clear_calc_flags(parts: &mut Parts, sheets: &[String], log: &mut Vec<String>) -> Result<()> {
    // Always-calculate flags belong on CELL() formulas and nowhere else.
    let mut flags = 0;
    for name in sheets {
        let text = part(parts, name)?;
        if !text.contains(r#"ca="1""#) && !text.contains(r#"aca="1""#) {
            continue;
        }
        let mut out = String::new();
        let mut last = 0;
        let mut hits = 0;
        let mut pos = 0;
        while let Some((start, end)) = next_cell_span(&text, pos) {
            let cell = &text[start..end];
            if !cell.contains("CELL(")
                && (cell.contains(r#"ca="1""#) || cell.contains(r#"aca="1""#))
            {
                if hits == 0 {
                    out.reserve(text.len());
                }
                hits += 1;
                out.push_str(&text[last..start]);
                out.push_str(&cell.replace(r#" aca="1""#, "").replace(r#" ca="1""#, ""));
                last = end;
            }
            pos = end;
        }
        if hits > 0 {
            out.push_str(&text[last..]);
            parts.insert(name.clone(), out.into_bytes());
            flags += hits;
        }
    }
    if flags > 0 {
        log.push(format!("cleared always-calculate flags on {flags} cells"));
    }
    Ok(())
}

fn pin_session(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // Session state: who saved, when, from what window, with which build.
    let mut session = 0;
    let core = part(parts, "docProps/core.xml")?;
    // The last editor becomes the creator when the file names one and is dropped
    // when it does not; the save time is pinned either way.
    let editor = captures(r"<dc:creator>([^<]*)</dc:creator>", &core)
        .first()
        .map_or(String::new(), |c| {
            format!("<cp:lastModifiedBy>{}</cp:lastModifiedBy>", c[1])
        });
    let new_core = sub(
        r"<cp:lastModifiedBy>[^<]*</cp:lastModifiedBy>",
        &core,
        &editor,
    );
    let new_core = sub_fn(
        r#"(<dcterms:modified xsi:type="dcterms:W3CDTF">)[^<]*(</dcterms:modified>)"#,
        &new_core,
        |m| format!("{}{FIXED_STAMP}{}", &m[1], &m[2]),
    );
    if new_core != core {
        parts.insert("docProps/core.xml".into(), new_core.into_bytes());
        session += 1;
    }
    let wb = part(parts, BOOK)?;
    let mut new_wb = sub(&bounded(r"<xr:revisionPtr\b[^>]*/>"), &wb, "");
    let view = re(&bounded(r"<workbookView\b[^>]*>"));
    if let Some(found) = view.find(&new_wb).ok().flatten() {
        let tag = sub(
            r#"\s+(?:xWindow|yWindow|windowWidth|windowHeight)="[^"]*""#,
            found.as_str(),
            "",
        )
        .replacen("<workbookView", &format!("<workbookView {FIXED_WINDOW}"), 1);
        new_wb.replace_range(found.range(), &tag);
    }
    let new_wb = sub_fn(
        &bounded(r#"(<fileVersion\b[^>]*?)\s+rupBuild="[^"]*""#),
        &new_wb,
        |m| m[1].to_string(),
    );
    if new_wb != wb {
        parts.insert(BOOK.into(), new_wb.into_bytes());
        session += 1;
    }
    if session > 0 {
        log.push(format!("pinned session state in {session} part(s)"));
    }
    Ok(())
}

fn drop_empty_rels(parts: &mut Parts, log: &mut Vec<String>) -> Result<()> {
    // Rels parts with nothing left in them.
    let before = parts.len();
    parts.retain(|n, b| !(n.starts_with("xl/worksheets/_rels/") && empty_relationships(b)));
    let dropped = before - parts.len();
    if dropped > 0 {
        log.push(format!("dropped {dropped} empty worksheet rels"));
    }
    Ok(())
}

/// Sanitise the workbook in place and return the log of what changed.
pub fn sanitise(workbook: &Path) -> Result<Vec<String>> {
    let mut parts = read_parts(workbook)?;
    let mut log = Vec::new();

    drop_printers(&mut parts, &mut log)?;
    let sheets = parts
        .keys()
        .filter(|n| n.starts_with("xl/worksheets/sheet"))
        .cloned()
        .collect::<Vec<_>>();
    clear_page_setup(&mut parts, &sheets, &mut log)?;
    pin_content_types(&mut parts, &mut log)?;
    drop_save_path(&mut parts, &mut log)?;
    fold_book_longtext(&mut parts, &mut log)?;
    clear_calc_flags(&mut parts, &sheets, &mut log)?;
    pin_session(&mut parts, &mut log)?;
    drop_empty_rels(&mut parts, &mut log)?;
    let canonical = deterministic_bytes(&parts)?;
    if log.is_empty() && read_bytes(workbook)? == canonical {
        return Ok(vec!["already clean".into()]);
    }
    if log.is_empty() {
        log.push("canonicalised archive metadata and compression".into());
    }
    replace_atomically(workbook, &canonical)?;
    Ok(log)
}

/// `f"{n:,}"`.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn command(args: &[String]) -> Output {
    command_with(args, sanitise)
}

fn command_with(args: &[String], sanitise: impl Fn(&Path) -> Result<Vec<String>>) -> Output {
    let [workbook] = args else {
        return Output::stderr("FAIL: usage: ozzit sanitise_workbook ozzit.xlsx");
    };
    let shown = py::PyPath::new(workbook);
    let path = shown.fs();
    if !path.is_file() {
        return Output::stderr(format!("FAIL: no such workbook: {shown}"));
    }
    let log = match sanitise(&path) {
        Ok(log) => log,
        Err(e) => return Output::stderr(format!("FAIL: cannot sanitise {shown}: {e}")),
    };
    let size = match std::fs::metadata(&path) {
        Ok(meta) => meta.len(),
        Err(e) => return Output::failure(format!("FAIL: {}", io_error(&e, &path))),
    };
    let mut out = log;
    out.push(format!("OK: {shown} sanitised, {} bytes", thousands(size)));
    Output::ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_match_covers_shared_formula_follower_to_end_tag() {
        let cell = concat!(
            "<c ca=\"1\" r=\"A31\" s=\"121\" t=\"str\">",
            "<f t=\"shared\" si=\"0\"/><v>Town Hall</v></c>"
        );
        assert_eq!(next_cell_span(cell, 0), Some((0, cell.len())));
    }

    #[test]
    fn cell_match_respects_boundaries_self_closing_and_unicode() {
        let text = concat!(
            "<col min=\"1\"/><cell ca=\"1\"/><cλ ca=\"1\"/>",
            "<c r=\"A1\" ca=\"1\"/><c r=\"A2\" ca=\"1\"><v>2</v></c>",
            "<c r=\"A3\" ca=\"1\""
        );
        let first = text.find("<c r=\"A1\"").unwrap();
        let second = text.find("<c r=\"A2\"").unwrap();
        let third = text.find("<c r=\"A3\"").unwrap();
        assert_eq!(next_cell_span(text, 0), Some((first, second)));
        assert_eq!(next_cell_span(text, second), Some((second, third)));
        assert_eq!(next_cell_span(text, third), None);
        assert_eq!(next_cell_span("<c", 0), None);
        assert_eq!(next_cell_span("<a", 0), None);
        assert_eq!(next_cell_span("<c r=\"A1\" ca=\"1\"><x>", 0), None);
    }

    #[test]
    fn clear_calc_flags_skips_col_cell_and_unicode_and_keeps_cell_fn() {
        let sheet = concat!(
            "<worksheet>",
            "<col ca=\"1\"/><cell ca=\"1\"/><cλ ca=\"1\"/>",
            "<c r=\"A1\" ca=\"1\" aca=\"1\"><f>1+1</f></c>",
            "<c r=\"A2\" ca=\"1\"><f>CELL(\"filename\")</f></c>",
            "<c r=\"A3\" ca=\"1\"/>",
            "</worksheet>"
        );
        let mut parts = Parts::new();
        parts.insert("xl/worksheets/sheet1.xml".into(), sheet.as_bytes().to_vec());
        let mut log = Vec::new();
        clear_calc_flags(&mut parts, &["xl/worksheets/sheet1.xml".into()], &mut log).unwrap();
        let out = std::str::from_utf8(&parts["xl/worksheets/sheet1.xml"]).unwrap();
        assert_eq!(log, ["cleared always-calculate flags on 2 cells"]);
        assert!(out.contains("<col ca=\"1\"/><cell ca=\"1\"/><cλ ca=\"1\"/>"));
        assert!(out.contains("<c r=\"A1\"><f>1+1</f></c>"));
        assert!(out.contains("<c r=\"A2\" ca=\"1\"><f>CELL(\"filename\")</f></c>"));
        assert!(out.contains("<c r=\"A3\"/>"));
    }

    #[test]
    fn an_unterminated_relationships_tag_is_not_empty() {
        assert!(!empty_relationships(b"<Relationships"));
        assert!(empty_relationships(
            b"<Relationships x=\"1\"> </Relationships>"
        ));
        assert!(!empty_relationships(
            b"<Relationships><Relationship Id=\"rId1\"/></Relationships>"
        ));
    }

    #[test]
    fn a_workbook_without_a_view_keeps_its_other_session_pins() {
        let mut parts = Parts::new();
        parts.insert("docProps/core.xml".into(), b"<cp:coreProperties/>".to_vec());
        parts.insert(
            BOOK.into(),
            br#"<workbook><fileVersion appName="xl" rupBuild="1"/></workbook>"#.to_vec(),
        );
        let mut log = Vec::new();
        pin_session(&mut parts, &mut log).unwrap();
        assert_eq!(
            parts[BOOK],
            br#"<workbook><fileVersion appName="xl"/></workbook>"#
        );
        assert_eq!(log, ["pinned session state in 1 part(s)"]);
    }

    #[test]
    fn a_workbook_gone_after_sanitising_fails_the_size_report() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("book.xlsx");
        std::fs::write(&path, b"x").unwrap();
        let output = command_with(&[path.display().to_string()], |p| {
            std::fs::remove_file(p).map_err(|e| e.to_string())?;
            Ok(vec![])
        });
        assert_eq!(output.code, 1);
        assert!(
            output.out[0].starts_with("FAIL: [Errno 2] "),
            "{:?}",
            output.out
        );
    }
}
