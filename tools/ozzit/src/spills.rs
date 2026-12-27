// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Compare the predictable help tables with saved cells; never recalculate or write caches.
use crate::{archive::*, common::*, formula, py};
use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};
use std::collections::BTreeMap;

const ANCHOR: &str = r#"<c r="([A-Z]+)(\d+)"([^>]*)><f\b(?=[^>]*\st="array")(?=[^>]*\sref="([A-Z]+\d+:[A-Z]+\d+)")([^>]*)>(oz\.[A-Za-z0-9_]+λ(?:DV)?)\(\)</f>(?:<v(?:/>|>[^<]*</v>))?</c>"#;
const CELL: &str = r#"(?s)<c r="([A-Z]+)(\d+)"([^>]*?)(?:/>|>(.*?)</c>)"#;

pub fn literal_text(code: &str) -> String {
    formula::split_literals(code)
        .into_iter()
        .filter(|(lit, _)| *lit)
        .map(|(_, s)| py::inner(s).replace("\"\"", "\""))
        .collect()
}
pub fn trim(text: &str) -> String {
    sub(" {2,}", text, " ").trim_matches(' ').to_owned()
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
    .map(|m| Ok((m[1].clone(), unescape(&m[2])?)))
    .collect()
}
fn column_index(letters: &str) -> BigInt {
    letters
        .bytes()
        .fold(BigInt::zero(), |n, c| n * 26 + u32::from(c) - 64)
}

struct CachedCell {
    order: usize,
    row: BigInt,
    column: BigInt,
    body: String,
}

struct SheetCells {
    cells: Vec<CachedCell>,
    row_error: Option<String>,
}

// A bad row ends the scan, but an earlier value in the requested range can fail first.
fn sheet_cells(sheet: &str) -> SheetCells {
    let mut cells = Vec::new();
    let mut row_error = None;
    for (order, mut cell) in captures(CELL, sheet).into_iter().enumerate() {
        let row = match py::parse_int(&cell[2], 10) {
            Ok(row) => row,
            Err(error) => {
                row_error = Some(error);
                break;
            }
        };
        cells.push(CachedCell {
            order,
            row,
            column: column_index(&cell[1]),
            body: std::mem::take(&mut cell[4]),
        });
    }
    cells.sort_unstable_by(|a, b| a.row.cmp(&b.row));
    SheetCells { cells, row_error }
}

fn cached_values(
    sheet: &SheetCells,
    top: &BigInt,
    left: &BigInt,
    rows: &BigInt,
    cols: &BigInt,
) -> Result<BTreeMap<(BigInt, BigInt), String>> {
    let mut cells = BTreeMap::new();
    let start = sheet.cells.partition_point(|cell| &cell.row < top);
    let bottom = top + rows;
    let right = left + cols;
    let mut selected: Vec<_> = sheet.cells[start..]
        .iter()
        .take_while(|cell| cell.row < bottom)
        .filter(|cell| left <= &cell.column && cell.column < right)
        .collect();
    // Preserve error precedence and last-value wins for duplicate coordinates.
    selected.sort_unstable_by_key(|cell| cell.order);
    for cell in selected {
        let value = captures(r"(?s)<v>(.*?)</v>", &cell.body);
        cells.insert(
            (cell.row.clone(), cell.column.clone()),
            match value.first() {
                Some(m) => unescape(&m[1])?,
                None => String::new(),
            },
        );
    }
    if let Some(error) = &sheet.row_error {
        return Err(error.clone());
    }
    Ok(cells)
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
        .filter(|n| matches(r"^xl/worksheets/sheet\d+\.xml$", n))
        .collect::<Vec<_>>();
    sheets.sort();
    for part in sheets {
        let sheet = text(parts, part)?;
        let mut indexed = None;
        for anchor in captures(ANCHOR, &sheet) {
            anchors += 1;
            let left = column_index(&anchor[1]);
            let top = py::parse_int(&anchor[2], 10)?;
            let last = anchor[4].split(':').nth(1).expect("matched range");
            let rows = py::parse_int(&sub("[A-Z]", last, ""), 10)? - &top + 1;
            let cols = column_index(&sub(r"\d", last, "")) - &left + 1;
            let name = &anchor[6];
            let body = names
                .get(name)
                .ok_or_else(|| format!("{part}: {name} is not a defined name"))?;
            if !anchor[0].contains("<v") || anchor[0].contains("<v/>") {
                stale.push(format!("{part}: the {name} help has no cached value at its anchor; Excel has not recalculated and saved this sheet"));
                continue;
            }
            let table = help_table(body, name)?;
            let cells = indexed.get_or_insert_with(|| sheet_cells(&sheet));
            // Compare sparse cached cells only over a matching help shape. This
            // retains every cell's validation without allocating a corrupt range.
            let cached = cached_values(cells, &top, &left, &rows, &cols)?;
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
    }

    #[test]
    fn index_preserves_sparse_ranges_and_duplicate_cells() {
        let xml = format!(
            r#"<c r="A3"><v>&#{};</v></c><c r="B2"/><c r="A1"><v>x</v></c><c r="A1"><v>a &amp; b</v></c>"#,
            "1".repeat(4301)
        );
        let cells = sheet_cells(&xml);
        let range = |top, left, rows, cols| {
            cached_values(
                &cells,
                &BigInt::from(top),
                &BigInt::from(left),
                &BigInt::from(rows),
                &BigInt::from(cols),
            )
        };
        let cached = range(1, 1, 2, 2).unwrap();
        assert_eq!(cached.len(), 2);
        assert_eq!(cached[&(1.into(), 1.into())], "a & b");
        assert_eq!(cached[&(2.into(), 2.into())], "");
        assert!(range(1, 2, 3, 1).is_ok());
        assert!(range(2, 1, 0, 2).unwrap().is_empty());
        assert!(range(3, 1, 1, 1).is_err());
    }

    #[test]
    fn the_first_bad_cell_in_document_order_sets_the_error() {
        let xml = format!(
            r#"<c r="A2"><v>&#{};</v></c><c r="A1"><v>&#{};</v></c><c r="A{}"/>"#,
            "1".repeat(4301),
            "2".repeat(4302),
            "3".repeat(4303)
        );
        let cells = sheet_cells(&xml);
        let error = |left, rows| {
            cached_values(
                &cells,
                &1.into(),
                &BigInt::from(left),
                &BigInt::from(rows),
                &1.into(),
            )
            .unwrap_err()
        };
        assert_eq!(error(1, 2), py::int_digits_error(4301));
        assert_eq!(error(1, 1), py::int_digits_error(4302));
        assert_eq!(error(2, 2), py::int_digits_error(4303));
    }

    #[test]
    fn two_anchors_on_one_sheet_use_their_own_ranges() {
        let two = Parts::from([
            (BOOK.into(), r#"<workbook><definedNames><definedName name="oz.Aλ">_xlfn.LAMBDA(TEXTSPLIT("a → b","→","¶"))</definedName></definedNames></workbook>"#.as_bytes().to_vec()),
            ("xl/worksheets/sheet1.xml".into(), r#"<worksheet><sheetData><row r="1"><c r="A1"><f t="array" ref="A1:B1">oz.Aλ()</f><v>a</v></c><c r="B1"><v>b</v></c></row><row r="2"><c r="A2"><f t="array" ref="A2:B2">oz.Aλ()</f><v>a</v></c><c r="B2"><v>b</v></c></row></sheetData></worksheet>"#.as_bytes().to_vec()),
        ]);
        assert_eq!(check(&two).unwrap(), (vec![], 2));
    }
}
