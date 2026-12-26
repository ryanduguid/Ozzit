// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Compare the predictable help tables with saved cells; never recalculate or write caches.
use crate::{archive::*, common::*, formula, py};
use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};
use std::collections::BTreeMap;

pub fn literal_text(code: &str) -> String {
    formula::split_literals(code)
        .into_iter()
        .filter(|(lit, _)| *lit)
        .map(|(_, s)| py::inner(s).replace("\"\"", "\""))
        .collect()
}
pub fn trim(text: &str) -> String {
    let trimmed = text.trim_matches(' ');
    let mut out = String::with_capacity(trimmed.len());
    let mut space = false;
    for ch in trimmed.chars() {
        if ch == ' ' {
            if !space {
                out.push(' ');
                space = true;
            }
        } else {
            out.push(ch);
            space = false;
        }
    }
    out
}
pub fn help_table(stored: &str, name: &str) -> Result<Vec<Vec<String>>> {
    let at = stored
        .find("TEXTSPLIT(")
        .ok_or_else(|| format!("{name}: the definition has no TEXTSPLIT help"))?;
    let args = formula::arguments(stored, at + "TEXTSPLIT(".len());
    if args.len() < 3 || literal_text(&args[1]) != "→" || literal_text(&args[2]) != "¶" {
        return Err(format!("{name}: the help is not split on → and ¶"));
    }
    literal_text(&args[0])
        .split('¶')
        .map(|raw| {
            let cells = raw.split('→').collect::<Vec<_>>();
            if cells.len() != 2 {
                return Err(format!(
                    "{name}: a help row has {} arrows, so Excel would pad it with #N/A: {}",
                    cells.len() - 1,
                    py::repr_str(prefix(raw, 60))
                ));
            }
            Ok(cells.into_iter().map(trim).collect())
        })
        .collect()
}
pub fn defined_names(book: &str) -> Result<BTreeMap<String, String>> {
    captures(
        r#"(?s)<definedName name="(oz\.[^"]+)"[^>]*>(.*?)</definedName>"#,
        book,
    )
    .into_iter()
    .map(|m| Ok((m[1].clone(), unescape_if_needed(&m[2])?)))
    .collect()
}
fn unescape_if_needed(raw: &str) -> Result<String> {
    if raw.contains('&') {
        unescape(raw)
    } else {
        Ok(raw.to_owned())
    }
}
fn column_index(letters: &str) -> BigInt {
    if letters.len() <= 12 {
        let n = letters
            .bytes()
            .fold(0u64, |acc, c| acc * 26 + u64::from(c) - 64);
        BigInt::from(n)
    } else {
        letters
            .bytes()
            .fold(BigInt::zero(), |n, c| n * 26 + u32::from(c) - 64)
    }
}
fn parse_row_int(digits: &str) -> Result<BigInt> {
    if digits.len() <= 19
        && digits.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = digits.parse::<u64>()
    {
        return Ok(BigInt::from(n));
    }
    py::parse_int(digits, 10)
}
fn is_decimal_char(c: char) -> bool {
    c.is_ascii_digit() || (!c.is_ascii() && py::decimal_value(c).is_some())
}
fn is_sheet_part(name: &str) -> bool {
    name.strip_prefix("xl/worksheets/sheet")
        .and_then(|s| s.strip_suffix(".xml"))
        .is_some_and(|digits| !digits.is_empty() && digits.chars().all(is_decimal_char))
}
/// Split `<A-Z+><\d+>` starting at `s`, returning `(col, row, bytes_consumed)`.
fn parse_cell_ref(s: &str) -> Option<(&str, &str, usize)> {
    let col_end = s
        .bytes()
        .position(|b| !b.is_ascii_uppercase())
        .unwrap_or(s.len());
    if col_end == 0 {
        return None;
    }
    let rest = &s[col_end..];
    let row_len = rest
        .char_indices()
        .find(|&(_, c)| !is_decimal_char(c))
        .map_or(rest.len(), |(i, _)| i);
    if row_len == 0 {
        return None;
    }
    Some((&s[..col_end], &rest[..row_len], col_end + row_len))
}
fn parse_exact_range_end(range: &str) -> Option<(&str, &str)> {
    let (_, _, first_len) = parse_cell_ref(range)?;
    let colon = range.get(first_len..)?;
    let second = colon.strip_prefix(':')?;
    let (end_col, end_row, second_len) = parse_cell_ref(second)?;
    (second_len == second.len()).then_some((end_col, end_row))
}
fn find_ws_attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(rel) = attrs[from..].find(key) {
        let at = from + rel;
        let preceded_by_space = attrs[..at].chars().next_back().is_some_and(py::is_space);
        if preceded_by_space {
            let val_start = at + key.len();
            if let Some(end) = attrs[val_start..].find('"') {
                return Some(&attrs[val_start..val_start + end]);
            }
            return None;
        }
        from = at + key.len();
    }
    None
}
fn is_help_lambda_call(body: &str) -> Option<&str> {
    let stem = body.strip_suffix("()")?;
    let after_prefix = stem.strip_prefix("oz.")?;
    let ident = after_prefix
        .strip_suffix("λDV")
        .or_else(|| after_prefix.strip_suffix('λ'))?;
    (!ident.is_empty()
        && ident
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    .then_some(stem)
}
struct Anchor<'a> {
    col: &'a str,
    row: &'a str,
    end_col: &'a str,
    end_row: &'a str,
    name: &'a str,
    has_v: bool,
}
fn parse_anchor_at(sheet: &str, start: usize) -> Option<(Anchor<'_>, usize)> {
    let ref_start = start + r#"<c r=""#.len();
    let (col, row, ref_len) = parse_cell_ref(&sheet[ref_start..])?;
    let after_ref = ref_start + ref_len;
    let after_quote = sheet.get(after_ref..)?.strip_prefix('"')?;
    let c_close = after_quote.find('>')?;
    let f_start = after_ref + 1 + c_close + 1;
    let after_f = sheet.get(f_start..)?.strip_prefix("<f")?;
    if after_f.chars().next().is_some_and(py::is_word) {
        return None;
    }
    let f_close = after_f.find('>')?;
    let f_attrs = &after_f[..f_close];
    if find_ws_attr(f_attrs, r#"t=""#) != Some("array") {
        return None;
    }
    let (end_col, end_row) = parse_exact_range_end(find_ws_attr(f_attrs, r#"ref=""#)?)?;
    let body_start = f_start + 2 + f_close + 1;
    let body_len = sheet[body_start..].find("</f>")?;
    let name = is_help_lambda_call(&sheet[body_start..body_start + body_len])?;
    let tail_start = body_start + body_len + 4;
    let tail = &sheet[tail_start..];
    let end = if let Some(rest) = tail.strip_prefix("</c>") {
        tail_start + (tail.len() - rest.len())
    } else if tail.starts_with("<v/></c>") {
        tail_start + "<v/></c>".len()
    } else {
        let v_body = tail.strip_prefix("<v>")?;
        let v_len = v_body.find("</v></c>")?;
        if v_body[..v_len].contains('<') {
            return None;
        }
        tail_start + 3 + v_len + "</v></c>".len()
    };
    let raw = &sheet[start..end];
    let has_v = raw.contains("<v") && !raw.contains("<v/>");
    Some((
        Anchor {
            col,
            row,
            end_col,
            end_row,
            name,
            has_v,
        },
        end,
    ))
}
fn scan_anchors(sheet: &str) -> Vec<Anchor<'_>> {
    let mut anchors = Vec::new();
    let mut pos = 0;
    while let Some(rel) = sheet[pos..].find(r#"<c r=""#) {
        let start = pos + rel;
        if let Some((anchor, end)) = parse_anchor_at(sheet, start) {
            anchors.push(anchor);
            pos = end;
        } else {
            pos = start + r#"<c r=""#.len();
        }
    }
    anchors
}
fn first_v_raw(inner: &str) -> Option<&str> {
    let start = inner.find("<v>")? + 3;
    let end = inner[start..].find("</v>")?;
    Some(&inner[start..start + end])
}
/// Parse every cell in `sheet` once into `(row, column) -> Option<raw <v> text>`.
fn scan_sheet_cells(sheet: &str) -> Result<BTreeMap<(BigInt, BigInt), Option<&str>>> {
    let mut cells = BTreeMap::new();
    let mut pos = 0;
    while let Some(rel) = sheet[pos..].find(r#"<c r=""#) {
        let start = pos + rel;
        let ref_start = start + r#"<c r=""#.len();
        let Some((col, row, ref_len)) = parse_cell_ref(&sheet[ref_start..]) else {
            pos = ref_start;
            continue;
        };
        let after_ref = ref_start + ref_len;
        if !sheet[after_ref..].starts_with('"') {
            pos = after_ref;
            continue;
        }
        let attr_start = after_ref + 1;
        let Some(gt_rel) = sheet[attr_start..].find('>') else {
            break;
        };
        let gt = attr_start + gt_rel;
        let raw_v = if gt > attr_start && sheet.as_bytes()[gt - 1] == b'/' {
            pos = gt + 1;
            None
        } else {
            let inner_start = gt + 1;
            let Some(close_rel) = sheet[inner_start..].find("</c>") else {
                break;
            };
            let inner = &sheet[inner_start..inner_start + close_rel];
            pos = inner_start + close_rel + 4;
            first_v_raw(inner)
        };
        cells.insert((parse_row_int(row)?, column_index(col)), raw_v);
    }
    Ok(cells)
}
fn cached_values_in_range(
    sheet_cells: &BTreeMap<(BigInt, BigInt), Option<&str>>,
    top: &BigInt,
    left: &BigInt,
    rows: &BigInt,
    cols: &BigInt,
) -> Result<BTreeMap<(BigInt, BigInt), String>> {
    let mut out = BTreeMap::new();
    if rows <= &BigInt::zero() || cols <= &BigInt::zero() {
        return Ok(out);
    }
    let row_end = top + rows;
    let col_end = left + cols;
    let lower = (top.clone(), BigInt::zero());
    let upper = (row_end, BigInt::zero());
    for ((row, column), raw_v) in sheet_cells.range(lower..upper) {
        if left <= column && column < &col_end {
            let text = match raw_v {
                Some(raw) => unescape_if_needed(raw)?,
                None => String::new(),
            };
            out.insert((row.clone(), column.clone()), text);
        }
    }
    Ok(out)
}
fn letters(mut number: BigInt) -> String {
    let mut chars = Vec::new();
    while number > BigInt::zero() {
        number -= 1;
        chars.push(char::from(
            65 + (&number % BigInt::from(26))
                .to_u8()
                .expect("column remainder"),
        ));
        number /= 26;
    }
    chars.into_iter().rev().collect()
}

/// Why the cached spill differs from the help table, or `None` when it matches.
fn stale_detail(
    table: &[Vec<String>],
    cached: &BTreeMap<(BigInt, BigInt), String>,
    top: &BigInt,
    left: &BigInt,
    rows: &BigInt,
    cols: &BigInt,
) -> Result<Option<String>> {
    if *rows == BigInt::from(table.len()) && *cols == BigInt::from(table[0].len()) {
        let first = table.iter().enumerate().find_map(|(r, row)| {
            row.iter().enumerate().find_map(|(c, value)| {
                let key = (top + r, left + c);
                (cached.get(&key).map_or("", String::as_str) != value).then_some((r, c))
            })
        });
        let Some((row, col)) = first else {
            return Ok(None);
        };
        return Ok(Some(format!(
            "first difference at {}{}",
            letters(left + col),
            py::int_repr(&(top + row))?
        )));
    }
    let mut detail = format!(
        "{} cached rows against {} in the definition",
        py::int_repr(rows)?,
        table.len()
    );
    if *cols != BigInt::from(table[0].len()) {
        detail.push_str(&format!(
            ", {} cached columns against {}",
            py::int_repr(cols)?,
            table[0].len()
        ));
    }
    Ok(Some(detail))
}

pub fn check(parts: &Parts) -> Result<(Vec<String>, usize)> {
    let names = defined_names(&decode(parts.get(BOOK).ok_or_else(|| py::repr_str(BOOK))?)?)?;
    let mut stale = Vec::new();
    let mut anchors = 0;
    let mut sheets = parts
        .keys()
        .filter(|n| is_sheet_part(n))
        .collect::<Vec<_>>();
    sheets.sort();
    for part in sheets {
        let sheet = text(parts, part)?;
        let found = scan_anchors(&sheet);
        if found.is_empty() {
            continue;
        }
        let mut sheet_cells = None;
        for anchor in found {
            anchors += 1;
            let left = column_index(anchor.col);
            let top = parse_row_int(anchor.row)?;
            let rows = parse_row_int(anchor.end_row)? - &top + 1;
            let cols = column_index(anchor.end_col) - &left + 1;
            let name = anchor.name;
            let body = names
                .get(name)
                .ok_or_else(|| format!("{part}: {name} is not a defined name"))?;
            if !anchor.has_v {
                stale.push(format!("{part}: the {name} help has no cached value at its anchor; Excel has not recalculated and saved this sheet"));
                continue;
            }
            let table = help_table(body, name)?;
            let cells = match &sheet_cells {
                Some(cells) => cells,
                None => sheet_cells.insert(scan_sheet_cells(&sheet)?),
            };
            // Compare sparse cached cells only over a matching help shape. This
            // retains every cell's validation without allocating a corrupt range.
            let cached = cached_values_in_range(cells, &top, &left, &rows, &cols)?;
            let Some(detail) = stale_detail(&table, &cached, &top, &left, &rows, &cols)? else {
                continue;
            };
            stale.push(format!("{part}: the {name} help is stale, {detail}"));
        }
    }
    Ok((stale, anchors))
}
pub fn verify(args: &[String]) -> Output {
    if args.len() > 1 {
        return Output::stderr("FAIL: usage: ozzit verify_help_spills [workbook]");
    }
    let path = py::PyPath::new(args.first().map_or("ozzit.xlsx", String::as_str)).fs();
    let workbook = path.as_path();
    if !workbook.is_file() {
        return Output::stderr(format!("FAIL: no such workbook: {}", display(workbook)));
    }
    let (stale, anchors) = match read_parts(workbook).and_then(|p| check(&p)) {
        Ok(result) => result,
        Err(e) => return Output::stderr(format!("FAIL: {e}")),
    };
    if anchors == 0 {
        return Output::stderr(format!(
            "FAIL: no help anchor found in {}, so no cached help was checked",
            display(workbook)
        ));
    }
    if stale.is_empty() {
        Output::ok(vec![format!(
            "OK: every cached help in {} matches its definition, {anchors} anchors",
            display(workbook)
        )])
    } else {
        Output {
            code: 1,
            err: vec![format!(
                "FAIL: {} of {anchors} cached helps in {} no longer match their definitions; run ozzit refresh_cache in Excel, then ozzit sanitise_workbook, and ozzit verify_cache proves the result",
                stale.len(),
                display(workbook)
            )],
            out: stale,
        }
    }
}

#[cfg(test)]
mod help_spills_contract_tests {
    use super::*;

    #[test]
    fn the_original_a1_columns_are_one_based() {
        for (letters, number) in [("A", 1), ("Z", 26), ("AA", 27), ("ZZ", 702)] {
            assert_eq!(column_index(letters), BigInt::from(number));
        }
        assert_eq!(
            column_index("ZZZZZZZZZZZZZ"),
            BigInt::from(26u64) * (BigInt::from(26u64).pow(13) - 1) / 25
        );
    }

    #[test]
    fn scanner_helpers_handle_boundaries_and_unicode() {
        assert_eq!(trim("  hello   world  "), "hello world");
        assert_eq!(parse_row_int("123").unwrap(), BigInt::from(123));
        assert_eq!(
            parse_row_int("123456789012345678901").unwrap(),
            py::parse_int("123456789012345678901", 10).unwrap()
        );
        assert!(is_decimal_char('٤'));
        assert!(is_sheet_part("xl/worksheets/sheet1.xml"));
        assert!(!is_sheet_part("xl/worksheets/sheet.xml"));
        assert_eq!(parse_cell_ref("12"), None);
        assert_eq!(parse_cell_ref("AB"), None);
        assert_eq!(parse_exact_range_end("A1:B2"), Some(("B", "2")));
        assert_eq!(parse_exact_range_end("A1:B2x"), None);
        assert_eq!(
            find_ws_attr(r#" xt="no" t="array""#, r#"t=""#),
            Some("array")
        );
        assert_eq!(find_ws_attr(r#" t="unclosed"#, r#"t=""#), None);
        assert_eq!(is_help_lambda_call("oz.FooλDV()"), Some("oz.FooλDV"));
        assert_eq!(is_help_lambda_call("oz.()"), None);
    }

    #[test]
    fn scanner_handles_malformed_markup_and_sparse_ranges() {
        let xml = concat!(
            r#"<c r="12"><f t="array" ref="A1:B1">oz.Aλ()</f></c>"#,
            r#"<c r="A1"><ffoo t="array" ref="A1:B1">oz.Aλ()</ffoo></c>"#,
            r#"<c r="A2"><f ref="A2:B2">oz.Aλ()</f></c>"#,
            r#"<c r="A3"><f t="array" ref="A3:B3">oz.Aλ()</f><v>a<b</v></c>"#,
            r#"<c r="A4"><f t="array" ref="A4:B4">oz.Aλ()</f><x/></c>"#,
            r#"<c r="A5"><f t="array" ref="A5:B5">oz.Aλ()</f></c>"#,
            r#"<c r="A6"><f t="array" ref="A6:B6">oz.Aλ()</f><v/></c>"#,
            r#"<c r="A7"><f t="array" ref="A7:B7">oz.Aλ()</f><v>ok &amp; 1</v></c>"#,
            r#"<c r="A8" s="1"/><c r="A9x"><v>1</v></c><c r="123"><v>1</v></c>"#,
            r#"<c r="B1"><v>plain</v></c><c r="B2"/><c r="B3"><f>1</f></c><c r="B4"><v>unclosed"#,
        );
        let anchors = scan_anchors(xml);
        assert_eq!(anchors.len(), 3);
        assert!(!anchors[0].has_v && !anchors[1].has_v && anchors[2].has_v);
        let cells = scan_sheet_cells(xml).unwrap();
        assert_eq!(cells[&(BigInt::from(8), BigInt::from(1))], None);
        assert_eq!(
            cells[&(BigInt::from(7), BigInt::from(1))],
            Some("ok &amp; 1")
        );
        let (one, zero) = (BigInt::from(1), BigInt::zero());
        assert!(
            cached_values_in_range(&cells, &one, &one, &zero, &one)
                .unwrap()
                .is_empty()
        );
        let range =
            cached_values_in_range(&cells, &one, &BigInt::from(2), &BigInt::from(4), &one).unwrap();
        assert_eq!(range[&(one.clone(), BigInt::from(2))], "plain");
        assert_eq!(range[&(BigInt::from(2), BigInt::from(2))], "");
        assert!(scan_sheet_cells(r#"<c r="A1""#).unwrap().is_empty());
        let parts = Parts::from([
            (BOOK.into(), r#"<workbook><definedNames><definedName name="oz.Aλ">_xlfn.LAMBDA(TEXTSPLIT("a → b","→","¶"))</definedName></definedNames></workbook>"#.as_bytes().to_vec()),
            ("xl/worksheets/sheet1.xml".into(), br#"<worksheet><sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData></worksheet>"#.to_vec()),
        ]);
        assert_eq!(check(&parts).unwrap(), (vec![], 0));
        let two = Parts::from([
            (BOOK.into(), r#"<workbook><definedNames><definedName name="oz.Aλ">_xlfn.LAMBDA(TEXTSPLIT("a → b","→","¶"))</definedName></definedNames></workbook>"#.as_bytes().to_vec()),
            ("xl/worksheets/sheet1.xml".into(), r#"<worksheet><sheetData><row r="1"><c r="A1"><f t="array" ref="A1:B1">oz.Aλ()</f><v>a</v></c><c r="B1"><v>b</v></c></row><row r="2"><c r="A2"><f t="array" ref="A2:B2">oz.Aλ()</f><v>a</v></c><c r="B2"><v>b</v></c></row></sheetData></worksheet>"#.as_bytes().to_vec()),
        ]);
        assert_eq!(check(&two).unwrap(), (vec![], 2));
    }
}
