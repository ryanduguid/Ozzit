// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;

fn json(text: &str) -> Json {
    pyjson::loads(text).unwrap()
}

#[test]
fn only_numbers_are_finite() {
    for value in [r#""1""#, "true", "null", "[1]"] {
        assert_eq!(finite(&json(value)), Ok(false), "{value}");
    }
    assert_eq!(finite(&json("1.5")), Ok(true));
    assert_eq!(
        finite(&json(&format!("1{}", "0".repeat(400)))),
        Err("int too large to convert to float".into())
    );
}

#[test]
fn runner_lists_are_compared_as_sets_of_names() {
    let names = RUNNERS
        .iter()
        .rev()
        .map(|name| format!("{name:?}"))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(runner_inventory(&json(&format!("[{names}]"))), Ok(true));
    assert_eq!(runner_inventory(&json(&format!("[{names},1]"))), Ok(false));
    assert_eq!(
        runner_inventory(&json(r#"["a",["b"]]"#)),
        Err("unhashable type: 'list'".into())
    );
}

#[test]
fn spill_grids_need_a_positive_shape_and_one_finite_number_per_cell() {
    for (grid, expected) in [
        (r#"{"rows":1,"columns":2,"values":[1,2.5]}"#, Ok(())),
        (
            r#"{"rows":0,"columns":2,"values":[]}"#,
            Err("invalid installation spill shape"),
        ),
        (
            r#"{"rows":1,"columns":2,"values":"1,2"}"#,
            Err("invalid installation spill values"),
        ),
        (
            r#"{"rows":1,"columns":2,"values":[1]}"#,
            Err("invalid installation spill values"),
        ),
        (
            r#"{"rows":1,"columns":2,"values":[1,"2"]}"#,
            Err("invalid installation spill values"),
        ),
    ] {
        assert_eq!(
            check_grid(&json(grid)),
            expected.map_err(String::from),
            "{grid}"
        );
    }
}

/// Inputs found by search that reach `math.fsum`'s zero-remainder step and
/// its half-way rounding correction; the results are Python's `math.fsum`.
#[test]
fn three_term_sums_round_as_python_fsum() {
    let p = |e| 2f64.powi(e);
    assert_eq!(
        fsum3([-1.5 * p(-30), 1.5 * p(26), -1.5 * p(26)]),
        -1.5 * p(-30)
    );
    let rounded = fsum3([1.5 * p(58), -1.5 * p(-53), 1.5 * p(6)]);
    assert_eq!(rounded, f64::from_bits((1.5 * p(58)).to_bits() + 1));
    assert_ne!(rounded, 1.5 * p(58) + -1.5 * p(-53) + 1.5 * p(6));
}

#[test]
fn an_integer_difference_beyond_float_range_fails_as_python_does() {
    let defined = CASES.iter().find(|c| c.count == 1).unwrap();
    let big = format!("1{}", "0".repeat(308));
    let case = json(&format!(
        r#"{{"agrees":true,"max_abs_diff":0.0,"tolerance":{:?},"note":null,"ozzit":{big},"pyxirr":-{big}}}"#,
        defined.tolerance
    ));
    assert_eq!(
        check_tolerance(&case, defined),
        Err("int too large to convert to float".into())
    );
}

/// The parsed paths, or the refusal's exit code and its text.
fn parsed(args: &[&str]) -> std::result::Result<Paths, (u8, String)> {
    let args = args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    parse_options(&args)
        .map_err(|output| (output.code, [output.out, output.err].concat().join("\n")))
}

#[test]
fn options_parse_as_python_argparse_does() {
    let path = |p: &str| Some(py::PyPath::new(p).fs());
    assert_eq!(
        parsed(&["--work=a.xlsx", "--destination", "b.xlsx"]),
        Ok((path("a.xlsx"), path("b.xlsx")))
    );
    assert_eq!(parsed(&["--dest=-"]), Ok((None, path("-"))));
    let error = |message: &str| {
        Err((
            2,
            format!("{USAGE}\nozzit verify_native_evidence: error: {message}"),
        ))
    };
    assert_eq!(
        parsed(&["--workbook"]),
        error("argument --workbook: expected one argument")
    );
    assert_eq!(
        parsed(&["--workbook", "--destination"]),
        error("argument --workbook: expected one argument")
    );
    assert_eq!(
        parsed(&["--=x"]),
        error("ambiguous option: --=x could match --help, --workbook, --destination")
    );
    assert_eq!(
        parsed(&["stray", "--workbook", "a", "--", "--help"]),
        error("unrecognized arguments: stray -- --help")
    );
    let (code, help) = parsed(&["--help"]).unwrap_err();
    assert_eq!(code, 0);
    assert!(help.contains("Check the retained v3.4.2 native evidence"));
}
