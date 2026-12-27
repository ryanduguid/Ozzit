// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `ozzit audit`: a read-only review of any workbook for hard-coded numbers that
//! break a formula run, external links whose target is missing, hidden defined
//! names and sheets, and the reference checks in `audit_refs`. It reads the
//! archive and writes nothing.
use crate::archive::{BOOK, Parts, read_selected_inventory};
use crate::common::{Output, Result, column_number, sub_fn};
use crate::workbook::xml_part;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// An A1 cell, trim-operator cell range (`.:.`, `.:`, `:.`), whole-column or
/// whole-row reference outside a name, a function call or a structured
/// reference: groups 1 to 9, 10 to 14 and 15 to 19. Ordinary `:` cell ranges
/// normalise each endpoint independently so an out-of-range defined name like
/// `XFE1` does not suppress normalisation of the valid endpoint.
const REFERENCE: &str = r"(?<![A-Za-z0-9_.$\[\]])(?:(\$?)([A-Z]{1,3})(\$?)([0-9]{1,7})(?:(\.:\.?|:\.)(\$?)([A-Z]{1,3})(\$?)([0-9]{1,7}))?|(\$?)([A-Z]{1,3})(\.?:\.?)(\$?)([A-Z]{1,3})|(\$?)([0-9]{1,7})(\.?:\.?)(\$?)([0-9]{1,7}))(?![A-Za-z0-9_.(\[])";
pub(crate) const MAX_COLUMN: usize = 16_384;
pub(crate) const MAX_ROW: usize = 1_048_576;
/// More bytes than any formula Excel writes: it allows 8,192 characters, which the
/// `_xlfn.` and `_xlpm.` prefixes in a file can multiply. The patterns here can run
/// out of stack on a formula of a million characters.
const MAX_FORMULA: usize = 1 << 17;

enum Cell {
    /// A formula's references in relative R1C1 form, equal for cells that
    /// follow one pattern.
    Formula(String),
    Number(String),
}

pub(crate) struct Sheet {
    pub(crate) name: String,
    pub(crate) state: String,
    pub(crate) part: Option<String>,
}

pub(crate) fn attr<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name() == name)
        .map(|a| a.value())
}

pub(crate) fn children<'a, 'i>(
    node: Node<'a, 'i>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children().filter(move |n| n.tag_name().name() == name)
}

/// Whether an element of this name holds formula text.
pub(crate) fn holds_formula(name: &str) -> bool {
    matches!(
        name,
        "f" | "formula" | "formula1" | "formula2" | "definedName"
    )
}

pub(crate) fn a1((row, column): (usize, usize)) -> String {
    format!("{}{row}", crate::common::column_letters(column))
}

/// The (row, column) of an A1 address, or `None` past the sheet's last row or column.
pub(crate) fn parse_a1(reference: &str) -> Option<(usize, usize)> {
    let split = reference.find(|c: char| c.is_ascii_digit())?;
    let (column, row) = reference.split_at(split);
    if !(1..=3).contains(&column.len()) || !column.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let at = (row.parse().ok()?, column_number(column));
    (at.0 <= MAX_ROW && at.1 <= MAX_COLUMN).then_some(at)
}

fn offset(absolute: bool, value: usize, host: usize, axis: char) -> String {
    if absolute {
        format!("{axis}{value}")
    } else {
        format!("{axis}[{}]", value as i64 - host as i64)
    }
}

fn row(dollar: &str, digits: &str, host: usize) -> Option<String> {
    let row = digits.parse().ok().filter(|r| (1..=MAX_ROW).contains(r))?;
    Some(offset(!dollar.is_empty(), row, host, 'R'))
}

fn column(dollar: &str, letters: &str, host: usize) -> Option<String> {
    let column = Some(column_number(letters)).filter(|&c| c <= MAX_COLUMN)?;
    Some(offset(!dollar.is_empty(), column, host, 'C'))
}

/// One matched reference in R1C1 form, or `None` past the sheet's edge.
fn reference(m: &fancy_regex::Captures<'_, str>, host: (usize, usize)) -> Option<String> {
    let group = |i: usize| m.get(i).map_or("", |g| g.as_str());
    if m.get(2).is_some() {
        let first = row(group(3), group(4), host.0)? + &column(group(1), group(2), host.1)?;
        if m.get(7).is_some() {
            let second = row(group(8), group(9), host.0)? + &column(group(6), group(7), host.1)?;
            Some(first + group(5) + &second)
        } else {
            Some(first)
        }
    } else if m.get(11).is_some() {
        Some(
            column(group(10), group(11), host.1)?
                + group(12)
                + &column(group(13), group(14), host.1)?,
        )
    } else {
        Some(row(group(15), group(16), host.0)? + group(17) + &row(group(18), group(19), host.0)?)
    }
}

/// The formula with each A1 reference rewritten relative to the cell at `host`.
/// String literals, quoted sheet names and structured-reference brackets stay
/// as written.
fn relative(formula: &str, host: (usize, usize)) -> String {
    let mut out = String::with_capacity(formula.len());
    let mut chunk = String::new();
    let flush = |chunk: &mut String, out: &mut String| {
        if !chunk.is_empty() {
            out.push_str(&sub_fn(REFERENCE, chunk, |m| {
                reference(m, host).unwrap_or_else(|| m[0].to_owned())
            }));
            chunk.clear();
        }
    };
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' {
            flush(&mut chunk, &mut out);
            out.push(c);
            let mut depth = 1usize;
            while let Some(d) = chars.next() {
                out.push(d);
                match d {
                    '\'' => out.extend(chars.next()),
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        } else if c == '"' || c == '\'' {
            flush(&mut chunk, &mut out);
            out.push(c);
            while let Some(d) = chars.next() {
                out.push(d);
                if d == c {
                    if chars.peek() == Some(&c) {
                        out.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
            }
        } else {
            chunk.push(c);
        }
    }
    flush(&mut chunk, &mut out);
    out
}

/// Walk each worksheet `<row>` and `<c>` cell with its resolved `(row, column)`. One
/// that gives no usable address follows the cell or row before it.
pub(crate) fn walk_cells<'a, 'i>(
    doc: &'a Document<'i>,
    mut visit: impl FnMut(Node<'a, 'i>, (usize, usize)),
) {
    let mut row = 0;
    for row_node in doc.descendants().filter(|n| n.tag_name().name() == "row") {
        row = attr(row_node, "r")
            .and_then(|r| r.parse().ok())
            .filter(|&r| r <= MAX_ROW)
            .unwrap_or(row + 1);
        let mut column = 0;
        for cell in children(row_node, "c") {
            let at = attr(cell, "r")
                .and_then(parse_a1)
                .unwrap_or((row, column + 1));
            column = at.1;
            visit(cell, at);
        }
    }
}

/// Each formula and plain number cell by (row, column). A shared formula's
/// dependants take its anchor's pattern, which relative form keeps unchanged.
fn cells(doc: &Document<'_>) -> BTreeMap<(usize, usize), Cell> {
    let mut out = BTreeMap::new();
    let mut shared = HashMap::new();
    walk_cells(doc, |cell, at| {
        if let Some(found) = classify(cell, at, &mut shared) {
            out.insert(at, found);
        }
    });
    out
}

fn classify(
    cell: Node<'_, '_>,
    at: (usize, usize),
    shared: &mut HashMap<String, String>,
) -> Option<Cell> {
    if let Some(f) = children(cell, "f").next() {
        let text = f.text().unwrap_or_default();
        let index = (attr(f, "t") == Some("shared"))
            .then(|| attr(f, "si"))
            .flatten();
        let pattern = match index {
            Some(si) if text.is_empty() => shared.get(si)?.clone(),
            Some(si) => shared
                .entry(si.to_owned())
                .or_insert_with(|| relative(text, at))
                .clone(),
            None => relative(text, at),
        };
        return Some(Cell::Formula(pattern));
    }
    if !matches!(attr(cell, "t"), None | Some("n")) {
        return None;
    }
    let value = children(cell, "v").next()?.text()?;
    Some(Cell::Number(value.to_owned()))
}

pub(crate) fn quoted(sheet: &str) -> String {
    let plain = sheet
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        && !sheet.starts_with(|c: char| c.is_ascii_digit());
    if plain {
        sheet.to_owned()
    } else {
        format!("'{}'", sheet.replace('\'', "''"))
    }
}

fn overrides(sheet: &str, cells: &BTreeMap<(usize, usize), Cell>) -> Vec<String> {
    let pattern = |at: (usize, usize)| match cells.get(&at) {
        Some(Cell::Formula(p)) => Some(p),
        _ => None,
    };
    let mut out = Vec::new();
    for (&(row, column), cell) in cells {
        let Cell::Number(value) = cell else { continue };
        let sides = [
            ((row, column.wrapping_sub(1)), (row, column + 1)),
            ((row.wrapping_sub(1), column), (row + 1, column)),
        ];
        if let Some((before, after)) = sides
            .into_iter()
            .find(|&(b, a)| pattern(b).is_some() && pattern(b) == pattern(a))
        {
            out.push(format!(
                "hard-coded number: {}!{} holds {value} between {} and {}, formulas of one pattern",
                quoted(sheet),
                a1((row, column)),
                a1(before),
                a1(after)
            ));
        }
    }
    out
}

/// Each `(relationship id, target)` in a relationships part.
fn relationships(parts: &Parts, part: &str) -> Result<HashMap<String, (String, String)>> {
    let Some(bytes) = parts.get(part) else {
        return Ok(HashMap::new());
    };
    let doc = xml_part(part, bytes)?;
    Ok(doc
        .descendants()
        .filter(|n| n.tag_name().name() == "Relationship")
        .filter_map(|n| {
            let id = attr(n, "Id")?.to_owned();
            Some((
                id,
                (attr(n, "Type")?.to_owned(), attr(n, "Target")?.to_owned()),
            ))
        })
        .collect())
}

fn relationship_id<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name() == "id" && a.namespace().is_some())
        .map(|a| a.value())
}

/// A workbook relationship target as a part name.
fn part_name(target: &str) -> String {
    target
        .strip_prefix('/')
        .map_or_else(|| format!("xl/{target}"), str::to_owned)
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            // `from_str_radix` would read `+5` as 5.
            .filter(|h| !h.starts_with('+'))
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A decoded link target as a path: file:///C:/x.xlsx names C:/x.xlsx,
/// file:///home/x.xlsx and file://localhost/home/x.xlsx name /home/x.xlsx, and
/// file://server/share/x.xlsx names //server/share/x.xlsx. Others are paths already.
fn local_path(target: &str) -> String {
    let Some(rest) = target.strip_prefix("file://") else {
        return target.to_owned();
    };
    let rest = rest
        .strip_prefix("localhost")
        .filter(|r| r.starts_with('/'))
        .unwrap_or(rest);
    if !rest.starts_with(['/', '\\']) {
        format!("//{rest}")
    } else if rest.as_bytes().get(2) == Some(&b':') || rest.starts_with(r"/\\") {
        rest[1..].to_owned()
    } else {
        rest.to_owned()
    }
}

/// The POSIX paths a Mac volume-colon path can name: `Macintosh HD:Users:a.xlsx`
/// is `/Volumes/Macintosh HD/Users/a.xlsx`, or `/Users/a.xlsx` when that volume
/// is the startup disk. `None` for any other path, including a drive letter.
fn mac_volume_paths(path: &str) -> Option<[String; 2]> {
    let path = path.strip_prefix('/').unwrap_or(path);
    let (volume, rest) = path.split_once(':')?;
    let plain = |s: &str| !s.is_empty() && !s.contains(['/', '\\']);
    // An empty first folder would make `//rest`, which Windows reads as a server.
    let named = volume.chars().count() > 1 && !rest.starts_with(':');
    (named && plain(volume) && plain(rest)).then(|| {
        let rest = rest.replace(':', "/");
        [format!("/Volumes/{volume}/{rest}"), format!("/{rest}")]
    })
}

/// Why an external link's target is not usable, or `None` when its file exists.
fn missing_target(kind: &str, target: &str, base: &Path) -> Option<String> {
    if kind.ends_with("/xlPathMissing") {
        return Some(format!("targets {target}, which Excel marked missing"));
    }
    let lower = target.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(format!("targets {target}, a remote file not checked"));
    }
    let path = local_path(&percent_decoded(target));
    if let Some(paths) = mac_volume_paths(&path) {
        return (!paths.iter().any(|p| Path::new(p).exists()))
            .then(|| format!("targets {target}, a Mac volume path not found on this computer"));
    }
    // Windows signs in to the server such a path names, so a workbook could send
    // the reader's credentials to a server of its choice. `\??\UNC\server` names one too.
    if path.starts_with(['/', '\\']) && path[1..].starts_with(['/', '\\', '?']) {
        return Some(format!("targets {target}, a network file not checked"));
    }
    (!base.join(path).exists()).then(|| format!("targets {target}, which does not exist"))
}

fn external_links(parts: &Parts, book: &Document<'_>, base: &Path) -> Result<Vec<String>> {
    let rels = relationships(parts, "xl/_rels/workbook.xml.rels")?;
    let mut out = Vec::new();
    for reference in book
        .descendants()
        .filter(|n| n.tag_name().name() == "externalReference")
    {
        let Some((_, target)) = relationship_id(reference).and_then(|id| rels.get(id)) else {
            continue;
        };
        let part = part_name(target);
        let Some(bytes) = parts.get(&part) else {
            out.push(format!(
                "external link: {part} is missing from the workbook"
            ));
            continue;
        };
        let doc = xml_part(&part, bytes)?;
        let Some(book_ref) = doc
            .descendants()
            .find(|n| n.tag_name().name() == "externalBook")
        else {
            continue;
        };
        let (dir, file) = part.rsplit_once('/').unwrap_or(("", &part));
        let link_rels = relationships(parts, &format!("{dir}/_rels/{file}.rels"))?;
        let problem = match relationship_id(book_ref).and_then(|id| link_rels.get(id)) {
            Some((kind, target)) => missing_target(kind, target, base),
            None => Some("has no target".to_owned()),
        };
        if let Some(problem) = problem {
            out.push(format!("external link: {part} {problem}"));
        }
    }
    Ok(out)
}

fn sheets(book: &Document<'_>, rels: &HashMap<String, (String, String)>) -> Vec<Sheet> {
    book.descendants()
        .filter(|n| n.tag_name().name() == "sheet")
        .map(|n| Sheet {
            name: attr(n, "name").unwrap_or_default().to_owned(),
            state: attr(n, "state").unwrap_or("visible").to_owned(),
            part: relationship_id(n)
                .and_then(|id| rels.get(id))
                .map(|(_, target)| part_name(target)),
        })
        .collect()
}

fn hidden(book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let mut out = Vec::new();
    for sheet in sheets {
        match sheet.state.as_str() {
            "hidden" => out.push(format!("hidden sheet: {}", sheet.name)),
            "veryHidden" => out.push(format!("very hidden sheet: {}", sheet.name)),
            _ => {}
        }
    }
    for name in book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
        .filter(|n| matches!(attr(*n, "hidden"), Some("1" | "true")))
    {
        let scope = attr(name, "localSheetId")
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|i| sheets.get(i))
            .map(|s| format!(" (sheet {})", s.name))
            .unwrap_or_default();
        out.push(format!(
            "hidden name: {}{scope}",
            attr(name, "name").unwrap_or_default()
        ));
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum RichValueKind {
    Error(Option<String>),
    NonError,
}

fn rich_struct_is_error(parts: &Parts) -> Option<Vec<bool>> {
    let bytes = parts.get("xl/richData/rdrichvaluestructure.xml")?;
    let doc = xml_part("xl/richData/rdrichvaluestructure.xml", bytes).ok()?;
    Some(
        doc.descendants()
            .filter(|n| n.tag_name().name() == "s")
            .map(|n| attr(n, "t") == Some("_error"))
            .collect(),
    )
}

fn xlrichvalue_future_indices(meta_doc: &Document<'_>) -> Option<(usize, Vec<Option<usize>>)> {
    let type_idx = meta_doc
        .descendants()
        .find(|n| n.tag_name().name() == "metadataTypes")
        .and_then(|mt| {
            children(mt, "metadataType")
                .enumerate()
                .find(|(_, n)| attr(*n, "name") == Some("XLRICHVALUE"))
                .map(|(i, _)| i + 1)
        })?;
    let future = meta_doc.descendants().find(|n| {
        n.tag_name().name() == "futureMetadata" && attr(*n, "name") == Some("XLRICHVALUE")
    })?;
    let indices = children(future, "bk")
        .map(|bk| {
            bk.descendants()
                .find(|n| n.tag_name().name() == "rvb")
                .and_then(|rvb| attr(rvb, "i"))
                .and_then(|i| i.parse::<usize>().ok())
        })
        .collect();
    Some((type_idx, indices))
}

fn classify_rv(rv: Node<'_, '_>, struct_is_err: &[bool]) -> Option<RichValueKind> {
    let s_idx = attr(rv, "s").and_then(|s| s.parse::<usize>().ok())?;
    match struct_is_err.get(s_idx).copied() {
        Some(false) => Some(RichValueKind::NonError),
        Some(true) => Some(RichValueKind::Error(
            children(rv, "v")
                .filter_map(|v| v.text().map(str::trim))
                .find(|t| t.starts_with('#'))
                .map(str::to_owned),
        )),
        None => None,
    }
}

/// Resolve 1-based `vm` indices in `xl/metadata.xml` through `XLRICHVALUE`
/// `futureMetadata`/`rvb/@i` to `xl/richData/rdrichvalue.xml` and
/// `rdrichvaluestructure.xml`, distinguishing confirmed error rich values from
/// confirmed non-error rich values (such as `_localImage`).
fn rich_value_kinds(parts: &Parts) -> HashMap<usize, RichValueKind> {
    let (Some(meta_b), Some(rv_b), Some(struct_is_err)) = (
        parts.get("xl/metadata.xml"),
        parts.get("xl/richData/rdrichvalue.xml"),
        rich_struct_is_error(parts),
    ) else {
        return HashMap::new();
    };
    let (Ok(meta_doc), Ok(rv_doc)) = (
        xml_part("xl/metadata.xml", meta_b),
        xml_part("xl/richData/rdrichvalue.xml", rv_b),
    ) else {
        return HashMap::new();
    };
    let (Some((rv_type, future_rv)), Some(vm_node)) = (
        xlrichvalue_future_indices(&meta_doc),
        meta_doc
            .descendants()
            .find(|n| n.tag_name().name() == "valueMetadata"),
    ) else {
        return HashMap::new();
    };
    let rv_kinds: Vec<Option<RichValueKind>> = rv_doc
        .descendants()
        .filter(|n| n.tag_name().name() == "rv")
        .map(|rv| classify_rv(rv, &struct_is_err))
        .collect();
    let mut out = HashMap::new();
    for (idx, bk) in children(vm_node, "bk").enumerate() {
        let rc = children(bk, "rc")
            .find(|rc| attr(*rc, "t").and_then(|t| t.parse::<usize>().ok()) == Some(rv_type));
        if let Some(Some(kind)) = rc
            .and_then(|r| attr(r, "v"))
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|fb| future_rv.get(fb).copied().flatten())
            .and_then(|rv_idx| rv_kinds.get(rv_idx))
        {
            out.insert(idx + 1, kind.clone());
        }
    }
    out
}

fn cached_errors(
    sheet: &str,
    doc: &Document<'_>,
    rich_kinds: &HashMap<usize, RichValueKind>,
) -> Vec<String> {
    let mut out = Vec::new();
    walk_cells(doc, |cell, at| {
        if attr(cell, "t") != Some("e") {
            return;
        }
        let fallback = children(cell, "v")
            .next()
            .and_then(|v| v.text())
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .unwrap_or("#ERROR");
        let label = match attr(cell, "vm")
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|vm| rich_kinds.get(&vm))
        {
            Some(RichValueKind::NonError) => return,
            Some(RichValueKind::Error(Some(tok))) => tok.clone(),
            Some(RichValueKind::Error(None)) => format!("{fallback} (rich value error)"),
            None => fallback.to_owned(),
        };
        out.push(format!(
            "cached error: {}!{} holds {label}",
            quoted(sheet),
            a1(at)
        ));
    });
    out
}

/// Every finding for the workbook at `path`, in sheet, link, hidden and
/// reference-check order.
pub fn audit(path: &Path) -> Result<Vec<String>> {
    let (parts, _) = read_selected_inventory(path, |name| {
        name.ends_with(".xml") || name.ends_with(".rels")
    })?;
    for (name, bytes) in parts.iter().filter(|(_, b)| b.len() > MAX_FORMULA) {
        let too_long = |n: Node<'_, '_>| {
            holds_formula(n.tag_name().name()) && n.text().is_some_and(|t| t.len() > MAX_FORMULA)
        };
        if xml_part(name, bytes).is_ok_and(|doc| doc.descendants().any(too_long)) {
            return Err(format!("{name} holds a formula longer than Excel allows"));
        }
    }
    let book = xml_part(
        BOOK,
        parts
            .get(BOOK)
            .ok_or("there is no xl/workbook.xml in the archive")?,
    )?;
    let rels = relationships(&parts, "xl/_rels/workbook.xml.rels")?;
    let sheets = sheets(&book, &rels);
    let rich_kinds = rich_value_kinds(&parts);
    let mut out = Vec::new();
    for sheet in &sheets {
        let Some(bytes) = sheet.part.as_ref().and_then(|p| parts.get(p)) else {
            continue;
        };
        let doc = xml_part(sheet.part.as_deref().unwrap_or_default(), bytes)?;
        out.extend(overrides(&sheet.name, &cells(&doc)));
        out.extend(cached_errors(&sheet.name, &doc, &rich_kinds));
    }
    let base = path.parent().unwrap_or(Path::new(""));
    out.extend(external_links(&parts, &book, base)?);
    out.extend(hidden(&book, &sheets));
    out.extend(crate::audit_refs::findings(&parts, &book, &sheets));
    Ok(out)
}

/// `ozzit audit [workbook]`.
pub fn command(args: &[String]) -> Output {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        return Output::ok(vec!["usage: ozzit audit [workbook]".into()]);
    }
    if args.len() > 1 {
        return Output::stderr("FAIL: usage: ozzit audit [workbook]");
    }
    let workbook = args.first().map_or("ozzit.xlsx", String::as_str);
    match audit(Path::new(workbook)) {
        Ok(findings) => {
            let bad = format!("FOUND: {} finding(s) in {workbook}", findings.len());
            Output::report(findings, bad, format!("OK: {workbook}, no findings"))
        }
        Err(e) => Output::failure(format!("FAIL: cannot read {workbook}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_become_relative_or_stay_absolute() {
        assert_eq!(
            relative("A1+$B$2+C$3+$D4", (2, 2)),
            "R[-1]C[-1]+R2C2+R3C[1]+R[2]C4"
        );
        assert_eq!(relative("SUM(A1:B2)", (1, 1)), "SUM(R[0]C[0]:R[1]C[1])");
        assert_eq!(relative("Sheet2!A1", (1, 1)), "Sheet2!R[0]C[0]");
        assert_eq!(
            relative("SUM(B:$C)+SUM(2:$3)", (1, 1)),
            "SUM(C[1]:C3)+SUM(R[1]:R3)"
        );
        assert_eq!(relative("SUM(A:A)", (1, 2)), relative("SUM(B:B)", (1, 3)));
        assert_eq!(
            relative("SUM(A1.:.B2)+SUM($A1:.B$2)+SUM(A$1.:$B2)", (1, 1)),
            "SUM(R[0]C[0].:.R[1]C[1])+SUM(R[0]C1:.R2C[1])+SUM(R1C[0].:R[1]C2)"
        );
        assert_eq!(
            relative("SUM(A.:.B)+SUM(A:.B)+SUM(A.:B)", (1, 1)),
            "SUM(C[0].:.C[1])+SUM(C[0]:.C[1])+SUM(C[0].:C[1])"
        );
        assert_eq!(
            relative("SUM(1.:.5)+SUM(1:.5)+SUM(1.:5)", (1, 1)),
            "SUM(R[0].:.R[4])+SUM(R[0]:.R[4])+SUM(R[0].:R[4])"
        );
        assert_ne!(
            relative("SUM(A1.:.B2)", (1, 1)),
            relative("SUM(A1:.B2)", (1, 1))
        );
        assert_ne!(
            relative("SUM(A1.:B2)", (1, 1)),
            relative("SUM(A1:B2)", (1, 1))
        );
        assert_eq!(
            relative("'Cash flow'!A1.:.B2", (1, 1)),
            "'Cash flow'!R[0]C[0].:.R[1]C[1]"
        );
    }

    #[test]
    fn names_functions_literals_and_quoted_sheets_are_not_references() {
        for text in [
            "LOG10(2)",
            "oz.Rate1",
            "\"A1\"",
            "\"A1.:.B2\"",
            "'Q1 A1'!B",
            "'Q1 A1.:.B2'!B",
            "Table1[A1]",
            "Table1[Cost A1.:.B2]",
            "Table1[[#Data],[x']A1.:.B2]]",
            "XFE1",
            "A0",
        ] {
            assert_eq!(relative(text, (5, 5)), text);
        }
    }

    #[test]
    fn addresses_stop_at_the_last_row_and_column() {
        assert_eq!(parse_a1("XFD1048576"), Some((MAX_ROW, MAX_COLUMN)));
        for text in ["XFE1", "A1048577", "AAAA1", "a1", "1", "A"] {
            assert_eq!(parse_a1(text), None, "{text}");
        }
        let xml = r#"<x><row r="1048576"><c/></row><row r="1048577"><c/><c/></row></x>"#;
        let mut found = Vec::new();
        walk_cells(&Document::parse(xml).unwrap(), |_, at| found.push(at));
        let next = MAX_ROW + 1;
        assert_eq!(found, [(MAX_ROW, 1), (next, 1), (next, 2)]);
    }

    #[test]
    fn a_path_from_the_root_is_not_a_network_path() {
        assert_eq!(
            missing_target("", "/nobody-ozzit/Gone.xlsx", Path::new("")).unwrap(),
            "targets /nobody-ozzit/Gone.xlsx, which does not exist"
        );
    }

    #[test]
    fn file_urls_name_local_paths() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a b.xlsx");
        std::fs::write(&file, b"").unwrap();
        let path = file
            .display()
            .to_string()
            .replace('\\', "/")
            .replace(' ', "%20");
        let url = format!(
            "file://{}{path}",
            if path.starts_with('/') { "" } else { "/" }
        );
        assert_eq!(
            missing_target("x/externalLinkPath", &url, Path::new("")),
            None
        );
        assert_eq!(percent_decoded("%zz%4"), "%zz%4");
        assert_eq!(percent_decoded("a%+5b%2B5"), "a%+5b+5");
        for (url, path) in [
            ("file:///C:/a.xlsx", "C:/a.xlsx"),
            (r"file:///C:\a.xlsx", r"C:\a.xlsx"),
            ("file:///Users/a.xlsx", "/Users/a.xlsx"),
            ("file://localhost/Users/a.xlsx", "/Users/a.xlsx"),
            ("file://localhost/C:/a.xlsx", "C:/a.xlsx"),
            ("file://server/share/a.xlsx", "//server/share/a.xlsx"),
            (r"file:///\\server\share\a.xlsx", r"\\server\share\a.xlsx"),
            ("../a.xlsx", "../a.xlsx"),
        ] {
            assert_eq!(local_path(url), path, "{url}");
        }
    }

    #[test]
    fn mac_volume_paths_name_the_volume_or_the_startup_disk() {
        assert_eq!(
            mac_volume_paths("Macintosh HD:Users:ryan:a b.xlsx"),
            Some([
                "/Volumes/Macintosh HD/Users/ryan/a b.xlsx".to_owned(),
                "/Users/ryan/a b.xlsx".to_owned()
            ])
        );
        assert_eq!(
            mac_volume_paths(&local_path("file:///Data:Q1.xlsx")),
            Some(["/Volumes/Data/Q1.xlsx".to_owned(), "/Q1.xlsx".to_owned()])
        );
        for path in [
            "C:/a.xlsx",
            r"C:\a.xlsx",
            "/Users/a.xlsx",
            "//server/share/a.xlsx",
            "../a.xlsx",
            "a.xlsx",
            "Disk:",
            ":a.xlsx",
            "Disk:dir/a.xlsx",
            "Disk::server:share:a.xlsx",
        ] {
            assert_eq!(mac_volume_paths(path), None, "{path}");
        }
        assert_eq!(
            relative(r#"SUM('O''Brien'!A1.:.B2) & "a""b""c""#, (1, 1)),
            r#"SUM('O''Brien'!R[0]C[0].:.R[1]C[1]) & "a""b""c""#
        );
    }

    #[test]
    fn modern_excel_groupby_pivotby_and_regex_formulas_parse_consistently() {
        assert_eq!(
            relative("_xlfn.GROUPBY(A2:A10,B2:B10,SUM,3,1)", (2, 4)),
            "_xlfn.GROUPBY(R[0]C[-3]:R[8]C[-3],R[0]C[-2]:R[8]C[-2],SUM,3,1)"
        );
        assert_eq!(
            relative("_xlfn.PIVOTBY(A2:A10,B2:B10,C2:C10,PERCENTOF)", (2, 5)),
            "_xlfn.PIVOTBY(R[0]C[-4]:R[8]C[-4],R[0]C[-3]:R[8]C[-3],R[0]C[-2]:R[8]C[-2],PERCENTOF)"
        );
        assert_eq!(
            relative(r#"_xlfn.REGEXTEST(A2,"^A1:B2$")"#, (2, 3)),
            r#"_xlfn.REGEXTEST(R[0]C[-2],"^A1:B2$")"#
        );
        assert_eq!(
            relative(r#"_xlfn.REGEXEXTRACT(A2,"[A-Z]{2}[0-9]+")"#, (2, 3)),
            r#"_xlfn.REGEXEXTRACT(R[0]C[-2],"[A-Z]{2}[0-9]+")"#
        );
        assert_eq!(
            relative(r#"_xlfn.REGEXREPLACE(A2,"B2","C3")"#, (2, 3)),
            r#"_xlfn.REGEXREPLACE(R[0]C[-2],"B2","C3")"#
        );
    }

    #[test]
    fn cached_errors_detect_standard_and_rich_value_metadata_errors() {
        let mut parts = Parts::new();
        parts.insert(
            "xl/metadata.xml".into(),
            br#"<metadata><metadataTypes count="2"><metadataType name="XLDAPR"/><metadataType name="XLRICHVALUE"/></metadataTypes><futureMetadata name="XLRICHVALUE" count="4"><bk><extLst><ext><rvb i="2"/></ext></extLst></bk><bk><extLst><ext><rvb i="0"/></ext></extLst></bk><bk><extLst><ext><rvb i="1"/></ext></extLst></bk><bk><extLst><ext><rvb i="3"/></ext></extLst></bk></futureMetadata><valueMetadata count="4"><bk><rc t="1" v="0"/><rc t="2" v="0"/></bk><bk><rc t="2" v="1"/></bk><bk><rc t="2" v="2"/></bk><bk><rc t="2" v="3"/></bk></valueMetadata></metadata>"#.to_vec(),
        );
        parts.insert(
            "xl/richData/rdrichvaluestructure.xml".into(),
            br#"<rvStructures><s t="_error"><k n="_SubType" t="i"/></s><s t="_localImage"><k n="AltText" t="s"/></s></rvStructures>"#.to_vec(),
        );
        parts.insert(
            "xl/richData/rdrichvalue.xml".into(),
            br#"<rvData><rv s="0"><v>#SPILL!</v></rv><rv s="1"><v>#not-an-error-alt-text</v></rv><rv s="0"><v>9</v></rv><rv s="99"><v>bad</v></rv></rvData>"#.to_vec(),
        );
        let rich = rich_value_kinds(&parts);
        let sheet_xml = br#"<worksheet><sheetData><row r="1"><c r="A1" t="e"><v>#REF!</v></c><c r="B1" t="e" vm="2"><v>#VALUE!</v></c><c r="C1" t="e" vm="1"><v>#VALUE!</v></c><c r="D1" t="e" vm="3"><v>#VALUE!</v></c><c r="E1" t="e"><v>#CALC!</v></c><c r="F1" t="n"><v>42</v></c><c r="G1" t="e" vm="4"><v>#VALUE!</v></c></row></sheetData></worksheet>"#;
        let doc = xml_part("xl/worksheets/sheet1.xml", sheet_xml).unwrap();
        let found = cached_errors("Model", &doc, &rich);
        assert_eq!(
            found,
            vec![
                "cached error: Model!A1 holds #REF!",
                "cached error: Model!B1 holds #SPILL!",
                "cached error: Model!C1 holds #VALUE! (rich value error)",
                "cached error: Model!E1 holds #CALC!",
                "cached error: Model!G1 holds #VALUE!",
            ]
        );
        parts.insert("xl/metadata.xml".into(), b"<metadata/>".to_vec());
        assert!(rich_value_kinds(&parts).is_empty());
        parts.insert("xl/metadata.xml".into(), b"<broken".to_vec());
        assert!(rich_value_kinds(&parts).is_empty());
    }
}
