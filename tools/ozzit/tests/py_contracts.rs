// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Python builtins the port reproduces: reprs, number parsing, paths and dates.
use num_bigint::BigInt;
use ozzit::py::{self, Date, MAX_DATE, PyPath};

#[test]
fn reprs_escape_as_python_does() {
    assert_eq!(
        py::repr_str("\r\u{e0000}\u{10ffff}"),
        r"'\r\U000e0000\U0010ffff'"
    );
    assert_eq!(py::repr_bytes(b"'\\\t\n\r\x00\""), r#"b'\'\\\t\n\r\x00"'"#);
    assert_eq!(py::repr_bytes(b"a'b"), r#"b"a'b""#);
}

#[test]
fn floats_repr_with_the_even_digit_and_python_names() {
    // A power of two whose shortest tie rounds up, as CPython also does here.
    assert_eq!(py::float_repr(2f64.powi(-24)), "5.960464477539063e-08");
    assert_eq!(py::float_repr(f64::NAN), "nan");
    assert_eq!(py::float_repr(f64::INFINITY), "inf");
    assert_eq!(py::float_repr(f64::NEG_INFINITY), "-inf");
}

#[test]
fn ints_over_the_digit_limit_are_refused() {
    let limit = BigInt::from(10).pow(4299);
    assert_eq!(py::int_repr(&limit).unwrap().len(), 4300);
    assert_eq!(
        py::int_repr(&(limit * 10)).unwrap_err(),
        "Exceeds the limit (4300 digits) for integer string conversion; use \
         sys.set_int_max_str_digits() to increase the limit"
    );
}

#[test]
fn numbers_parse_with_prefixes_signs_and_python_messages() {
    assert_eq!(py::parse_int("0X1f", 16).unwrap(), BigInt::from(31));
    assert_eq!(py::parse_int("0o17", 8).unwrap(), BigInt::from(15));
    assert_eq!(
        py::parse_int(&"x".repeat(201), 10).unwrap_err(),
        format!(
            "invalid literal for int() with base 10: '{}'",
            "x".repeat(200)
        )
    );
    assert_eq!(py::parse_float("+1.5"), Ok(1.5));
    assert_eq!(py::parse_float(".5"), Ok(0.5));
    assert_eq!(py::parse_float("-Inf"), Ok(f64::NEG_INFINITY));
    assert_eq!(
        py::parse_float("1e").unwrap_err(),
        "could not convert string to float: '1e'"
    );
}

#[test]
fn every_signed_infinity_and_nan_spelling_parses() {
    for sign in ["", "+", "-"] {
        for word in ["inf", "INF", "Infinity", "iNfInItY", "nan", "NaN"] {
            let value = py::parse_float(&format!(" {sign}{word} ")).unwrap();
            if word.eq_ignore_ascii_case("nan") {
                assert!(value.is_nan(), "{sign}{word}");
            } else {
                assert!(value.is_infinite(), "{sign}{word}");
            }
            assert_eq!(value.is_sign_negative(), sign == "-", "{sign}{word}");
        }
    }
}

#[test]
fn an_anchored_part_replaces_the_path_it_joins() {
    assert_eq!(PyPath::new("a").join("/b"), PyPath::new("/b"));
    #[cfg(not(windows))]
    assert_eq!(PyPath::new("//server/./share").display(), "//server/share");
}

#[test]
fn every_ordinal_round_trips_and_steps_one_day() {
    let mut previous = Date::new(1, 1, 1).unwrap();
    assert_eq!(Date::from_ordinal(1), Some(previous));
    for ordinal in 2..=MAX_DATE.ordinal() {
        let date = Date::from_ordinal(ordinal).unwrap();
        assert_eq!(date.ordinal(), ordinal);
        assert!(
            date > previous
                && Date::new(date.year.into(), date.month.into(), date.day.into()) == Ok(date)
        );
        previous = date;
    }
    assert_eq!(previous, MAX_DATE);
    assert_eq!(Date::from_ordinal(0), None);
    let leap = Date::new(2024, 2, 28).unwrap().add_days(1).unwrap();
    assert_eq!(leap.isoformat(), "2024-02-29");
    assert_eq!(MAX_DATE.add_days(1), None);
    assert_eq!(
        Date::new(2024, 13, 1).unwrap_err(),
        "month must be in 1..12"
    );
}

#[test]
fn iso_dates_refuse_wrong_separators_years_weeks_and_weekdays() {
    for text in [
        "2024-W01x1",
        "2024-01x01",
        "0000-W01-1",
        "2024-W54-1",
        "2024-W01-8",
    ] {
        assert_eq!(Date::fromisoformat(text), None, "{text}");
    }
    assert_eq!(
        Date::fromisoformat("2020-W53-5").map(|d| d.isoformat()),
        Some("2021-01-01".into())
    );
}
