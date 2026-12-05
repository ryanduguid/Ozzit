// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The reference checks of `ozzit audit`: defined names that nothing uses, check
//! rows that nothing reads, rows a SUM total leaves out, and circular references.
//! Every check reads the formulas the file records; a reference built at run
//! time, through `INDIRECT` or `OFFSET`, cannot be followed, so a workbook whose
//! cells use either is not checked for buried checks or unlinked rows.
use crate::archive::Parts;
use crate::audit::{MAX_COLUMN, MAX_ROW, Sheet, a1, attr, children, parse_a1, quoted};
use crate::common::{column_number, re, resolve_target, sub, sub_fn};
use crate::workbook::xml_part;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// An optional sheet or sheet-range prefix, then a cell, a cell range, whole
/// columns or whole rows, then an optional spill `#`. A reference inside a name
/// or function name does not match; [`scrub`] has already removed references to
/// other workbooks and structured references. Columns are ASCII letters in
/// either case: a case-insensitive `[A-Z]` would also match `ſ` and `K`.
const REFERENCE: &str = r"(?<![\p{L}\p{N}_.$\[\]'!])(?:(?:'((?:[^']|'')+)'|([\p{L}_\\][\p{L}\p{N}_.]*(?::[\p{L}_\\][\p{L}\p{N}_.]*)?))!)?(\$?[A-Za-z]{1,3}\$?[0-9]{1,7}(?::\$?[A-Za-z]{1,3}\$?[0-9]{1,7})?|\$?[A-Za-z]{1,3}:\$?[A-Za-z]{1,3}|\$?[0-9]{1,7}:\$?[0-9]{1,7})(#?)(?![\p{L}\p{N}_.(\[])";
/// A function whose reference or name argument is read for its position, not
/// its value, such as `ROW(A1)` or `CELL("filename", A1)`. Anchored at the
/// start of a non-quoted slice; [`strip_position_only`] guards word boundaries.
const POSITION_ONLY: &str = r#"^(?i)(?:(?:ROWS?|COLUMNS?|ISREF|(?:_xlfn\.)?(?:ISFORMULA|FORMULATEXT))\(|CELL\(\s*"(?:filename|address|row|col|width)"\s*,)\s*(?:\[0\]!|'(?:[^']|'')+'!|(?:\[0\])?[\p{L}_\\][\p{L}\p{N}_.]*(?::[\p{L}_\\][\p{L}\p{N}_.]*)?!)?(?:\$?[A-Z]{0,3}\$?[0-9]{0,7}(?::\$?[A-Z]{0,3}\$?[0-9]{0,7})?#?|[\p{L}_\\][\p{L}\p{N}_.\\?]*#?)\s*\)"#;
const DYNAMIC: &str = r"(?i)(?<![\p{L}\p{N}_.])(?:INDIRECT|OFFSET)\(";
const CALL: &str = r"[\p{L}_][\p{L}\p{N}_.]*\(";
/// A name, with its sheet, sheet-range or workbook ([`WORKBOOK`]) qualifier if
/// it has one (groups 1 to 3), or a quoted sheet name alone, or a name alone
/// (group 4).
const NAME_TOKEN: &str = r"(?:'((?:[^']|'')+)'|(\x00|[\p{L}\p{N}_.\\?]+(?::[\p{L}\p{N}_.\\?]+)?))!([\p{L}\p{N}_.\\?]+)?|'(?:[^']|'')*'|([\p{L}\p{N}_.\\?]+)";
/// What [`scrub_parts`] writes for `[0]` before `!`: a workbook-scoped name.
const WORKBOOK: &str = "\u{0}";
const CHECK_LABEL: &str = r"(?i)\bchecks?\b";
/// A reference, name or table in another workbook: `[1]Sheet!A1`, `[1]!Name`,
/// `[1]!Table[Column]` or `'C:\[Book.xlsx]Sheet'!A1:B2`, taken whole.
const EXTERNAL: &str = r"(?:'(?:[^']|'')*\[(?:[^']|'')*'|\[[^\]]*\][\p{L}\p{N}_.]*(?::[\p{L}\p{N}_.]+)?)![\p{L}\p{N}_.\\?$]*(?::[\p{L}\p{N}_.$]+)?(?:\[(?:[^\[\]']|'.|\[(?:[^\[\]']|'.)*\])*\])?";
/// `[0]` as a workbook qualifier names this workbook: `[0]!Name` is the
/// workbook's name and `[0]Sheet!A1` or `[0]Jan:Feb!A1` a local reference.
/// Elsewhere, as in `SUM([0])` or `ROWS([0]:Model!B2)`, it is a structured
/// reference's column.
const THIS_BOOK: &str =
    r"(?<![\p{L}\p{N}_.\\?\]])\[0\](?=(?:[\p{L}\p{N}_.]+(?::[\p{L}\p{N}_.]+)?)?!)";

/// A name's sheet scope (`None` for the workbook) and its lower-case text.
type Scoped = (Option<usize>, String);
/// A name as a formula writes it: its sheet qualifier, if any, and its
/// lower-case text.
type NameRef = (Option<String>, String);
/// A formula cell as (sheet, row, column).
type Place = (usize, usize, usize);
/// Unread gap cells by (sheet, vertical, gap line): each with its position
/// along the line, its total's cell and the summed range.
type Gaps = BTreeMap<(usize, bool, usize), Vec<(usize, (usize, usize), Area)>>;

/// A block of cells on one sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Area {
    sheet: usize,
    top: usize,
    left: usize,
    bottom: usize,
    right: usize,
}

impl Area {
    fn holds(&self, sheet: usize, (row, column): (usize, usize)) -> bool {
        self.sheet == sheet
            && (self.top..=self.bottom).contains(&row)
            && (self.left..=self.right).contains(&column)
    }
    fn meets(&self, other: &Self) -> bool {
        self.sheet == other.sheet
            && self.top <= other.bottom
            && other.top <= self.bottom
            && self.left <= other.right
            && other.left <= self.right
    }
}

/// One reference: where it points and whether it ends in a spill `#`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ref {
    area: Area,
    spill: bool,
}

struct Formula {
    /// The anchor's text: a shared formula's dependants read it from `origin`.
    text: String,
    origin: (usize, usize),
    /// The bottom-right cell of the array the formula fills, if any.
    spill: Option<(usize, usize)>,
}

#[derive(Default)]
struct Grid {
    formulas: BTreeMap<(usize, usize), Formula>,
    numbers: BTreeSet<(usize, usize)>,
    labels: BTreeMap<(usize, usize), String>,
    spills: Vec<Area>,
}

/// Something that reads an area: a formula cell, or a formatting or validation
/// rule over `reader`, or a name or chart (no reader cells).
struct Read {
    area: Area,
    reader: Vec<Area>,
}

struct Book {
    names: Vec<String>,
    grids: Vec<Grid>,
    reads: Vec<Read>,
    /// (scope, lower-case name or table) → the areas it names, aliases
    /// followed; a workbook name or table has no scope.
    named: HashMap<Scoped, Vec<Area>>,
    /// The same, for names that are references alone.
    plain_names: HashMap<Scoped, Vec<Area>>,
    tables: Vec<Area>,
    dynamic: Option<String>,
}

fn sheet_index(names: &[String], name: &str) -> Option<usize> {
    names.iter().position(|n| n.eq_ignore_ascii_case(name))
}

/// One end of a reference: (row, absolute) and (column, absolute), either
/// missing for a whole column or row.
type End = (Option<(usize, bool)>, Option<(usize, bool)>);

fn end(text: &str) -> Option<End> {
    let text = text.to_ascii_uppercase();
    let caps = re(r"^(\$?)([A-Z]*)(\$?)([0-9]*)$");
    let m = caps.captures(&text).ok()??;
    let group = |i: usize| m.get(i).map_or("", |g| g.as_str());
    let column = (!group(2).is_empty()).then(|| (column_number(group(2)), !group(1).is_empty()));
    // `$3` alone matches its dollar in the first group.
    let absolute = !group(3).is_empty() || (column.is_none() && !group(1).is_empty());
    let row = group(4).parse().ok().map(|r| (r, absolute));
    (row.is_some() || column.is_some()).then_some((row, column))
}

fn shift((value, absolute): (usize, bool), by: i64, max: usize) -> Option<usize> {
    // A coordinate off the sheet as written, such as the name `A0`, is no reference.
    if !(1..=max).contains(&value) {
        return None;
    }
    let value = if absolute {
        value as i64
    } else {
        value as i64 + by
    };
    usize::try_from(value)
        .ok()
        .filter(|v| (1..=max).contains(v))
}

/// Consume a quote-delimited token whose opening `quote` was already read,
/// keeping doubled `quote` escapes until the closing delimiter.
fn read_quoted(quote: char, chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut quoted = String::from(quote);
    while let Some(d) = chars.next() {
        quoted.push(d);
        if d == quote {
            if chars.peek() != Some(&quote) {
                break;
            }
            quoted.push(quote);
            chars.next();
        }
    }
    quoted
}

/// The formula split into code and string literals. Unlike `split_literals`,
/// a double quote inside an apostrophe-quoted sheet name stays in the code, and
/// inside a structured reference's brackets an apostrophe escapes the next
/// character and a double quote is part of a column name.
fn split(formula: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let mut code = String::new();
    let mut depth = 0usize;
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if depth > 0 || c == '[' {
            code.push(c);
            match c {
                '\'' => code.extend(chars.next()),
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
            continue;
        }
        if c != '\'' && c != '"' {
            code.push(c);
            continue;
        }
        let quoted = read_quoted(c, &mut chars);
        if c == '"' {
            out.push((false, std::mem::take(&mut code)));
            out.push((true, quoted));
        } else {
            code.push_str(&quoted);
        }
    }
    out.push((false, code));
    out
}

/// Strip `[0]` from a quoted sheet qualifier outside structured-reference
/// brackets, e.g. `'[0]Cash flow'!B3` -> `'Cash flow'!B3`.
fn strip_quoted_this_book(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut depth = 0usize;
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if depth > 0 || c == '[' {
            out.push(c);
            match c {
                '\'' => out.extend(chars.next()),
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
            continue;
        }
        if c != '\'' {
            out.push(c);
            continue;
        }
        let token = read_quoted(c, &mut chars);
        if chars.peek() == Some(&'!') && token.starts_with("'[0]") && token.len() > 5 {
            out.push('\'');
            out.push_str(&token[4..]);
        } else {
            out.push_str(&token);
        }
    }
    out
}

fn strip_this_book(code: &str) -> String {
    let code = strip_quoted_this_book(code);
    let code = sub(&format!("{THIS_BOOK}(?=!)"), &code, WORKBOOK);
    sub(THIS_BOOK, &code, "")
}

/// Code with references to other workbooks and the bracketed parts of
/// structured references blanked, so neither is read as a local reference,
/// and whether a structured reference names no table. Inside brackets an
/// apostrophe escapes the next character.
fn scrub_parts(code: &str) -> (String, bool) {
    let code = strip_this_book(code);
    let code = sub(EXTERNAL, &code, " ");
    let (mut out, mut bare, mut depth, mut quoted) = (String::new(), false, 0usize, false);
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match (depth, c) {
            (0, '[') if !quoted => {
                bare |= !out.ends_with(|p: char| p.is_alphanumeric() || "_.\\?".contains(p));
                depth = 1;
                out.push(' ');
            }
            (0, _) => {
                quoted ^= c == '\'';
                out.push(c);
            }
            (_, '\'') => {
                chars.next();
            }
            (_, '[') => depth += 1,
            (_, ']') => depth -= 1,
            _ => {}
        }
    }
    (out, bare)
}

fn scrub(code: &str) -> String {
    scrub_parts(code).0
}

/// The sheets a prefix names: one sheet, or each sheet of a 3-D range in
/// workbook order. Empty for an unknown sheet.
fn prefix_sheets(prefix: &str, sheets: &[String]) -> Vec<usize> {
    match prefix.split_once(':') {
        Some((a, b)) => match (sheet_index(sheets, a), sheet_index(sheets, b)) {
            (Some(a), Some(b)) => (a.min(b)..=a.max(b)).collect(),
            _ => Vec::new(),
        },
        None => sheet_index(sheets, prefix).into_iter().collect(),
    }
}

fn references(
    formula: &str,
    origin: (usize, usize),
    at: (usize, usize),
    own: Option<usize>,
    sheets: &[String],
) -> Vec<Ref> {
    let by = (at.0 as i64 - origin.0 as i64, at.1 as i64 - origin.1 as i64);
    let pattern = re(REFERENCE);
    let mut out = Vec::new();
    for (literal, piece) in split(formula) {
        if literal {
            continue;
        }
        let piece = scrub(&piece);
        for m in pattern.captures_iter(piece.as_str()).flatten() {
            let targets = match (m.get(1), m.get(2)) {
                (Some(q), _) => prefix_sheets(&q.as_str().replace("''", "'"), sheets),
                (None, Some(p)) => prefix_sheets(p.as_str(), sheets),
                (None, None) => own.into_iter().collect(),
            };
            let text = &m[3];
            let (first, last) = text.split_once(':').unwrap_or((text, text));
            let rows = |e: End| {
                e.0.map_or(Some(None), |r| shift(r, by.0, MAX_ROW).map(Some))
            };
            let columns = |e: End| {
                e.1.map_or(Some(None), |c| shift(c, by.1, MAX_COLUMN).map(Some))
            };
            // `end` parses every end `REFERENCE` matches; only a shift can fail.
            let Some((r1, r2, c1, c2)) = end(first)
                .zip(end(last))
                .and_then(|(a, b)| Some((rows(a)?, rows(b)?, columns(a)?, columns(b)?)))
            else {
                continue;
            };
            let (top, bottom) = (r1.unwrap_or(1), r2.unwrap_or(MAX_ROW));
            let (left, right) = (c1.unwrap_or(1), c2.unwrap_or(MAX_COLUMN));
            for sheet in targets {
                out.push(Ref {
                    area: line(
                        sheet,
                        top.min(bottom),
                        left.min(right),
                        top.max(bottom),
                        left.max(right),
                    ),
                    spill: !m[4].is_empty(),
                });
            }
        }
    }
    out
}

/// Blank A1, column or row references containing `$`, which cannot be defined
/// names, whilst leaving bare identifiers like `XFE1` untouched.
fn strip_dollar_refs(code: &str) -> String {
    sub_fn(REFERENCE, code, |m| {
        if m[3].contains('$') {
            " ".into()
        } else {
            m[0].to_owned()
        }
    })
}

/// The names a formula may use, each with its sheet qualifier if it has one;
/// a sheet or 3-D sheet-range qualifier is not itself a name.
fn name_tokens(formula: &str) -> Vec<NameRef> {
    let mut out = Vec::new();
    for (literal, piece) in split(formula) {
        if literal {
            continue;
        }
        let piece = strip_dollar_refs(&scrub(&piece));
        for m in re(NAME_TOKEN).captures_iter(&piece).flatten() {
            let qualifier = m
                .get(1)
                .map(|q| q.as_str().replace("''", "'"))
                .or_else(|| m.get(2).map(|q| q.as_str().to_owned()));
            if let Some(name) = m.get(3).or_else(|| m.get(4)) {
                out.push((qualifier, name.as_str().to_lowercase()));
            }
        }
    }
    out
}

fn text_of(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(|n| n.tag_name().name() == "t")
        .filter_map(|n| n.text())
        .collect()
}

fn shared_strings(parts: &Parts) -> Vec<String> {
    let Some(doc) = parts
        .get("xl/sharedStrings.xml")
        .and_then(|b| xml_part("xl/sharedStrings.xml", b).ok())
    else {
        return Vec::new();
    };
    children(doc.root_element(), "si").map(text_of).collect()
}

fn parse_area(sheet: usize, text: &str) -> Option<Area> {
    let (first, last) = text.split_once(':').unwrap_or((text, text));
    let (top, left) = parse_a1(&first.replace('$', ""))?;
    let (bottom, right) = parse_a1(&last.replace('$', ""))?;
    Some(Area {
        sheet,
        top,
        left,
        bottom,
        right,
    })
}

fn grid(doc: &Document<'_>, sheet: usize, strings: &[String]) -> Grid {
    let mut grid = Grid::default();
    let mut shared = HashMap::new();
    let mut row = 0;
    for row_node in doc.descendants().filter(|n| n.tag_name().name() == "row") {
        row = attr(row_node, "r")
            .and_then(|r| r.parse().ok())
            .unwrap_or(row + 1);
        let mut column = 0;
        for cell in children(row_node, "c") {
            let at = attr(cell, "r")
                .and_then(parse_a1)
                .unwrap_or((row, column + 1));
            column = at.1;
            match children(cell, "f").next() {
                Some(f) => add_formula(&mut grid, &mut shared, f, sheet, at),
                None => add_value(&mut grid, cell, at, strings),
            }
        }
    }
    grid
}

/// A formula cell; a shared formula's dependants take their anchor's text.
fn add_formula(
    grid: &mut Grid,
    shared: &mut HashMap<String, (String, (usize, usize))>,
    f: Node<'_, '_>,
    sheet: usize,
    at: (usize, usize),
) {
    let text = f.text().unwrap_or_default().to_owned();
    let spill = (attr(f, "t") == Some("array"))
        .then(|| attr(f, "ref").and_then(|r| parse_area(sheet, r)))
        .flatten();
    grid.spills.extend(spill);
    let si = (attr(f, "t") == Some("shared"))
        .then(|| attr(f, "si"))
        .flatten();
    let found = match si {
        Some(si) if text.is_empty() => shared.get(si).cloned(),
        Some(si) => Some(shared.entry(si.to_owned()).or_insert((text, at)).clone()),
        None => Some((text, at)),
    };
    if let Some((text, origin)) = found {
        let spill = spill.map(|a| (a.bottom, a.right));
        grid.formulas.insert(
            at,
            Formula {
                text,
                origin,
                spill,
            },
        );
    }
}

fn add_value(grid: &mut Grid, cell: Node<'_, '_>, at: (usize, usize), strings: &[String]) {
    match attr(cell, "t") {
        None | Some("n") if children(cell, "v").next().is_some() => {
            grid.numbers.insert(at);
        }
        Some("s") => {
            let label = children(cell, "v")
                .next()
                .and_then(|v| v.text()?.parse::<usize>().ok())
                .and_then(|i| strings.get(i));
            if let Some(label) = label {
                grid.labels.insert(at, label.clone());
            }
        }
        Some("inlineStr") => {
            grid.labels
                .insert(at, children(cell, "is").map(text_of).collect());
        }
        _ => {}
    }
}

/// The formatting and validation rules of a sheet as reads over their ranges.
fn rule_reads(doc: &Document<'_>, sheet: usize, sheets: &[String], out: &mut Vec<Read>) {
    for rule in doc.descendants().filter(|n| {
        matches!(
            n.tag_name().name(),
            "conditionalFormatting" | "dataValidation"
        )
    }) {
        let sqref = attr(rule, "sqref")
            .map(str::to_owned)
            .or_else(|| {
                rule.descendants()
                    .find(|n| n.tag_name().name() == "sqref")
                    .and_then(|n| n.text().map(str::to_owned))
            })
            .unwrap_or_default();
        let reader: Vec<Area> = sqref
            .split_whitespace()
            .filter_map(|r| parse_area(sheet, r))
            .collect();
        let origin = reader.first().map_or((1, 1), |a| (a.top, a.left));
        for f in rule.descendants().filter(|n| {
            matches!(
                n.tag_name().name(),
                "formula" | "formula1" | "formula2" | "f"
            )
        }) {
            for r in references(
                f.text().unwrap_or_default(),
                origin,
                origin,
                Some(sheet),
                sheets,
            ) {
                out.push(Read {
                    area: r.area,
                    reader: reader.clone(),
                });
            }
        }
    }
}

fn tables(parts: &Parts, sheet: usize, part: &str, out: &mut Book) {
    let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
    let rels = format!("{dir}/_rels/{file}.rels");
    let Some(doc) = parts.get(&rels).and_then(|b| xml_part(&rels, b).ok()) else {
        return;
    };
    for rel in doc
        .descendants()
        .filter(|n| attr(*n, "Type").is_some_and(|t| t.ends_with("/table")))
    {
        let target = resolve_target(part, attr(rel, "Target").unwrap_or_default());
        let target = target.trim_start_matches('/');
        let Some(table) = parts.get(target).and_then(|b| xml_part(target, b).ok()) else {
            continue;
        };
        let root = table.root_element();
        let area = attr(root, "ref").and_then(|r| parse_area(sheet, r));
        out.tables.extend(area);
        for key in ["name", "displayName"].iter().filter_map(|k| attr(root, k)) {
            out.named
                .entry((None, key.to_lowercase()))
                .or_default()
                .extend(area);
        }
    }
}

fn read_book(parts: &Parts, book: &Document<'_>, sheets: &[Sheet]) -> Book {
    let names: Vec<String> = sheets.iter().map(|s| s.name.clone()).collect();
    let strings = shared_strings(parts);
    let mut out = Book {
        names: names.clone(),
        grids: Vec::new(),
        reads: Vec::new(),
        named: HashMap::new(),
        plain_names: HashMap::new(),
        tables: Vec::new(),
        dynamic: None,
    };
    for (i, sheet) in sheets.iter().enumerate() {
        let found = sheet
            .part
            .as_ref()
            .and_then(|p| Some((p, xml_part(p, parts.get(p)?).ok()?)));
        let Some((part, doc)) = found else {
            out.grids.push(Grid::default());
            continue;
        };
        let grid = grid(&doc, i, &strings);
        if out.dynamic.is_none() {
            out.dynamic = grid
                .formulas
                .iter()
                .find(|(_, f)| has_dynamic(&f.text))
                .map(|(&at, _)| format!("{}!{}", quoted(&sheet.name), a1(at)));
        }
        rule_reads(&doc, i, &names, &mut out.reads);
        tables(parts, i, part, &mut out);
        out.grids.push(grid);
    }
    read_names(&mut out, book);
    chart_reads(&mut out, parts);
    let reads = formula_reads(&out);
    out.reads.extend(reads);
    out
}

fn defined_scope(node: Node<'_, '_>) -> Option<usize> {
    attr(node, "localSheetId").and_then(|i| i.parse::<usize>().ok())
}

/// Whether a [`REFERENCE`] match points to an in-bounds range on a known sheet.
fn valid_ref_target(m: &fancy_regex::Captures<'_, str>, sheets: &[String]) -> bool {
    let has_sheet = match (m.get(1), m.get(2)) {
        (Some(q), _) => !prefix_sheets(&q.as_str().replace("''", "'"), sheets).is_empty(),
        (None, Some(p)) => !prefix_sheets(p.as_str(), sheets).is_empty(),
        (None, None) => false,
    };
    if !has_sheet {
        return false;
    }
    let (first, last) = m[3].split_once(':').unwrap_or((&m[3], &m[3]));
    let in_bounds = |e: End| {
        e.0.is_none_or(|(r, _)| (1..=MAX_ROW).contains(&r))
            && e.1.is_none_or(|(c, _)| (1..=MAX_COLUMN).contains(&c))
    };
    end(first).is_some_and(in_bounds) && end(last).is_some_and(in_bounds)
}

/// Defined-name dependencies when `text` is only sheet references or name
/// aliases joined by commas; `None` if it computes, calls or names anything else.
fn plain_name_deps(
    text: &str,
    scope: Option<usize>,
    sheets: &[String],
    defined: &BTreeSet<Scoped>,
) -> Option<Vec<Scoped>> {
    let text = text.trim_start_matches('=');
    let mut deps = Vec::new();
    for (literal, piece) in split(text) {
        if literal {
            return None;
        }
        let code = strip_this_book(&piece);
        let rest = sub_fn(REFERENCE, &code, |m| {
            if valid_ref_target(m, sheets) {
                " ".into()
            } else {
                m[0].to_owned()
            }
        });
        let rest = sub_fn(NAME_TOKEN, &rest, |m| {
            let qualifier = m
                .get(1)
                .map(|q| q.as_str().replace("''", "'"))
                .or_else(|| m.get(2).map(|q| q.as_str().to_owned()));
            let Some(name) = m.get(3).or_else(|| m.get(4)) else {
                return m[0].to_owned();
            };
            let ref_token = (qualifier, name.as_str().to_lowercase());
            if let Some(target) = name_key(sheets, |k| defined.contains(k), scope, &ref_token)
                .filter(|k| defined.contains(k))
            {
                deps.push(target);
                " ".into()
            } else {
                m[0].to_owned()
            }
        });
        if !rest.trim_matches([',', ' ']).is_empty() {
            return None;
        }
    }
    Some(deps)
}

struct Defined {
    areas: Vec<Area>,
    tokens: Vec<NameRef>,
    deps: Option<Vec<Scoped>>,
}

fn plain_keys(direct: &HashMap<Scoped, Defined>) -> BTreeSet<Scoped> {
    let mut plain: BTreeSet<Scoped> = direct
        .iter()
        .filter(|(_, d)| d.deps.is_some())
        .map(|(k, _)| k.clone())
        .collect();
    loop {
        let snapshot = plain.clone();
        plain.retain(|k| {
            direct[k]
                .deps
                .as_ref()
                .is_some_and(|list| list.iter().all(|d| snapshot.contains(d)))
        });
        if plain.len() == snapshot.len() {
            return plain;
        }
    }
}

fn follow_aliases(
    start: &Scoped,
    direct: &HashMap<Scoped, Defined>,
    sheets: &[String],
) -> Vec<Area> {
    let mut all = Vec::new();
    let mut seen = BTreeSet::new();
    let mut queue = vec![start.clone()];
    // Follow aliases, a name whose definition names another, once each.
    while let Some(k) = queue.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        // The start is a key of `direct`, and the queue takes only its keys.
        let entry = &direct[&k];
        all.extend(&entry.areas);
        for t in &entry.tokens {
            let target = name_key(sheets, |x| direct.contains_key(x), k.0, t);
            queue.extend(target.filter(|x| direct.contains_key(x)));
        }
    }
    all
}

fn read_names(out: &mut Book, book: &Document<'_>) {
    let raw: Vec<(Scoped, String)> = book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
        .map(|name| {
            let key = attr(name, "name").unwrap_or_default().to_lowercase();
            let text = name.text().unwrap_or_default().trim_start_matches('=');
            ((defined_scope(name), key), text.to_owned())
        })
        .collect();
    let defined: BTreeSet<Scoped> = raw.iter().map(|(k, _)| k.clone()).collect();
    let direct: HashMap<Scoped, Defined> = raw
        .into_iter()
        .map(|(key, text)| {
            let areas = references(&text, (1, 1), (1, 1), None, &out.names)
                .into_iter()
                .map(|r| r.area)
                .collect();
            let deps = plain_name_deps(&text, key.0, &out.names, &defined);
            (
                key,
                Defined {
                    areas,
                    tokens: name_tokens(&text),
                    deps,
                },
            )
        })
        .collect();
    let plain = plain_keys(&direct);
    for key in direct.keys() {
        let all = follow_aliases(key, &direct, &out.names);
        if plain.contains(key) && !all.is_empty() {
            out.plain_names.insert(key.clone(), all.clone());
        }
        out.named.entry(key.clone()).or_default().extend(all);
    }
}

/// The definition a name used on `sheet` (`None` in a name's own definition
/// when it is workbook-scoped) refers to: a qualified name's sheet scope, else
/// `sheet`'s, where a sheet's name shadows the workbook's even when it is no
/// reference. `None` for an unknown or 3-D qualifier.
fn name_key(
    names: &[String],
    defined: impl Fn(&Scoped) -> bool,
    sheet: Option<usize>,
    (qualifier, token): &NameRef,
) -> Option<Scoped> {
    let scope = match qualifier.as_deref() {
        Some(WORKBOOK) => None,
        Some(q) => Some(sheet_index(names, q)?),
        None => sheet,
    };
    let local = (scope, token.clone());
    Some(if defined(&local) {
        local
    } else {
        (None, token.clone())
    })
}

fn chart_reads(out: &mut Book, parts: &Parts) {
    for (part, bytes) in parts {
        if !(part.contains("/charts/") && part.ends_with(".xml")) {
            continue;
        }
        let Ok(doc) = xml_part(part, bytes) else {
            continue;
        };
        for f in doc.descendants().filter(|n| n.tag_name().name() == "f") {
            let text = f.text().unwrap_or_default();
            for r in references(text, (1, 1), (1, 1), None, &out.names) {
                out.reads.push(Read {
                    area: r.area,
                    reader: Vec::new(),
                });
            }
        }
    }
}

fn formula_reads(book: &Book) -> Vec<Read> {
    let mut reads = Vec::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for (&at, f) in &grid.formulas {
            let reader = vec![book.formula_area(sheet, at)];
            let mut areas: Vec<Area> = references(&f.text, f.origin, at, Some(sheet), &book.names)
                .into_iter()
                .map(|r| book.resolve(r))
                .collect();
            for token in name_tokens(&f.text) {
                areas.extend(book.name_areas(&book.named, sheet, &token));
            }
            // A structured reference without a table name reads its own table.
            let bare = split(&f.text)
                .into_iter()
                .any(|(literal, piece)| !literal && scrub_parts(&piece).1);
            if bare {
                areas.extend(book.tables.iter().filter(|t| t.holds(sheet, at)));
            }
            reads.extend(areas.into_iter().map(|area| Read {
                area,
                reader: reader.clone(),
            }));
        }
    }
    reads
}

fn has_dynamic(formula: &str) -> bool {
    split(formula)
        .into_iter()
        .any(|(literal, piece)| !literal && re(DYNAMIC).is_match(&piece).unwrap_or(false))
}

impl Book {
    fn formula_area(&self, sheet: usize, at: (usize, usize)) -> Area {
        let spill = self.grids[sheet].formulas.get(&at).and_then(|f| f.spill);
        let (bottom, right) = spill.unwrap_or(at);
        Area {
            sheet,
            top: at.0,
            left: at.1,
            bottom: bottom.max(at.0),
            right: right.max(at.1),
        }
    }
    /// A spill reference reads the whole array its anchor fills.
    fn resolve(&self, r: Ref) -> Area {
        let anchor = (r.area.top, r.area.left);
        if r.spill && self.grids[r.area.sheet].formulas.contains_key(&anchor) {
            self.formula_area(r.area.sheet, anchor)
        } else {
            r.area
        }
    }
    /// Whether anything outside `group` reads part of `area`.
    fn is_read(&self, area: &Area, group: &Area) -> bool {
        self.reads
            .iter()
            .any(|read| read.area.meets(area) && !read.reader.iter().any(|r| r.meets(group)))
    }
    /// The areas `map` gives a name or table used on `sheet`.
    fn name_areas<'a>(
        &self,
        map: &'a HashMap<Scoped, Vec<Area>>,
        sheet: usize,
        name: &NameRef,
    ) -> &'a [Area] {
        name_key(
            &self.names,
            |k| self.named.contains_key(k),
            Some(sheet),
            name,
        )
        .and_then(|k| map.get(&k))
        .map_or(&[], Vec::as_slice)
    }
    fn label(&self, sheet: usize, (row, column): (usize, usize)) -> Option<&String> {
        self.grids[sheet]
            .labels
            .range((row, 0)..(row, column))
            .next_back()
            .map(|(_, l)| l)
    }
    fn place(&self, sheet: usize, area: &Area) -> String {
        let (start, finish) = ((area.top, area.left), (area.bottom, area.right));
        let cells = if start == finish {
            a1(start)
        } else {
            format!("{}:{}", a1(start), a1(finish))
        };
        format!("{}!{cells}", quoted(&self.names[sheet]))
    }
}

/// Names of a range or constant that no formula, rule, chart or other part
/// mentions. Built-in and hidden names are left out, as hidden names are
/// reported already, and so is a name holding a formula that calls a function,
/// `LAMBDA` included, which a user may call. A name that is the whole value
/// of an attribute or element in a part other than the workbook, a sheet or the
/// shared strings, such as a slicer's cache name, counts as used.
fn collect_used_names(
    parts: &Parts,
    sheets: &[Sheet],
    sheet_names: &[String],
    defined: &BTreeSet<Scoped>,
) -> (BTreeSet<Scoped>, BTreeSet<String>) {
    let mut used_scoped = BTreeSet::new();
    let mut used_unscoped = BTreeSet::new();
    for (part, bytes) in parts {
        let Ok(doc) = xml_part(part, bytes) else {
            continue;
        };
        let other = part != crate::archive::BOOK
            && !part.starts_with("xl/worksheets/")
            && part != "xl/sharedStrings.xml";
        let part_sheet = sheets
            .iter()
            .position(|s| s.part.as_deref() == Some(part.as_str()));
        for node in doc.descendants().filter(|n| n.is_element()) {
            let name = node.tag_name().name();
            if matches!(
                name,
                "f" | "formula" | "formula1" | "formula2" | "definedName"
            ) {
                let context = if name == "definedName" {
                    defined_scope(node)
                } else {
                    part_sheet
                };
                for token in name_tokens(node.text().unwrap_or_default()) {
                    used_scoped.extend(name_key(
                        sheet_names,
                        |k| defined.contains(k),
                        context,
                        &token,
                    ));
                }
            } else if other {
                used_unscoped.extend(node.attributes().map(|a| a.value().to_lowercase()));
                used_unscoped.extend(node.text().map(str::to_lowercase));
            }
        }
    }
    (used_scoped, used_unscoped)
}

fn unused_names(parts: &Parts, book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let sheet_names: Vec<String> = sheets.iter().map(|s| s.name.clone()).collect();
    let defined: BTreeSet<Scoped> = book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
        .map(|n| {
            (
                defined_scope(n),
                attr(n, "name").unwrap_or_default().to_lowercase(),
            )
        })
        .collect();
    let (used_scoped, used_unscoped) = collect_used_names(parts, sheets, &sheet_names, &defined);
    let mut out = Vec::new();
    for name in book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
    {
        let key = attr(name, "name").unwrap_or_default();
        let lower = key.to_lowercase();
        let scoped = (defined_scope(name), lower.clone());
        let text = name.text().unwrap_or_default().trim_start_matches('=');
        let skip = lower.starts_with("_xl")
            || matches!(attr(name, "hidden"), Some("1" | "true"))
            || split(text).into_iter().any(|(literal, piece)| {
                !literal
                    && re(CALL)
                        .is_match(&sub(r"'(?:[^']|'')*'", &scrub(&piece), " "))
                        .unwrap_or(false)
            });
        if skip || used_scoped.contains(&scoped) || used_unscoped.contains(&lower) {
            continue;
        }
        let scope = defined_scope(name)
            .and_then(|i| sheets.get(i))
            .map(|s| format!(" (sheet {})", s.name))
            .unwrap_or_default();
        out.push(format!("unused name: {key}{scope}, which no formula uses"));
    }
    out
}

/// Rows labelled as a check whose formulas nothing outside the row reads, and
/// which read no other check: a check that no roll-up or summary shows.
fn buried_checks(book: &Book) -> Vec<String> {
    let mut rows: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for &at in grid.formulas.keys() {
            if book
                .label(sheet, at)
                .is_some_and(|l| re(CHECK_LABEL).is_match(l).unwrap_or(false))
            {
                rows.entry((sheet, at.0)).or_default().push(at);
            }
        }
    }
    let checks: Vec<Area> = rows
        .iter()
        .map(|(&(sheet, row), cells)| line(sheet, row, cells[0].1, row, cells[cells.len() - 1].1))
        .collect();
    let mut out = Vec::new();
    for ((&(sheet, _), cells), group) in rows.iter().zip(&checks) {
        let read = cells
            .iter()
            .any(|&at| book.is_read(&book.formula_area(sheet, at), group));
        let rolls_up = book.reads.iter().any(|r| {
            r.reader.iter().any(|x| x.meets(group))
                && checks.iter().any(|c| c != group && r.area.meets(c))
        });
        if read || rolls_up {
            continue;
        }
        let label = book.label(sheet, cells[0]).cloned().unwrap_or_default();
        out.push(format!(
            "buried check: {} ('{label}') is read by no other formula, so no summary shows it",
            book.place(sheet, group)
        ));
    }
    out
}

/// The range a total cell sums, when its formula is `SUM` of one range on its
/// own sheet in the total's own column or row, with the total outside it.
fn summed(book: &Book, sheet: usize, at: (usize, usize), f: &Formula) -> Option<Area> {
    let text = f.text.trim_start_matches('=').trim();
    let inner = text.strip_prefix("SUM(")?.strip_suffix(')')?;
    if !re(r"^\$?[A-Z]{1,3}\$?[0-9]{1,7}:\$?[A-Z]{1,3}\$?[0-9]{1,7}$")
        .is_match(inner.trim())
        .unwrap_or(false)
    {
        return None;
    }
    let area = references(inner, f.origin, at, Some(sheet), &book.names)
        .first()?
        .area;
    let column = area.left == area.right && area.left == at.1;
    let row = area.top == area.bottom && area.top == at.0;
    ((column && !(area.top..=area.bottom).contains(&at.0))
        || (row && !(area.left..=area.right).contains(&at.1)))
    .then_some(area)
}

fn unlinked_rows(book: &Book) -> Vec<String> {
    let mut out = Vec::new();
    for ((sheet, vertical, step), cells) in gaps(book) {
        let (first, total, area) = cells[0];
        let last = cells[cells.len() - 1].0;
        let gap = if vertical {
            line(sheet, step, first, step, last)
        } else {
            line(sheet, first, step, last, step)
        };
        let label = book
            .label(sheet, (gap.top, gap.left))
            .map(|l| format!(" ('{l}')"))
            .unwrap_or_default();
        let range = format!(
            "{}:{}",
            a1((area.top, area.left)),
            a1((area.bottom, area.right))
        );
        out.push(format!(
            "unlinked row: {}{label} lies between SUM({range}) and its total {}, which leaves it out, and no formula reads it",
            book.place(sheet, &gap),
            a1(total)
        ));
    }
    out
}

fn line(sheet: usize, top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area {
        sheet,
        top,
        left,
        bottom,
        right,
    }
}

/// The unread cells between each SUM total and its range, by sheet, direction
/// and gap row (or column): each with its position along the gap, the total
/// and the summed range.
fn gaps(book: &Book) -> Gaps {
    let mut found = Gaps::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for (&at, f) in &grid.formulas {
            let Some(area) = summed(book, sheet, at, f) else {
                continue;
            };
            let vertical = area.left == area.right && area.left == at.1;
            let (from, to) = match (vertical, at.0 > area.bottom, at.1 > area.right) {
                (true, true, _) => (area.bottom + 1, at.0),
                (true, false, _) => (at.0 + 1, area.top),
                (false, _, true) => (area.right + 1, at.1),
                (false, _, false) => (at.1 + 1, area.left),
            };
            for step in from..to {
                let gap = if vertical { (step, at.1) } else { (at.0, step) };
                // Reads from the gap's own row do not link it.
                let own = line(sheet, gap.0, 1, gap.0, MAX_COLUMN);
                let in_spill = grid
                    .spills
                    .iter()
                    .any(|s| s.holds(sheet, gap) && (s.top, s.left) != gap);
                let holds = grid.numbers.contains(&gap) || grid.formulas.contains_key(&gap);
                let cell = line(sheet, gap.0, gap.1, gap.0, gap.1);
                if holds && !in_spill && !book.is_read(&cell, &own) {
                    let along = if vertical { gap.1 } else { gap.0 };
                    found
                        .entry((sheet, vertical, step))
                        .or_default()
                        .push((along, at, area));
                }
            }
        }
    }
    found
}

/// Byte index immediately after the balanced `[...]` span starting at `j`,
/// skipping apostrophe-escaped characters inside structured reference brackets.
fn bracket_span(text: &str, mut j: usize) -> usize {
    let mut depth = 0usize;
    while let Some(ch) = text[j..].chars().next() {
        j += ch.len_utf8();
        match ch {
            '\'' => j += text[j..].chars().next().map_or(0, char::len_utf8),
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
    j
}

/// Replace position-only function calls (`ROW(A1)`, `_xlfn.ISFORMULA(A1)`,
/// ...) with `0`, skipping string literals, quoted sheet names and structured
/// reference brackets so names like `'ROW(A1)'!B1` stay intact.
fn strip_position_only(formula: &str) -> String {
    let mut out = String::with_capacity(formula.len());
    let pattern = re(POSITION_ONLY);
    let (mut i, mut prev) = (0, None);
    while let Some(c) = formula[i..].chars().next() {
        if c == '[' {
            let j = bracket_span(formula, i);
            out.push_str(&formula[i..j]);
            prev = formula[..j].chars().next_back();
            i = j;
            continue;
        }
        if c == '"' || c == '\'' {
            let mut chars = formula[i + c.len_utf8()..].chars().peekable();
            let token = read_quoted(c, &mut chars);
            out.push_str(&token);
            i += token.len();
            prev = Some(c);
            continue;
        }
        let word_prev = prev.is_some_and(|p| p.is_alphanumeric() || p == '_' || p == '.');
        if !word_prev && let Some(m) = pattern.find(&formula[i..]).ok().flatten() {
            out.push('0');
            i += m.end();
            prev = formula[..i].chars().next_back();
            continue;
        }
        out.push(c);
        prev = Some(c);
        i += c.len_utf8();
    }
    out
}

fn edges(book: &Book) -> BTreeMap<Place, Vec<Place>> {
    let mut out = BTreeMap::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for (&at, f) in &grid.formulas {
            let text = strip_position_only(&f.text);
            let mut areas: Vec<Area> = references(&text, f.origin, at, Some(sheet), &book.names)
                .into_iter()
                .map(|r| book.resolve(r))
                .collect();
            for token in name_tokens(&text) {
                areas.extend(book.name_areas(&book.plain_names, sheet, &token));
            }
            let mut to = BTreeSet::new();
            for area in areas {
                read_cells(book, area, &mut to);
            }
            out.insert((sheet, at.0, at.1), to.into_iter().collect());
        }
    }
    out
}

fn read_cells(book: &Book, area: Area, to: &mut BTreeSet<Place>) {
    let s = area.sheet;
    let g = &book.grids[s];
    for (&cell, _) in g.formulas.range((area.top, 0)..=(area.bottom, MAX_COLUMN)) {
        if (area.left..=area.right).contains(&cell.1) {
            to.insert((s, cell.0, cell.1));
        }
    }
    for spill in g.spills.iter().filter(|x| x.meets(&area)) {
        to.insert((s, spill.top, spill.left));
    }
}

fn circular(book: &Book) -> Vec<String> {
    let graph = edges(book);
    let nodes: Vec<Place> = graph.keys().copied().collect();
    let index_of: HashMap<Place, usize> = nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let next: Vec<Vec<usize>> = nodes
        .iter()
        .map(|n| {
            graph[n]
                .iter()
                .filter_map(|t| index_of.get(t).copied())
                .collect()
        })
        .collect();
    let mut groups = components(&next);
    groups.sort();
    groups
        .into_iter()
        .map(|group| {
            let cells: Vec<String> = group
                .iter()
                .take(10)
                .map(|&i| {
                    let (s, r, c) = nodes[i];
                    format!("{}!{}", quoted(&book.names[s]), a1((r, c)))
                })
                .collect();
            let more = match group.len().saturating_sub(10) {
                0 => String::new(),
                n => format!(" and {n} more"),
            };
            format!(
                "circular reference: {}{more} read one another",
                cells.join(", ")
            )
        })
        .collect()
}

/// Tarjan's strongly connected components, iteratively: each group of 2 or
/// more nodes that reach one another, and each node that reads itself.
fn components(next: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = next.len();
    let (mut index, mut low, mut on) = (vec![usize::MAX; n], vec![0; n], vec![false; n]);
    let (mut stack, mut counter, mut groups) = (Vec::new(), 0, Vec::new());
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work = vec![(root, 0)];
        while let Some((v, i)) = work.pop() {
            if i == 0 {
                (index[v], low[v], on[v]) = (counter, counter, true);
                counter += 1;
                stack.push(v);
            }
            if let Some(&w) = next[v].get(i) {
                work.push((v, i + 1));
                if index[w] == usize::MAX {
                    work.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            if low[v] == index[v] {
                let mut group = Vec::new();
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    group.push(w);
                    if w == v {
                        break;
                    }
                }
                if group.len() > 1 || next[v].contains(&v) {
                    group.sort_unstable();
                    groups.push(group);
                }
            }
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[v]);
            }
        }
    }
    groups
}

/// Every reference-check finding, in names, checks, rows and cycles order.
pub(crate) fn findings(parts: &Parts, book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let model = read_book(parts, book, sheets);
    let mut out = unused_names(parts, book, sheets);
    match &model.dynamic {
        Some(cell) => out.push(format!(
            "not checked for buried checks or unlinked rows: {cell} uses INDIRECT or OFFSET, so what reads a cell is not known"
        )),
        None => {
            out.extend(buried_checks(&model));
            out.extend(unlinked_rows(&model));
        }
    }
    out.extend(circular(&model));
    let iterative = book
        .descendants()
        .find(|n| n.tag_name().name() == "calcPr")
        .and_then(|n| attr(n, "iterate"))
        .is_some_and(|v| matches!(v, "1" | "true"));
    if iterative {
        out.push(
            "iterative calculation is on, so Excel does not warn of a circular reference".into(),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheets() -> Vec<String> {
        vec!["Model".into(), "Cash flow".into(), "oz.Dλ".into()]
    }

    #[test]
    fn references_name_their_sheet_and_shift_when_relative() {
        let r = |f: &str, at| references(f, (2, 2), at, Some(0), &sheets());
        let area = |sheet, top, left, bottom, right| Area {
            sheet,
            top,
            left,
            bottom,
            right,
        };
        assert_eq!(r("A1", (2, 2))[0].area, area(0, 1, 1, 1, 1));
        assert_eq!(
            r("A1+$B$1", (4, 3))
                .iter()
                .map(|x| x.area)
                .collect::<Vec<_>>(),
            [area(0, 3, 2, 3, 2), area(0, 1, 2, 1, 2)]
        );
        assert_eq!(r("'Cash flow'!B2:C9", (2, 2))[0].area, area(1, 2, 2, 9, 3));
        assert_eq!(r("oz.Dλ!$A$1", (2, 2))[0].area, area(2, 1, 1, 1, 1));
        assert_eq!(r("SUM(C:C)", (2, 2))[0].area, area(0, 1, 3, MAX_ROW, 3));
        assert_eq!(r("SUM(3:4)", (2, 2))[0].area, area(0, 3, 1, 4, MAX_COLUMN));
        let sheets3 = |f: &str| {
            r(f, (2, 2))
                .iter()
                .map(|x| x.area.sheet)
                .collect::<Vec<_>>()
        };
        assert_eq!(sheets3("Model:oz.Dλ!A1"), [0, 1, 2]);
        assert_eq!(sheets3("'Model:Cash flow'!a1"), [0, 1]);
        assert_eq!(
            sheets3("SUM([1]Model!A1:A2)+Sales[Cost A1]"),
            Vec::<usize>::new()
        );
        assert!(r("A0", (3, 3)).is_empty());
        assert!(r("A1#", (2, 2))[0].spill);
        for text in [
            "[1]Model!A1",
            "'[Book.xlsx]Model'!A1",
            "\"A1\"",
            "LOG10(2)",
            "Gone!A1",
            "A1",
            "oz.Rate1",
        ] {
            let at = if text == "A1" { (1, 2) } else { (2, 2) };
            let found = r(text, at);
            assert!(found.is_empty() || text == "A1", "{text}: {found:?}");
        }
        // A1 written at B2, read at A2, would be column 0: off the sheet.
        assert!(r("A1", (2, 1)).is_empty());
    }

    #[test]
    fn names_like_cells_and_escaped_brackets_are_no_references() {
        let r = |f: &str| references(f, (1, 1), (1, 1), Some(0), &sheets());
        // Long s and the Kelvin sign fold to S and K, but are not columns.
        for text in [
            "\u{17F}1",
            "\u{212A}1",
            "[1]!FooA1",
            "SUM(Sales['#Items])+N(\"A1\")",
            "SUM(Sales[x']A1])",
        ] {
            assert!(r(text).is_empty(), "{text}: {:?}", r(text));
        }
        assert_eq!(r("a1")[0].area.left, 1);
    }

    #[test]
    fn name_tokens_skip_literals_structured_columns_and_sheets() {
        let tokens = |f: &str| {
            name_tokens(f)
                .into_iter()
                .map(|(q, n)| format!("{}{n}", q.map(|q| q + "!").unwrap_or_default()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            tokens("Rate*\"Tax\"+Sales[[#This Row],[Tax]]+Model!Fee+'Q1 Rate'!A1"),
            ["rate", "sales", "Model!fee", "Q1 Rate!a1"]
        );
        assert_eq!(
            tokens("SUM(Jan:Feb!A1)+[0]!Self+[1]!Other+Sales['#Items]"),
            ["sum", "Jan:Feb!a1", "\u{0}!self", "sales"]
        );
        assert_eq!(tokens("$X$1+X$1+$A:$A+Model!$Tax$1+XFE1"), ["xfe1"]);
    }

    #[test]
    fn structured_references_without_a_table_are_bare() {
        for (code, bare) in [
            ("SUM([Amount])", true),
            ("[@Amount]*2", true),
            ("SUM(Other[Amount])", false),
            ("SUM(Other[[#This Row],[x']y]])", false),
            ("SUM([1]Data!A1)", false),
            ("SUM([1]!Other[Amount])", false),
            ("SUM([0])", true),
        ] {
            assert_eq!(scrub_parts(code).1, bare, "{code}");
        }
        // An external table operand ends at its own closing bracket.
        assert_eq!(
            scrub_parts("SUM([1]!Other[[#Data],[x']y]])+A1"),
            ("SUM( )+A1".to_owned(), false)
        );
        assert_eq!(
            scrub_parts("SUM(Sales[[#Data],[x '[0]])+A1"),
            ("SUM(Sales )+A1".to_owned(), false)
        );
    }

    #[test]
    fn workbook_qualifiers_respect_brackets_and_sheet_names() {
        for (input, expected) in [
            ("'[0]Cash flow'!B3", "'Cash flow'!B3"),
            ("'[0]O''Brien'!B3", "'O''Brien'!B3"),
            ("'[0]'!B3", " "),
            ("'[0]Cash flow'", "'[0]Cash flow'"),
            ("[0]!Name", "\u{0}!Name"),
            ("[0]Sheet!A1", "Sheet!A1"),
            ("[0]Jan:Feb!B3", "Jan:Feb!B3"),
            ("ROWS([0]:Model!B2)", "ROWS( )"),
        ] {
            assert_eq!(scrub_parts(input), (expected.to_owned(), false), "{input}");
        }
    }

    #[test]
    fn position_only_arguments_are_not_dependencies() {
        assert_eq!(
            strip_position_only(
                r#"ROW(A5)+COLUMNS(Model!A1:C1)+CELL("filename",A1)+CELL("contents",A1)+A5"#,
            ),
            r#"0+0+0+CELL("contents",A1)+A5"#
        );
        assert_eq!(
            strip_position_only(
                r#"ROWS(Jan:Feb!A1)+_xlfn.ISFORMULA(A1)+ISFORMULA(B1)+_xlfn.FORMULATEXT(C1)+FORMULATEXT(D1)"#,
            ),
            "0+0+0+0+0"
        );
        let unchanged = r#"'ROW(A1)'!B1+"ROW(A1)"+Sales[ROW(A1)]+Sales[x']ROW(A1)]+Sales[[#This Row],[ROW(A1)]]+MyROW(A1)"#;
        assert_eq!(strip_position_only(unchanged), unchanged);
    }

    fn book(grids: Vec<Grid>) -> Book {
        Book {
            names: sheets(),
            grids,
            reads: Vec::new(),
            named: HashMap::new(),
            plain_names: HashMap::new(),
            tables: Vec::new(),
            dynamic: None,
        }
    }

    #[test]
    fn a_sheet_range_with_an_unknown_end_is_no_reference() {
        let r = |f: &str| references(f, (1, 1), (1, 1), Some(0), &sheets());
        assert!(r("Model:Gone!A1").is_empty());
        assert!(r("Gone:Model!A1").is_empty());
        assert_eq!(r("Model:oz.Dλ!A1").len(), 3);
    }

    #[test]
    fn a_shared_formula_before_its_anchor_is_skipped() {
        let xml = r#"<worksheet><sheetData><row r="1"><c r="A1"><f t="shared" si="0"/></c><c r="B1"><f t="shared" si="1">A1</f></c><c r="C1"><f t="shared" si="1"/></c></row></sheetData></worksheet>"#;
        let doc = Document::parse(xml).unwrap();
        let g = grid(&doc, 0, &[]);
        assert_eq!(
            g.formulas.keys().copied().collect::<Vec<_>>(),
            [(1, 2), (1, 3)]
        );
        assert_eq!(g.formulas[&(1, 3)].origin, (1, 2));
        assert_eq!(g.formulas[&(1, 3)].text, "A1");
    }

    #[test]
    fn a_rule_takes_its_range_from_an_sqref_element() {
        let xml = r#"<worksheet xmlns:x14="urn:x14" xmlns:xm="urn:xm"><x14:dataValidations><x14:dataValidation><x14:formula1><xm:f>Model!$B$1</xm:f></x14:formula1><xm:sqref>C3 D4</xm:sqref></x14:dataValidation></x14:dataValidations></worksheet>"#;
        let doc = Document::parse(xml).unwrap();
        let mut reads = Vec::new();
        rule_reads(&doc, 1, &sheets(), &mut reads);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].area, line(0, 1, 2, 1, 2));
        assert_eq!(reads[0].reader, [line(1, 3, 3, 3, 3), line(1, 4, 4, 4, 4)]);
    }

    #[test]
    fn missing_or_malformed_parts_are_skipped() {
        let mut parts = Parts::new();
        parts.insert(
            "xl/worksheets/_rels/sheet1.xml.rels".into(),
            br#"<Relationships><Relationship Type="x/table" Target="../tables/gone.xml"/><Relationship Type="x/table" Target="../tables/bad.xml"/><Relationship Type="x/table" Target="../tables/table1.xml"/></Relationships>"#.to_vec(),
        );
        parts.insert("xl/tables/bad.xml".into(), b"<table".to_vec());
        parts.insert(
            "xl/tables/table1.xml".into(),
            br#"<table name="Sales" ref="A1:B3"/>"#.to_vec(),
        );
        parts.insert("xl/charts/chart1.xml".into(), b"<chart".to_vec());
        parts.insert(
            "xl/charts/chart2.xml".into(),
            b"<chart><f>Model!A1</f></chart>".to_vec(),
        );
        let mut out = book(vec![]);
        tables(&parts, 0, "xl/worksheets/sheet1.xml", &mut out);
        assert_eq!(out.tables, [line(0, 1, 1, 3, 2)]);
        chart_reads(&mut out, &parts);
        assert_eq!(
            out.reads.iter().map(|r| r.area).collect::<Vec<_>>(),
            [line(0, 1, 1, 1, 1)]
        );
        let defined = BTreeSet::from([(None, "sales".to_owned())]);
        let (_, unscoped) = collect_used_names(&parts, &[], &sheets(), &defined);
        assert!(unscoped.contains("sales"), "{unscoped:?}");
    }

    #[test]
    fn only_sheet_references_and_known_names_make_a_plain_name() {
        let defined = BTreeSet::from([(Some(1), "rate".to_owned()), (None, "base".to_owned())]);
        let deps = |text: &str| plain_name_deps(text, None, &sheets(), &defined);
        assert_eq!(
            deps("='Cash flow'!rate, base, Model!A1"),
            Some(vec![(Some(1), "rate".into()), (None, "base".into())])
        );
        for text in ["A1", "Gone!A1", "\"x\"", "Model!", "'Model'"] {
            assert_eq!(deps(text), None, "{text}");
        }
    }

    #[test]
    fn a_spill_reference_reads_its_anchors_array() {
        let mut grid = Grid::default();
        grid.formulas.insert(
            (1, 1),
            Formula {
                text: "SEQUENCE(3)".into(),
                origin: (1, 1),
                spill: Some((3, 1)),
            },
        );
        let b = book(vec![grid]);
        let at = |sheet_cell: (usize, usize), spill| {
            let (r, c) = sheet_cell;
            b.resolve(Ref {
                area: line(0, r, c, r, c),
                spill,
            })
        };
        assert_eq!(at((1, 1), true), line(0, 1, 1, 3, 1));
        assert_eq!(at((1, 1), false), line(0, 1, 1, 1, 1));
        assert_eq!(at((2, 2), true), line(0, 2, 2, 2, 2));
    }
}
