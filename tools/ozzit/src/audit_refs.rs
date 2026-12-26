// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The reference checks of `ozzit audit`: defined names that nothing uses, check
//! rows that nothing reads, rows a SUM total leaves out, and circular references.
//! Every check reads the formulas the file records; a reference built at run
//! time, through `INDIRECT` or `OFFSET`, cannot be followed, so a workbook whose
//! cells use either is not checked for buried checks or unlinked rows.
use crate::archive::Parts;
use crate::audit::{MAX_COLUMN, MAX_ROW, Sheet, a1, attr, children, parse_a1, quoted, walk_cells};
use crate::common::{re, resolve_target};
use crate::workbook::xml_part;
use fancy_regex::{NoExpand, Regex};
use roxmltree::{Document, Node};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, LazyLock};

/// An optional sheet or sheet-range prefix, then a cell, a cell range, whole
/// columns or whole rows, then an optional spill `#`. A reference inside a name
/// or function name does not match; [`scrub`] has already removed references to
/// other workbooks and structured references. Columns are ASCII letters in
/// either case: a case-insensitive `[A-Z]` would also match `ſ` and `K`.
const REFERENCE: &str = r"(?<![\p{L}\p{N}_.$\[\]'!])(?:(?:'((?:[^']|'')+)'|([\p{L}_\\][\p{L}\p{N}_.]*(?::[\p{L}_\\][\p{L}\p{N}_.]*)?))!)?(\$?[A-Za-z]{1,3}\$?[0-9]{1,7}(?:\.?:\.?\$?[A-Za-z]{1,3}\$?[0-9]{1,7})?|\$?[A-Za-z]{1,3}\.?:\.?\$?[A-Za-z]{1,3}|\$?[0-9]{1,7}\.?:\.?\$?[0-9]{1,7})(#?)(?![\p{L}\p{N}_.(\[])";
/// A function whose reference or name argument is read for its position, not
/// its value, such as `ROW(A1)` or `CELL("filename", A1)`. Anchored at the
/// start of a non-quoted slice; [`strip_position_only`] guards word boundaries.
const POSITION_ONLY: &str = r#"^(?i)(?:(?:ROWS?|COLUMNS?|ISREF|(?:_xlfn\.)?(?:ISFORMULA|FORMULATEXT))\(|CELL\(\s*"(?:filename|address|row|col|width)"\s*,)\s*(?:\[0\]!|'(?:[^']|'')+'!|(?:\[0\])?[\p{L}_\\][\p{L}\p{N}_.]*(?::[\p{L}_\\][\p{L}\p{N}_.]*)?!)?(?:\$?[A-Z]{0,3}\$?[0-9]{0,7}(?:\.?:\.?\$?[A-Z]{0,3}\$?[0-9]{0,7})?#?|[\p{L}_\\][\p{L}\p{N}_.\\?]*#?)\s*\)"#;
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
const SUM_RANGE: &str = r"^\$?[A-Z]{1,3}\$?[0-9]{1,7}\.?:\.?\$?[A-Z]{1,3}\$?[0-9]{1,7}$";
const QUOTED_SHEET: &str = r"'(?:[^']|'')*'";

static RE_REFERENCE: LazyLock<Arc<Regex>> = LazyLock::new(|| re(REFERENCE));
static RE_POSITION_ONLY: LazyLock<Arc<Regex>> = LazyLock::new(|| re(POSITION_ONLY));
static RE_DYNAMIC: LazyLock<Arc<Regex>> = LazyLock::new(|| re(DYNAMIC));
static RE_CALL: LazyLock<Arc<Regex>> = LazyLock::new(|| re(CALL));
static RE_NAME_TOKEN: LazyLock<Arc<Regex>> = LazyLock::new(|| re(NAME_TOKEN));
static RE_CHECK_LABEL: LazyLock<Arc<Regex>> = LazyLock::new(|| re(CHECK_LABEL));
static RE_EXTERNAL: LazyLock<Arc<Regex>> = LazyLock::new(|| re(EXTERNAL));
static RE_THIS_BOOK: LazyLock<Arc<Regex>> = LazyLock::new(|| re(THIS_BOOK));
static RE_THIS_BOOK_BANG: LazyLock<Arc<Regex>> = LazyLock::new(|| re(&format!("{THIS_BOOK}(?=!)")));
static RE_SUM_RANGE: LazyLock<Arc<Regex>> = LazyLock::new(|| re(SUM_RANGE));
static RE_QUOTED_SHEET: LazyLock<Arc<Regex>> = LazyLock::new(|| re(QUOTED_SHEET));
static RE_DEFINED_NAME_ERROR: LazyLock<Arc<Regex>> = LazyLock::new(|| re(DEFINED_NAME_ERROR));

/// Reads spanning more rows than this live in `wide` rather than per-row buckets.
const MAX_ROW_BUCKET_SPAN: usize = 32;

/// Spatial index over `Area` items on one sheet for fast intersection queries.
#[derive(Default)]
struct AreaIndex {
    items: Vec<(Area, usize)>,
    by_row: HashMap<usize, Vec<usize>>,
    wide: Vec<usize>,
}

impl AreaIndex {
    fn from_areas(areas: impl IntoIterator<Item = (Area, usize)>) -> Self {
        let mut items: Vec<(Area, usize)> = areas.into_iter().collect();
        items.sort_unstable_by_key(|(a, _)| a.top);
        let mut by_row: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut wide = Vec::new();
        for (i, (area, _)) in items.iter().enumerate() {
            if area.bottom.saturating_sub(area.top) <= MAX_ROW_BUCKET_SPAN {
                for r in area.top..=area.bottom {
                    by_row.entry(r).or_default().push(i);
                }
            } else {
                wide.push(i);
            }
        }
        Self {
            items,
            by_row,
            wide,
        }
    }

    fn any_meeting(&self, query: &Area, mut pred: impl FnMut(usize) -> bool) -> bool {
        if query.bottom.saturating_sub(query.top) <= MAX_ROW_BUCKET_SPAN {
            for r in query.top..=query.bottom {
                if let Some(indices) = self.by_row.get(&r) {
                    for &i in indices {
                        let (area, payload) = self.items[i];
                        if area.meets(query) && pred(payload) {
                            return true;
                        }
                    }
                }
            }
            for &i in &self.wide {
                let (area, payload) = self.items[i];
                if area.meets(query) && pred(payload) {
                    return true;
                }
            }
            return false;
        }
        let end = self.items.partition_point(|(a, _)| a.top <= query.bottom);
        for &(area, payload) in &self.items[..end] {
            if area.meets(query) && pred(payload) {
                return true;
            }
        }
        false
    }

    fn for_each_meeting(&self, query: &Area, mut visit: impl FnMut(usize)) {
        if query.bottom.saturating_sub(query.top) <= MAX_ROW_BUCKET_SPAN {
            for r in query.top..=query.bottom {
                if let Some(indices) = self.by_row.get(&r) {
                    for &i in indices {
                        let (area, payload) = self.items[i];
                        if area.meets(query) {
                            visit(payload);
                        }
                    }
                }
            }
            for &i in &self.wide {
                let (area, payload) = self.items[i];
                if area.meets(query) {
                    visit(payload);
                }
            }
            return;
        }
        let end = self.items.partition_point(|(a, _)| a.top <= query.bottom);
        for &(area, payload) in &self.items[..end] {
            if area.meets(query) {
                visit(payload);
            }
        }
    }
}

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

struct DataTable {
    body: Area,
    dt2d: bool,
    dtr: bool,
    r1: Option<String>,
    r2: Option<String>,
}

#[derive(Default)]
struct Grid {
    formulas: BTreeMap<(usize, usize), Formula>,
    numbers: BTreeMap<(usize, usize), String>,
    labels: BTreeMap<(usize, usize), String>,
    spills: Vec<Area>,
    data_tables: Vec<DataTable>,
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
    read_indices: Vec<AreaIndex>,
    spill_indices: Vec<AreaIndex>,
    /// (scope, lower-case name or table) → the areas it names, aliases
    /// followed; a workbook name or table has no scope.
    named: HashMap<Scoped, Vec<Area>>,
    /// The same, for names that are references alone.
    plain_names: HashMap<Scoped, Vec<Area>>,
    /// Defined names whose definitions (or aliases) contain TRIMRANGE operators.
    trim_names: BTreeSet<Scoped>,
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
    let bytes = text.as_bytes();
    let mut i = 0;
    let dollar1 = bytes.get(i) == Some(&b'$');
    if dollar1 {
        i += 1;
    }
    let col_start = i;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    let col_bytes = &bytes[col_start..i];
    let dollar2 = bytes.get(i) == Some(&b'$');
    if dollar2 {
        i += 1;
    }
    let row_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i != bytes.len() {
        return None;
    }
    let row_bytes = &bytes[row_start..i];
    let column = (!col_bytes.is_empty()).then(|| {
        let number = col_bytes.iter().fold(0usize, |n, b| {
            n * 26 + usize::from(b.to_ascii_uppercase()) - 64
        });
        (number, dollar1)
    });
    // `$3` alone matches its dollar in the first group.
    let absolute = dollar2 || (column.is_none() && dollar1);
    let row = (!row_bytes.is_empty())
        .then(|| text[row_start..i].parse().ok().map(|r| (r, absolute)))
        .flatten();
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

fn strip_this_book(code: &str) -> Cow<'_, str> {
    if !code.contains("[0]") {
        return Cow::Borrowed(code);
    }
    let code = strip_quoted_this_book(code);
    let code = RE_THIS_BOOK_BANG.replace_all(&code, NoExpand(WORKBOOK));
    Cow::Owned(RE_THIS_BOOK.replace_all(&code, NoExpand("")).into_owned())
}

/// Code with references to other workbooks and the bracketed parts of
/// structured references blanked, so neither is read as a local reference,
/// and whether a structured reference names no table. Inside brackets an
/// apostrophe escapes the next character.
fn scrub_parts(code: &str) -> (Cow<'_, str>, bool) {
    if !code.contains('[') {
        return (Cow::Borrowed(code), false);
    }
    let code = strip_this_book(code);
    let code = RE_EXTERNAL.replace_all(&code, NoExpand(" "));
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
    (Cow::Owned(out), bare)
}

fn scrub(code: &str) -> Cow<'_, str> {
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

fn split_range(text: &str) -> (&str, &str) {
    match text.split_once(':') {
        Some((a, b)) => (
            a.strip_suffix('.').unwrap_or(a),
            b.strip_prefix('.').unwrap_or(b),
        ),
        None => (text, text),
    }
}

fn references_in(
    pieces: &[(bool, String)],
    origin: (usize, usize),
    at: (usize, usize),
    own: Option<usize>,
    sheets: &[String],
) -> Vec<Ref> {
    let by = (at.0 as i64 - origin.0 as i64, at.1 as i64 - origin.1 as i64);
    let pattern = &*RE_REFERENCE;
    let mut out = Vec::new();
    for (literal, piece) in pieces {
        if *literal {
            continue;
        }
        let piece = scrub(piece);
        for m in pattern.captures_iter(piece.as_ref()).flatten() {
            let targets = match (m.get(1), m.get(2)) {
                (Some(q), _) => prefix_sheets(&q.as_str().replace("''", "'"), sheets),
                (None, Some(p)) => prefix_sheets(p.as_str(), sheets),
                (None, None) => own.into_iter().collect(),
            };
            let text = &m[3];
            let (first, last) = split_range(text);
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

fn references(
    formula: &str,
    origin: (usize, usize),
    at: (usize, usize),
    own: Option<usize>,
    sheets: &[String],
) -> Vec<Ref> {
    references_in(&split(formula), origin, at, own, sheets)
}

/// Blank A1, column or row references containing `$`, which cannot be defined
/// names, whilst leaving bare identifiers like `XFE1` untouched.
fn strip_dollar_refs(code: &str) -> Cow<'_, str> {
    if !code.contains('$') {
        return Cow::Borrowed(code);
    }
    RE_REFERENCE.replace_all(code, |m: &fancy_regex::Captures<'_, str>| {
        if m[3].contains('$') {
            " ".into()
        } else {
            m[0].to_owned()
        }
    })
}

/// The names a formula may use, each with its sheet qualifier if it has one;
/// a sheet or 3-D sheet-range qualifier is not itself a name.
fn name_tokens_in(pieces: &[(bool, String)]) -> Vec<NameRef> {
    let mut out = Vec::new();
    for (literal, piece) in pieces {
        if *literal {
            continue;
        }
        let scrubbed = scrub(piece);
        let piece = strip_dollar_refs(&scrubbed);
        for m in RE_NAME_TOKEN.captures_iter(piece.as_ref()).flatten() {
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

fn name_tokens(formula: &str) -> Vec<NameRef> {
    name_tokens_in(&split(formula))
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
    walk_cells(doc, |cell, at| match children(cell, "f").next() {
        Some(f) => add_formula(&mut grid, &mut shared, f, sheet, at),
        None => add_value(&mut grid, cell, at, strings),
    });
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
    if attr(f, "t") == Some("dataTable") {
        add_data_table(grid, f, sheet, at);
        return;
    }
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

fn add_data_table(grid: &mut Grid, f: Node<'_, '_>, sheet: usize, at: (usize, usize)) {
    let Some(body) = attr(f, "ref").and_then(|r| parse_area(sheet, r)) else {
        return;
    };
    if body.top == 0
        || body.left == 0
        || body.bottom > MAX_ROW
        || body.right > MAX_COLUMN
        || body.top > body.bottom
        || body.left > body.right
        || !(body.top..=body.bottom).contains(&at.0)
        || !(body.left..=body.right).contains(&at.1)
    {
        return;
    }
    let flag = |name| matches!(attr(f, name), Some("1" | "true"));
    let r1 = (!flag("del1"))
        .then(|| attr(f, "r1").map(str::to_owned))
        .flatten();
    let r2 = (!flag("del2"))
        .then(|| attr(f, "r2").map(str::to_owned))
        .flatten();
    grid.data_tables.push(DataTable {
        body,
        dt2d: flag("dt2D"),
        dtr: flag("dtr"),
        r1,
        r2,
    });
}

fn add_value(grid: &mut Grid, cell: Node<'_, '_>, at: (usize, usize), strings: &[String]) {
    match attr(cell, "t") {
        None | Some("n") => {
            if let Some(v) = children(cell, "v").next() {
                grid.numbers
                    .insert(at, v.text().unwrap_or_default().to_owned());
            }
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
        read_indices: Vec::new(),
        spill_indices: Vec::new(),
        named: HashMap::new(),
        plain_names: HashMap::new(),
        trim_names: BTreeSet::new(),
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
    out.build_indices();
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
    let (first, last) = split_range(&m[3]);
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
        let rest = RE_REFERENCE.replace_all(&code, |m: &fancy_regex::Captures<'_, str>| {
            if valid_ref_target(m, sheets) {
                " ".into()
            } else {
                m[0].to_owned()
            }
        });
        let rest = RE_NAME_TOKEN.replace_all(&rest, |m: &fancy_regex::Captures<'_, str>| {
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
    has_trim: bool,
}

fn plain_keys(direct: &HashMap<Scoped, Defined>) -> BTreeSet<Scoped> {
    let mut plain: BTreeSet<Scoped> = direct
        .iter()
        .filter(|(_, d)| d.deps.is_some())
        .map(|(k, _)| k.clone())
        .collect();
    let mut rev: HashMap<&Scoped, Vec<&Scoped>> = HashMap::new();
    let mut bad = Vec::new();
    for (k, d) in direct {
        if let Some(list) = &d.deps {
            for dep in list {
                if plain.contains(dep) {
                    rev.entry(dep).or_default().push(k);
                } else {
                    bad.push(k);
                    break;
                }
            }
        }
    }
    while let Some(node) = bad.pop() {
        plain.remove(node);
        if let Some(parents) = rev.remove(node) {
            for parent in parents {
                if plain.remove(parent) {
                    bad.push(parent);
                }
            }
        }
    }
    plain
}

fn follow_aliases(
    start: &Scoped,
    direct: &HashMap<Scoped, Defined>,
    sheets: &[String],
) -> Vec<Area> {
    let mut all = Vec::new();
    let mut seen: HashSet<&Scoped> = HashSet::new();
    let mut queue = vec![start];
    // Follow aliases, a name whose definition names another, once each.
    while let Some(k) = queue.pop() {
        if !seen.insert(k) {
            continue;
        }
        // The start is a key of `direct`, and the queue takes only its keys.
        let entry = &direct[k];
        all.extend(&entry.areas);
        for t in &entry.tokens {
            if let Some((target, _)) = name_key(sheets, |x| direct.contains_key(x), k.0, t)
                .and_then(|key| direct.get_key_value(&key))
            {
                queue.push(target);
            }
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
                    has_trim: text.contains(".:") || text.contains(":."),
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
    out.trim_names = collect_trim_names(&out.names, &direct);
}

fn collect_trim_names(names: &[String], direct: &HashMap<Scoped, Defined>) -> BTreeSet<Scoped> {
    let mut rev: HashMap<Scoped, Vec<Scoped>> = HashMap::new();
    let mut trim_names: BTreeSet<Scoped> = BTreeSet::new();
    let mut queue: Vec<Scoped> = Vec::new();
    for (key, d) in direct {
        if d.has_trim {
            trim_names.insert(key.clone());
            queue.push(key.clone());
        } else {
            for t in &d.tokens {
                if let Some(target) = name_key(names, |k| direct.contains_key(k), key.0, t)
                    .filter(|k| direct.contains_key(k))
                {
                    rev.entry(target).or_default().push(key.clone());
                }
            }
        }
    }
    while let Some(node) = queue.pop() {
        if let Some(parents) = rev.remove(&node) {
            for parent in parents {
                if trim_names.insert(parent.clone()) {
                    queue.push(parent);
                }
            }
        }
    }
    trim_names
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
            let pieces = split(&f.text);
            let mut areas = resolve_pieces_areas(book, &pieces, f.origin, at, sheet, &book.named);
            // A structured reference without a table name reads its own table.
            let bare = pieces
                .iter()
                .any(|(literal, piece)| !literal && scrub_parts(piece).1);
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
    if !formula.contains('(') {
        return false;
    }
    split(formula)
        .into_iter()
        .any(|(literal, piece)| !literal && RE_DYNAMIC.is_match(&piece).unwrap_or(false))
}

impl Book {
    fn build_indices(&mut self) {
        let n = self.grids.len();
        let mut by_sheet_reads: Vec<Vec<(Area, usize)>> = vec![Vec::new(); n];
        for (idx, read) in self.reads.iter().enumerate() {
            by_sheet_reads[read.area.sheet].push((read.area, idx));
        }
        self.read_indices = by_sheet_reads
            .into_iter()
            .map(AreaIndex::from_areas)
            .collect();
        self.spill_indices = self
            .grids
            .iter()
            .map(|g| {
                AreaIndex::from_areas(g.spills.iter().copied().enumerate().map(|(i, a)| (a, i)))
            })
            .collect();
    }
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
        self.read_indices[area.sheet].any_meeting(area, |idx| {
            !self.reads[idx].reader.iter().any(|r| r.meets(group))
        })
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
                    && piece.contains('(')
                    && RE_CALL
                        .is_match(
                            RE_QUOTED_SHEET
                                .replace_all(&scrub(&piece), NoExpand(" "))
                                .as_ref(),
                        )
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

fn check_rollups(book: &Book, checks: &[Area]) -> Vec<bool> {
    let mut checks_by_sheet: Vec<Vec<(Area, usize)>> = vec![Vec::new(); book.grids.len()];
    for (idx, &area) in checks.iter().enumerate() {
        checks_by_sheet[area.sheet].push((area, idx));
    }
    let check_indices: Vec<AreaIndex> = checks_by_sheet
        .into_iter()
        .map(AreaIndex::from_areas)
        .collect();
    let mut rolls_up = vec![false; checks.len()];
    for r in &book.reads {
        let mut readers = Vec::new();
        for reader in &r.reader {
            check_indices[reader.sheet].for_each_meeting(reader, |ci| readers.push(ci));
        }
        if readers.is_empty() {
            continue;
        }
        let target = &check_indices[r.area.sheet];
        for ci in readers {
            if !rolls_up[ci] && target.any_meeting(&r.area, |other| other != ci) {
                rolls_up[ci] = true;
            }
        }
    }
    rolls_up
}

/// Rows labelled as a check whose formulas nothing outside the row reads, and
/// which read no other check: a check that no roll-up or summary shows.
fn buried_checks(book: &Book) -> Vec<String> {
    let mut rows: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for &at in grid.formulas.keys() {
            if book
                .label(sheet, at)
                .is_some_and(|l| RE_CHECK_LABEL.is_match(l).unwrap_or(false))
            {
                rows.entry((sheet, at.0)).or_default().push(at);
            }
        }
    }
    if rows.is_empty() {
        return Vec::new();
    }
    let checks: Vec<Area> = rows
        .iter()
        .map(|(&(sheet, row), cells)| line(sheet, row, cells[0].1, row, cells[cells.len() - 1].1))
        .collect();
    let rolls_up = check_rollups(book, &checks);
    let mut out = Vec::new();
    for (((&(sheet, _), cells), group), is_rollup) in rows.iter().zip(&checks).zip(rolls_up) {
        if is_rollup
            || cells
                .iter()
                .any(|&at| book.is_read(&book.formula_area(sheet, at), group))
        {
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
    if !RE_SUM_RANGE.is_match(inner.trim()).unwrap_or(false) {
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
                let cell = line(sheet, gap.0, gap.1, gap.0, gap.1);
                let in_spill = book.spill_indices[sheet].any_meeting(&cell, |si| {
                    let s = grid.spills[si];
                    (s.top, s.left) != gap
                });
                let holds = grid.numbers.contains_key(&gap) || grid.formulas.contains_key(&gap);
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
#[cfg(test)]
fn strip_position_only(formula: &str) -> String {
    strip_position_only_with_trim(formula, &[], 0, &HashMap::new(), &BTreeSet::new())
}

fn could_start_position_only(tail: &str) -> bool {
    let bytes = tail.as_bytes();
    let Some((b0, b1, b2)) = bytes
        .first()
        .zip(bytes.get(1))
        .zip(bytes.get(2))
        .map(|((&a, &b), &c)| (a, b, c))
    else {
        return false;
    };
    if !(b0.is_ascii() && b1.is_ascii() && b2.is_ascii()) {
        return true;
    }
    matches!(
        [
            b0.to_ascii_uppercase(),
            b1.to_ascii_uppercase(),
            b2.to_ascii_uppercase()
        ],
        [b'R', b'O', b'W']
            | [b'C', b'O', b'L']
            | [b'I', b'S', b'R']
            | [b'I', b'S', b'F']
            | [b'F', b'O', b'R']
            | [b'_', b'X', b'L']
            | [b'C', b'E', b'L']
    )
}

fn strip_position_only_with_trim(
    formula: &str,
    names: &[String],
    sheet: usize,
    named: &HashMap<Scoped, Vec<Area>>,
    trim_names: &BTreeSet<Scoped>,
) -> String {
    if !formula.contains('(') {
        return formula.to_owned();
    }
    let mut out = String::with_capacity(formula.len());
    let pattern = &*RE_POSITION_ONLY;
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
        if !word_prev
            && could_start_position_only(&formula[i..])
            && let Some(m) = pattern.find(&formula[i..]).ok().flatten()
            && !m.as_str().contains(".:")
            && !m.as_str().contains(":.")
            && !name_tokens(m.as_str()).iter().any(|t| {
                name_key(names, |k| named.contains_key(k), Some(sheet), t)
                    .is_some_and(|k| trim_names.contains(&k))
            })
        {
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
            let text = strip_position_only_with_trim(
                &f.text,
                &book.names,
                sheet,
                &book.named,
                &book.trim_names,
            );
            let areas = resolve_expr_areas(book, &text, f.origin, at, sheet, &book.plain_names);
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
    book.spill_indices[s].for_each_meeting(&area, |si| {
        let spill = g.spills[si];
        to.insert((s, spill.top, spill.left));
    });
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

const BUILTIN_SCOPED_NAMES: &[&str] = &[
    "_xlnm.print_area",
    "_xlnm.print_titles",
    "_xlnm._filterdatabase",
    "_xlnm.criteria",
    "_xlnm.extract",
    "_xlnm.consolidate_area",
    "_xlnm.sheet_title",
];

const CALCULATED_ARRAYS: &[&str] = &[
    "FILTER",
    "TAKE",
    "DROP",
    "UNIQUE",
    "SORT",
    "HSTACK",
    "VSTACK",
    "CHOOSEROWS",
    "CHOOSECOLS",
];

fn clean_def<'a>(n: Node<'a, 'a>) -> &'a str {
    n.text().unwrap_or_default().trim().trim_start_matches('=')
}

/// Sheet-scoped defined names that share a case-insensitive name with a
/// workbook-scoped defined name, excluding Excel's 7 built-in sheet-scoped names.
fn shadowed_names(book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let global: HashMap<String, (&str, &str)> = book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName" && attr(*n, "localSheetId").is_none())
        .map(|n| {
            let key = attr(n, "name").unwrap_or_default();
            (key.to_lowercase(), (key, clean_def(n)))
        })
        .collect();
    let mut out = Vec::new();
    for node in book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
    {
        let Some(id_raw) = attr(node, "localSheetId") else {
            continue;
        };
        let key = attr(node, "name").unwrap_or_default();
        let lower = key.to_lowercase();
        let Some(&(wb_key, wb_def)) = (!BUILTIN_SCOPED_NAMES.contains(&lower.as_str()))
            .then(|| global.get(&lower))
            .flatten()
        else {
            continue;
        };
        let scope = id_raw
            .parse::<usize>()
            .ok()
            .and_then(|i| sheets.get(i))
            .map_or_else(
                || format!("localSheetId {id_raw}"),
                |s| format!("sheet {}", s.name),
            );
        let kind = if lower.starts_with("oz.") {
            "workbook-scoped Ozzit name"
        } else {
            "workbook-scoped name"
        };
        let diff = if clean_def(node) != wb_def {
            ", with a different definition"
        } else {
            ""
        };
        out.push(format!(
            "shadowed name: {key} ({scope}) shadows {kind} {wb_key}{diff}"
        ));
    }
    out
}

fn strip_xl_prefix(name: &str) -> String {
    let mut s = name.to_ascii_uppercase();
    loop {
        if let Some(rest) = s.strip_prefix("_XLFN.") {
            s = rest.to_owned();
        } else if let Some(rest) = s.strip_prefix("_XLWS.") {
            s = rest.to_owned();
        } else {
            return s;
        }
    }
}

fn skip_quoted(text: &str, mut j: usize, quote: char) -> usize {
    j += quote.len_utf8();
    while let Some(c) = text[j..].chars().next() {
        j += c.len_utf8();
        if c == quote {
            if text[j..].starts_with(quote) {
                j += quote.len_utf8();
            } else {
                break;
            }
        }
    }
    j
}

fn parse_call_args(text: &str, open: usize) -> Option<(Vec<&str>, usize)> {
    let mut args = Vec::new();
    let mut start = open + 1;
    let mut i = start;
    let (mut paren, mut brace) = (1usize, 0usize);
    while i < text.len() {
        let c = text[i..].chars().next()?;
        match c {
            '"' | '\'' => i = skip_quoted(text, i, c),
            '[' => i = bracket_span(text, i),
            '{' => {
                brace += 1;
                i += 1;
            }
            '}' => {
                brace = brace.saturating_sub(1);
                i += 1;
            }
            '(' => {
                paren += 1;
                i += 1;
            }
            ')' => {
                paren -= 1;
                if paren == 0 {
                    let tail = &text[start..i];
                    if !args.is_empty() || !tail.trim().is_empty() {
                        args.push(tail);
                    }
                    return Some((args, i + 1));
                }
                i += 1;
            }
            ',' if paren == 1 && brace == 0 => {
                args.push(&text[start..i]);
                i += 1;
                start = i;
            }
            _ => i += c.len_utf8(),
        }
    }
    None
}

fn outer_call(mut expr: &str) -> Option<(String, Vec<&str>)> {
    loop {
        expr = expr.trim();
        if expr.starts_with('(')
            && let Some((args, end)) = parse_call_args(expr, 0)
            && end == expr.len()
            && args.len() == 1
        {
            expr = args[0];
            continue;
        }
        break;
    }
    let ident_end = expr
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '.' | '\\')))
        .unwrap_or(expr.len());
    if ident_end == 0 || !expr[ident_end..].starts_with('(') {
        return None;
    }
    let (args, end) = parse_call_args(expr, ident_end)?;
    (end == expr.len()).then(|| (strip_xl_prefix(&expr[..ident_end]), args))
}

fn extract_calls(formula: &str) -> Vec<(String, Vec<&str>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < formula.len() {
        let c = formula[i..].chars().next().unwrap();
        match c {
            '"' | '\'' => i = skip_quoted(formula, i, c),
            '[' => i = bracket_span(formula, i),
            _ if c.is_alphabetic() || matches!(c, '_' | '\\') => {
                let start = i;
                i += c.len_utf8();
                while let Some(d) = formula[i..].chars().next() {
                    if d.is_alphanumeric() || matches!(d, '_' | '.' | '\\') {
                        i += d.len_utf8();
                    } else {
                        break;
                    }
                }
                if formula[i..].starts_with('(') {
                    if let Some((args, _)) = parse_call_args(formula, i) {
                        out.push((strip_xl_prefix(&formula[start..i]), args));
                    }
                    i += 1;
                }
            }
            _ => i += c.len_utf8(),
        }
    }
    out
}

/// Canonical IEEE-754 numeric key for Excel's 15-significant-digit coercion,
/// or `None` if `raw` is not a finite numeric string.
fn excel_numeric_key(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if s.is_empty()
        || !s.bytes().any(|b| b.is_ascii_digit())
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'))
    {
        return None;
    }
    let (sign, rest) = match s.as_bytes()[0] {
        b'+' => ("", &s[1..]),
        b'-' => ("-", &s[1..]),
        _ => ("", s),
    };
    let normalized = if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
        let digits = rest.trim_start_matches('0');
        if digits.len() > 15 {
            let mut buf = String::with_capacity(sign.len() + digits.len());
            buf.push_str(sign);
            buf.push_str(&digits[..15]);
            buf.extend(std::iter::repeat_n('0', digits.len() - 15));
            buf
        } else {
            s.to_owned()
        }
    } else {
        s.to_owned()
    };
    let value: f64 = normalized.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    let value = if value == 0.0 { 0.0 } else { value };
    Some(value.to_bits())
}

fn unquote_string_literal(expr: &str) -> Option<String> {
    let inner = expr.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            if chars.next() != Some('"') {
                return None;
            }
            out.push('"');
        } else {
            out.push(c);
        }
    }
    Some(out)
}

fn resolve_pieces_areas(
    book: &Book,
    pieces: &[(bool, String)],
    origin: (usize, usize),
    at: (usize, usize),
    sheet: usize,
    names: &HashMap<Scoped, Vec<Area>>,
) -> Vec<Area> {
    let mut areas: Vec<Area> = references_in(pieces, origin, at, Some(sheet), &book.names)
        .into_iter()
        .map(|r| book.resolve(r))
        .collect();
    for token in name_tokens_in(pieces) {
        areas.extend(book.name_areas(names, sheet, &token));
    }
    areas
}

fn resolve_expr_areas(
    book: &Book,
    expr: &str,
    origin: (usize, usize),
    at: (usize, usize),
    sheet: usize,
    names: &HashMap<Scoped, Vec<Area>>,
) -> Vec<Area> {
    resolve_pieces_areas(book, &split(expr), origin, at, sheet, names)
}

/// Whether `areas` contains at least 2 distinct representations (with at least
/// 1 stored as text) that Excel coerces to the same numeric value.
fn range_coercion_collision(book: &Book, areas: &[Area]) -> Option<(String, String)> {
    let mut seen: BTreeMap<u64, BTreeSet<(bool, String)>> = BTreeMap::new();
    for &area in areas {
        if area.top == 0
            || area.left == 0
            || area.top > area.bottom
            || area.left > area.right
            || area.bottom > MAX_ROW
            || area.right > MAX_COLUMN
        {
            continue;
        }
        let g = &book.grids[area.sheet];
        for (&(_, col), val) in g.numbers.range((area.top, 0)..=(area.bottom, MAX_COLUMN)) {
            if (area.left..=area.right).contains(&col)
                && let Some(k) = excel_numeric_key(val)
            {
                seen.entry(k)
                    .or_default()
                    .insert((false, val.trim().to_owned()));
            }
        }
        for (&(_, col), lbl) in g.labels.range((area.top, 0)..=(area.bottom, MAX_COLUMN)) {
            if (area.left..=area.right).contains(&col)
                && let Some(k) = excel_numeric_key(lbl)
            {
                seen.entry(k)
                    .or_default()
                    .insert((true, lbl.trim().to_owned()));
            }
        }
    }
    for entries in seen.values() {
        if entries.len() >= 2 && entries.iter().any(|(is_text, _)| *is_text) {
            let mut iter = entries.iter();
            let first = iter.next().unwrap();
            let second = iter.next().unwrap();
            let fmt = |(is_text, s): &(bool, String)| {
                if *is_text {
                    format!("\"{s}\"")
                } else {
                    s.clone()
                }
            };
            return Some((fmt(first), fmt(second)));
        }
    }
    None
}

fn ifs_range_indices(name: &str, len: usize) -> Vec<usize> {
    match name {
        "COUNTIF" => (0..len.min(1)).collect(),
        "SUMIF" | "AVERAGEIF" => {
            let mut v = Vec::new();
            if len >= 1 {
                v.push(0);
            }
            if len >= 3 {
                v.push(2);
            }
            v
        }
        "COUNTIFS" => (0..len).step_by(2).collect(),
        "SUMIFS" | "AVERAGEIFS" | "MINIFS" | "MAXIFS" => {
            let mut v = Vec::new();
            if len >= 1 {
                v.push(0);
            }
            v.extend((1..len).step_by(2));
            v
        }
        _ => Vec::new(),
    }
}

fn ifs_criteria_pairs(name: &str, len: usize) -> Vec<(usize, usize)> {
    match name {
        "SUMIF" | "COUNTIF" | "AVERAGEIF" if len >= 2 => vec![(0, 1)],
        "COUNTIFS" => (0..len.saturating_sub(1))
            .step_by(2)
            .map(|i| (i, i + 1))
            .collect(),
        "SUMIFS" | "AVERAGEIFS" | "MINIFS" | "MAXIFS" => (1..len.saturating_sub(1))
            .step_by(2)
            .map(|i| (i, i + 1))
            .collect(),
        _ => Vec::new(),
    }
}

struct CellCtx<'a> {
    sheet: usize,
    at: (usize, usize),
    f: &'a Formula,
    place: String,
}

fn is_full_reference(expr: &str) -> bool {
    let norm = strip_this_book(expr);
    !norm.is_empty()
        && RE_REFERENCE
            .find(norm.as_ref())
            .ok()
            .flatten()
            .is_some_and(|m| m.start() == 0 && m.end() == norm.len())
}

/// Resolve a direct criteria-range expression (a plain cell/range reference or
/// a single plain defined name) without scanning function arguments such as
/// `INDEX(A1:A3, 3)` or multi-column structured table references.
fn resolve_direct_criteria_areas(
    book: &Book,
    expr: &str,
    origin: (usize, usize),
    at: (usize, usize),
    sheet: usize,
) -> Option<Vec<Area>> {
    let trimmed = expr.trim();
    if is_full_reference(trimmed) {
        let refs = references(trimmed, origin, at, Some(sheet), &book.names);
        if refs.len() == 1 {
            return Some(vec![book.resolve(refs[0])]);
        }
    }
    let norm = strip_this_book(trimmed);
    let full_name = !norm.is_empty()
        && RE_NAME_TOKEN
            .find(norm.as_ref())
            .ok()
            .flatten()
            .is_some_and(|m| m.start() == 0 && m.end() == norm.len());
    let token = full_name
        .then(|| name_tokens(trimmed))
        .filter(|t| t.len() == 1)
        .and_then(|mut t| t.pop())?;
    let areas = book.name_areas(&book.plain_names, sheet, &token);
    (!areas.is_empty()).then(|| areas.to_vec())
}

fn push_coercion_finding(
    out: &mut Vec<String>,
    place: &str,
    name: &str,
    collision: Option<(String, String)>,
    potential: Option<String>,
) {
    if let Some((a, b)) = collision {
        out.push(format!(
            "formula trap: {place} uses {name} on a criteria range with observed identifier coercion collision ({a} and {b} coerce identically)"
        ));
    } else if let Some(msg) = potential {
        out.push(msg);
    }
}

fn check_ifs_coercion(
    book: &Book,
    ctx: &CellCtx<'_>,
    name: &str,
    args: &[&str],
    out: &mut Vec<String>,
) {
    for (range_i, crit_i) in ifs_criteria_pairs(name, args.len()) {
        let crit = args[crit_i].trim();
        let collision = || {
            resolve_direct_criteria_areas(book, args[range_i], ctx.f.origin, ctx.at, ctx.sheet)
                .as_deref()
                .and_then(|areas| range_coercion_collision(book, areas))
        };
        if let Some(lit) = unquote_string_literal(crit) {
            if !lit.starts_with('<')
                && !lit.starts_with('>')
                && excel_numeric_key(lit.strip_prefix('=').unwrap_or(&lit)).is_some()
            {
                let potential = format!(
                    "formula trap: {} uses {name} with numeric-looking string criterion {crit}, which Excel coerces to a number (potential identifier coercion risk)",
                    ctx.place
                );
                push_coercion_finding(out, &ctx.place, name, collision(), Some(potential));
            }
        } else if excel_numeric_key(crit).is_some() {
            push_coercion_finding(out, &ctx.place, name, collision(), None);
        } else if is_full_reference(crit) {
            check_ifs_cell_criterion(book, ctx, name, crit, collision, out);
        }
    }
}

fn check_ifs_cell_criterion(
    book: &Book,
    ctx: &CellCtx<'_>,
    name: &str,
    crit: &str,
    collision: impl FnOnce() -> Option<(String, String)>,
    out: &mut Vec<String>,
) {
    let crit_refs = references(crit, ctx.f.origin, ctx.at, Some(ctx.sheet), &book.names);
    if crit_refs.len() != 1
        || crit_refs[0].area.top != crit_refs[0].area.bottom
        || crit_refs[0].area.left != crit_refs[0].area.right
    {
        return;
    }
    let a = crit_refs[0].area;
    if let Some(lbl) = book.grids[a.sheet].labels.get(&(a.top, a.left)) {
        if !lbl.starts_with('<')
            && !lbl.starts_with('>')
            && excel_numeric_key(lbl.strip_prefix('=').unwrap_or(lbl)).is_some()
        {
            let potential = format!(
                "formula trap: {} uses {name} with criterion {crit} holding numeric-looking string \"{lbl}\", which Excel coerces to a number (potential identifier coercion risk)",
                ctx.place
            );
            push_coercion_finding(out, &ctx.place, name, collision(), Some(potential));
        }
    } else if book.grids[a.sheet].numbers.contains_key(&(a.top, a.left)) {
        push_coercion_finding(out, &ctx.place, name, collision(), None);
    }
}

fn formula_traps(book: &Book) -> Vec<String> {
    let mut out = Vec::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for (&at, f) in &grid.formulas {
            let ctx = CellCtx {
                sheet,
                at,
                f,
                place: format!("{}!{}", quoted(&book.names[sheet]), a1(at)),
            };
            for (name, args) in extract_calls(&f.text) {
                for idx in ifs_range_indices(&name, args.len()) {
                    if let Some((inner, _)) = outer_call(args[idx])
                        && CALCULATED_ARRAYS.contains(&inner.as_str())
                    {
                        out.push(format!(
                            "formula trap: {} passes calculated array {inner}() as a range argument to {name}, which requires a cell reference and returns #VALUE!",
                            ctx.place
                        ));
                    }
                }
                check_ifs_coercion(book, &ctx, &name, &args, &mut out);
                if name == "VLOOKUP" && args.len() == 3 {
                    out.push(format!(
                        "formula advisory: {} calls VLOOKUP with 3 arguments (4th match-mode argument omitted, defaulting to approximate match)",
                        ctx.place
                    ));
                }
                if name == "SINGLE"
                    && args.len() == 1
                    && let Some((inner, inner_args)) = outer_call(args[0])
                    && matches!(inner.as_str(), "TAKE" | "DROP")
                    && inner_args
                        .first()
                        .is_some_and(|a| !a.trim().is_empty() && !a.contains("[@"))
                {
                    out.push(format!(
                        "formula advisory: {} wraps {inner}() in implicit intersection SINGLE(), which takes only the top-left cell of the result",
                        ctx.place
                    ));
                }
            }
        }
    }
    out
}

fn data_table_axes(sheet: usize, dt: &DataTable) -> Vec<Area> {
    let mut axes = Vec::new();
    if (dt.dt2d || dt.dtr) && dt.body.top > 1 {
        axes.push(line(
            sheet,
            dt.body.top - 1,
            dt.body.left,
            dt.body.top - 1,
            dt.body.right,
        ));
    }
    if (dt.dt2d || !dt.dtr) && dt.body.left > 1 {
        axes.push(line(
            sheet,
            dt.body.top,
            dt.body.left - 1,
            dt.body.bottom,
            dt.body.left - 1,
        ));
    }
    axes
}

fn data_table_inputs(book: &Book, sheet: usize, dt: &DataTable) -> Vec<Area> {
    [&dt.r1, if dt.dt2d { &dt.r2 } else { &None }]
        .into_iter()
        .flatten()
        .filter_map(|raw| {
            let refs = references(raw, (1, 1), (1, 1), Some(sheet), &book.names);
            if refs.len() == 1 {
                let a = refs[0].area;
                if a.top == a.bottom
                    && a.left == a.right
                    && (1..=MAX_ROW).contains(&a.top)
                    && (1..=MAX_COLUMN).contains(&a.left)
                {
                    return Some(a);
                }
            }
            None
        })
        .collect()
}

/// A2.2: Flag What-If Data Tables whose axis header cells hold formulas
/// referencing `r1` or `r2` (directly or via defined name).
fn data_table_hazards(book: &Book) -> Vec<String> {
    let mut out = Vec::new();
    for (sheet, grid) in book.grids.iter().enumerate() {
        for dt in &grid.data_tables {
            let inputs = data_table_inputs(book, sheet, dt);
            if inputs.is_empty() {
                continue;
            }
            let table_place = book.place(sheet, &dt.body);
            for axis in data_table_axes(sheet, dt) {
                for (&at, f) in grid
                    .formulas
                    .range((axis.top, 0)..=(axis.bottom, MAX_COLUMN))
                    .filter(|&(&at, _)| (axis.left..=axis.right).contains(&at.1))
                {
                    let filtered = strip_position_only_with_trim(
                        &f.text,
                        &book.names,
                        sheet,
                        &book.named,
                        &book.trim_names,
                    );
                    let deps =
                        resolve_expr_areas(book, &filtered, f.origin, at, sheet, &book.named);
                    if let Some(hit) = inputs.iter().find(|inp| deps.iter().any(|d| d.meets(inp))) {
                        out.push(format!(
                            "Potential Data Table input/axis dependency hazard: {}!{} (axis header of Data Table {table_place}) references Data Table input {}",
                            quoted(&book.names[sheet]),
                            a1(at),
                            book.place(hit.sheet, hit)
                        ));
                    }
                }
            }
        }
    }
    out
}

const DEFINED_NAME_ERROR: &str = r"(?i)(?<![\p{L}\p{N}_.])#(?:REF!|NAME\?)";

/// Defined names whose unquoted formula text contains a broken reference or
/// unresolved name token (`#REF!` or `#NAME?`), ignoring string literals
/// `"..."`, apostrophe-quoted sheet names `'...'` and intentional LAMBDA error
/// returns such as `#VALUE!`, `#NUM!` or `#N/A`.
fn broken_defined_names(book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let pat = &*RE_DEFINED_NAME_ERROR;
    let mut out = Vec::new();
    for node in book
        .descendants()
        .filter(|n| n.tag_name().name() == "definedName")
    {
        let Some(text) = node.text() else {
            continue;
        };
        let mut unquoted = String::with_capacity(text.len());
        let mut depth = 0usize;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if depth > 0 || c == '[' {
                match c {
                    '\'' => {
                        chars.next();
                    }
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    _ => {}
                }
                unquoted.push(' ');
            } else if c == '"' || c == '\'' {
                let _ = read_quoted(c, &mut chars);
                unquoted.push(' ');
            } else {
                unquoted.push(c);
            }
        }
        if let Ok(Some(m)) = pat.find(&unquoted) {
            let scope = attr(node, "localSheetId")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| sheets.get(i))
                .map(|s| format!(" (sheet {})", s.name))
                .unwrap_or_default();
            out.push(format!(
                "broken defined name: {}{scope} contains {}",
                attr(node, "name").unwrap_or_default(),
                m.as_str()
            ));
        }
    }
    out
}

/// Every reference-check finding, in names, checks, rows, cycles, traps and
/// Data Table order.
pub(crate) fn findings(parts: &Parts, book: &Document<'_>, sheets: &[Sheet]) -> Vec<String> {
    let model = read_book(parts, book, sheets);
    let mut out = unused_names(parts, book, sheets);
    out.extend(shadowed_names(book, sheets));
    out.extend(broken_defined_names(book, sheets));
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
    out.extend(formula_traps(&model));
    out.extend(data_table_hazards(&model));
    if let Some(calc_pr) = book.descendants().find(|n| n.tag_name().name() == "calcPr") {
        if attr(calc_pr, "iterate").is_some_and(|v| matches!(v, "1" | "true")) {
            out.push(
                "iterative calculation is on, so Excel does not warn of a circular reference"
                    .into(),
            );
        }
        match attr(calc_pr, "calcMode") {
            Some("manual") => {
                out.push("calculation mode is manual, so cached formula values may be stale".into())
            }
            Some("autoNoTable") if model.grids.iter().any(|g| !g.data_tables.is_empty()) => {
                out.push(
                    "calculation mode is automatic except for data tables, so What-If Data Table values may be stale".into(),
                );
            }
            _ => {}
        }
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
            (Cow::Borrowed("SUM( )+A1"), false)
        );
        assert_eq!(
            scrub_parts("SUM(Sales[[#Data],[x '[0]])+A1"),
            (Cow::Borrowed("SUM(Sales )+A1"), false)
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
            assert_eq!(
                scrub_parts(input),
                (Cow::Borrowed(expected), false),
                "{input}"
            );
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
        let mut b = Book {
            names: sheets(),
            grids,
            reads: Vec::new(),
            read_indices: Vec::new(),
            spill_indices: Vec::new(),
            named: HashMap::new(),
            plain_names: HashMap::new(),
            trim_names: BTreeSet::new(),
            tables: Vec::new(),
            dynamic: None,
        };
        b.build_indices();
        b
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

    #[test]
    fn trim_range_references_preserve_bounds_and_skip_literals_and_brackets() {
        let r = |f: &str, at| references(f, (2, 2), at, Some(0), &sheets());
        assert_eq!(r("A1.:.B10", (2, 2))[0].area, line(0, 1, 1, 10, 2));
        assert_eq!(r("$A1:.B$10", (3, 3))[0].area, line(0, 2, 1, 10, 3));
        assert_eq!(r("A$1.:$B10", (3, 3))[0].area, line(0, 1, 2, 11, 2));
        assert_eq!(
            r("'Cash flow'!B2.:.C9", (2, 2))[0].area,
            line(1, 2, 2, 9, 3)
        );
        assert_eq!(r("oz.Dλ!$A$1:.B$2", (2, 2))[0].area, line(2, 1, 1, 2, 2));
        assert_eq!(r("SUM(C.:.C)", (2, 2))[0].area, line(0, 1, 3, MAX_ROW, 3));
        assert_eq!(r("SUM(C:.D)", (2, 2))[0].area, line(0, 1, 3, MAX_ROW, 4));
        assert_eq!(r("SUM(C.:D)", (2, 2))[0].area, line(0, 1, 3, MAX_ROW, 4));
        assert_eq!(
            r("SUM(3.:.4)", (2, 2))[0].area,
            line(0, 3, 1, 4, MAX_COLUMN)
        );
        assert_eq!(r("SUM(3:.4)", (2, 2))[0].area, line(0, 3, 1, 4, MAX_COLUMN));
        assert_eq!(r("SUM(3.:4)", (2, 2))[0].area, line(0, 3, 1, 4, MAX_COLUMN));
        assert_eq!(
            strip_position_only("ROWS(A1.:.B5)+COLUMNS(A.:B)"),
            "ROWS(A1.:.B5)+COLUMNS(A.:B)"
        );
        assert_eq!(strip_position_only("ROWS(A1:B5)+COLUMNS(A:B)"), "0+0");
        for text in [
            "\"A1.:.B2\"",
            "Sales[Cost A1.:.B2]",
            "Sales[[#Data],[x']A1.:.B2]]",
            "1.5:2",
        ] {
            assert!(r(text, (2, 2)).is_empty(), "{text}: {:?}", r(text, (2, 2)));
        }
    }

    #[test]
    fn call_parser_and_numeric_key_handle_edge_cases() {
        assert_eq!(strip_xl_prefix("_xlfn._xlws.FILTER"), "FILTER");
        assert_eq!(strip_xl_prefix("_xlfn.SINGLE"), "SINGLE");
        assert_eq!(
            outer_call("((_xlfn.FILTER(A1:A5, B1:B5>0)))").map(|(n, a)| (n, a.len())),
            Some(("FILTER".into(), 2))
        );
        for non_call in ["A1:A5", "FILTER(", "SUM(1,2)+1", "(A1+B1)", ""] {
            assert!(outer_call(non_call).is_none(), "{non_call}");
        }
        let calls = extract_calls(
            r#"VLOOKUP("a""b", 'O''Brien'!A1:B2, 2, ) + FOO() + SUMIFS(A1:A5, B1:B5, {1,2}) + Sales[A(1)] + UNCLOSED(1, 2"#,
        );
        assert_eq!(calls[0].0, "VLOOKUP");
        assert_eq!(calls[0].1.len(), 4);
        assert_eq!(calls[1].0, "FOO");
        assert!(calls[1].1.is_empty());
        assert_eq!(calls[2].0, "SUMIFS");
        assert_eq!(calls[2].1.len(), 3);
        assert_eq!(calls.len(), 3);

        assert_eq!(excel_numeric_key("0100"), excel_numeric_key("100"));
        assert_eq!(excel_numeric_key("+0100"), excel_numeric_key("1e2"));
        assert_eq!(excel_numeric_key("-0"), excel_numeric_key("0"));
        assert_eq!(
            excel_numeric_key("1234567890123456"),
            excel_numeric_key("1234567890123457")
        );
        for bad in ["", "Ready", "NaN", "inf", "1e999", "--1"] {
            assert!(excel_numeric_key(bad).is_none(), "{bad}");
        }
        assert_eq!(unquote_string_literal(r#""a""b""#), Some(r#"a"b"#.into()));
        assert_eq!(unquote_string_literal(r#""a" & "b""#), None);
        assert_eq!(unquote_string_literal("100"), None);
        assert_eq!(ifs_range_indices("SUMIF", 3), [0, 2]);
        assert!(ifs_range_indices("SUMIF", 0).is_empty());
        assert_eq!(ifs_range_indices("COUNTIF", 2), [0]);
        assert_eq!(ifs_range_indices("COUNTIFS", 4), [0, 2]);
        assert_eq!(ifs_range_indices("SUMIFS", 5), [0, 1, 3]);
        assert!(ifs_range_indices("SUMIFS", 0).is_empty());
        assert!(ifs_range_indices("SUM", 2).is_empty());
        assert_eq!(ifs_criteria_pairs("COUNTIFS", 4), [(0, 1), (2, 3)]);
        assert_eq!(ifs_criteria_pairs("MAXIFS", 5), [(1, 2), (3, 4)]);
        assert!(ifs_criteria_pairs("SUM", 2).is_empty());
    }

    #[test]
    fn plain_cell_ref_and_malformed_area_guard() {
        assert!(is_full_reference("B1"));
        assert!(is_full_reference("Model!$B$1"));
        assert!(is_full_reference("'Profit & Loss'!A1:A2"));
        assert!(is_full_reference("État!C1"));
        assert!(!is_full_reference("A1:A2-1"));
        assert!(!is_full_reference("B1>0"));
        let empty_book = Book {
            names: vec!["Model".into()],
            grids: vec![Grid::default()],
            named: HashMap::new(),
            plain_names: HashMap::new(),
            trim_names: BTreeSet::new(),
            tables: Vec::new(),
            reads: Vec::new(),
            read_indices: Vec::new(),
            spill_indices: Vec::new(),
            dynamic: None,
        };
        assert_eq!(
            range_coercion_collision(
                &empty_book,
                &[Area {
                    sheet: 0,
                    top: 3,
                    bottom: 2,
                    left: 1,
                    right: 1,
                }]
            ),
            None
        );
    }

    #[test]
    fn broken_defined_names_flags_errors_and_ignores_quoted_text() {
        let book_xml = br##"<workbook><definedNames>
            <definedName name="DeadRef">Model!#REF!</definedName>
            <definedName name="LocalErr" localSheetId="0">#NAME?+1</definedName>
            <definedName name="BracketEscape">SUM(Table1['#A],#REF!,Table1['#B])</definedName>
            <definedName name="LambdaGuard">_xlfn.LAMBDA(x,IF(x&lt;0,#VALUE!,x))</definedName>
            <definedName name="SlicerBuiltin">#N/A</definedName>
            <definedName name="QuotedLiteral">"#REF! is ok"</definedName>
            <definedName name="QuotedSheet">'#REF! Sheet'!$A$1</definedName>
            <definedName name="GoodRef">Model!$A$1</definedName>
            <definedName name="EmptyName"></definedName>
        </definedNames></workbook>"##;
        let book = xml_part("xl/workbook.xml", book_xml).unwrap();
        let sheet_list = vec![Sheet {
            name: "Model".into(),
            state: "visible".into(),
            part: Some("xl/worksheets/sheet1.xml".into()),
        }];
        let found = broken_defined_names(&book, &sheet_list);
        assert_eq!(
            found,
            vec![
                "broken defined name: DeadRef contains #REF!",
                "broken defined name: LocalErr (sheet Model) contains #NAME?",
                "broken defined name: BracketEscape contains #REF!",
            ]
        );
    }

    #[test]
    fn calc_mode_manual_and_autonotable_checks() {
        let sheet_list = vec![Sheet {
            name: "Model".into(),
            state: "visible".into(),
            part: Some("xl/worksheets/sheet1.xml".into()),
        }];
        let plain_sheet = br#"<worksheet><sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData></worksheet>"#;
        let dt_sheet = br#"<worksheet><sheetData><row r="2"><c r="B2"><f t="dataTable" ref="B2:C3" dt2D="1" r1="A1" r2="A2"/><v>1</v></c></row></sheetData></worksheet>"#;

        let mut parts_plain = Parts::new();
        parts_plain.insert("xl/worksheets/sheet1.xml".into(), plain_sheet.to_vec());

        let manual_book = xml_part(
            "xl/workbook.xml",
            br#"<workbook><calcPr calcMode="manual"/></workbook>"#,
        )
        .unwrap();
        assert!(
            findings(&parts_plain, &manual_book, &sheet_list)
                .iter()
                .any(|f| f.contains("calculation mode is manual"))
        );

        let auto_no_table_book = xml_part(
            "xl/workbook.xml",
            br#"<workbook><calcPr calcMode="autoNoTable"/></workbook>"#,
        )
        .unwrap();
        assert!(findings(&parts_plain, &auto_no_table_book, &sheet_list).is_empty());

        let mut parts_dt = Parts::new();
        parts_dt.insert("xl/worksheets/sheet1.xml".into(), dt_sheet.to_vec());
        assert!(
            findings(&parts_dt, &auto_no_table_book, &sheet_list)
                .iter()
                .any(|f| f.contains("automatic except for data tables"))
        );
    }

    #[test]
    fn modern_excel_groupby_pivotby_and_regex_references_parse_cleanly() {
        let a = |top, left, bottom, right| Area {
            sheet: 0,
            top,
            left,
            bottom,
            right,
        };
        let r = |f: &str| {
            references(f, (2, 4), (2, 4), Some(0), &sheets())
                .into_iter()
                .map(|x| x.area)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            r("_xlfn.GROUPBY(A2:A10,B2:B10,SUM,3,1)"),
            vec![a(2, 1, 10, 1), a(2, 2, 10, 2)]
        );
        assert_eq!(
            r("_xlfn.PIVOTBY(A2:A10,B2:B10,C2:C10,PERCENTOF)"),
            vec![a(2, 1, 10, 1), a(2, 2, 10, 2), a(2, 3, 10, 3)]
        );
        assert_eq!(r(r#"_xlfn.REGEXTEST(A2,"^B2:C9$")"#), vec![a(2, 1, 2, 1)]);
        assert_eq!(
            r(r#"_xlfn.REGEXREPLACE(A2,"B2","C3")"#),
            vec![a(2, 1, 2, 1)]
        );
    }

    #[test]
    fn fast_paths_and_area_index_cover_wide_queries() {
        assert_eq!(end("$A$1"), Some((Some((1, true)), Some((1, true)))));
        assert_eq!(end("$3"), Some((Some((3, true)), None)));
        assert_eq!(end("1A"), None);
        assert_eq!(end(""), None);
        assert!(could_start_position_only("ROW(A1)"));
        assert!(could_start_position_only("État"));
        assert!(!could_start_position_only("AB"));
        assert!(!could_start_position_only("SUM(A1)"));
        assert_eq!(strip_position_only("A1+B1"), "A1+B1");

        let index = AreaIndex::from_areas([(line(0, 1, 1, 100, 1), 0), (line(0, 5, 1, 5, 1), 1)]);
        assert!(index.any_meeting(&line(0, 50, 1, 50, 1), |i| i == 0));
        assert!(!index.any_meeting(&line(0, 50, 1, 50, 1), |i| i == 99));
        assert!(!index.any_meeting(&line(0, 50, 2, 50, 2), |_| true));
        assert!(index.any_meeting(&line(0, 1, 1, 80, 1), |i| i == 1));
        assert!(!index.any_meeting(&line(0, 200, 1, 250, 1), |_| true));
        assert!(!index.any_meeting(&line(0, 1, 2, 80, 2), |_| true));
        let mut hits = Vec::new();
        index.for_each_meeting(&line(0, 1, 1, 80, 1), |i| hits.push(i));
        hits.sort_unstable();
        assert_eq!(hits, vec![0, 1]);
        let mut miss_hits = Vec::new();
        index.for_each_meeting(&line(0, 1, 2, 80, 2), |i| miss_hits.push(i));
        assert!(miss_hits.is_empty());
        let mut narrow_hits = Vec::new();
        index.for_each_meeting(&line(0, 50, 1, 50, 1), |i| narrow_hits.push(i));
        assert_eq!(narrow_hits, vec![0]);
        let mut narrow_miss = Vec::new();
        index.for_each_meeting(&line(0, 50, 2, 50, 2), |i| narrow_miss.push(i));
        assert!(narrow_miss.is_empty());
    }

    #[test]
    fn plain_keys_and_trim_names_propagate_through_chains() {
        let def = |toks: &[&str], deps: Option<&[&str]>, has_trim| Defined {
            areas: vec![],
            tokens: toks.iter().map(|&t| (None, t.into())).collect(),
            deps: deps.map(|ds| ds.iter().map(|&d| (None, d.into())).collect()),
            has_trim,
        };
        let names = sheets();
        let (t0, t1, t2, t3) = (
            (None, "t0".into()),
            (None, "t1".into()),
            (None, "t2".into()),
            (None, "t3".into()),
        );
        let direct = HashMap::from([
            (
                (None, "d".into()),
                def(&["a", "b"], Some(&["a", "b"]), false),
            ),
            ((None, "a".into()), def(&["c"], Some(&["c"]), false)),
            ((None, "b".into()), def(&["c"], Some(&["c"]), false)),
            ((None, "c".into()), def(&[], None, false)),
            (t0.clone(), def(&["t1", "t2"], None, false)),
            (t1.clone(), def(&["t3"], None, false)),
            (t2.clone(), def(&["t3"], None, false)),
            (t3.clone(), def(&[], None, true)),
        ]);
        assert!(plain_keys(&direct).is_empty());
        let trim = collect_trim_names(&names, &direct);
        assert!(
            trim.contains(&t0) && trim.contains(&t1) && trim.contains(&t2) && trim.contains(&t3)
        );
    }
}
