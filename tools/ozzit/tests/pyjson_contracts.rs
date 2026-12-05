// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! JSON values read, rendered and written as Python's `json` module and builtins do.
use num_bigint::BigInt;
use ozzit::pyjson::{self, Json};

fn err(text: &str) -> String {
    pyjson::loads(text).unwrap_err().0
}

#[test]
fn values_report_python_types_reprs_and_truthiness() {
    let value = pyjson::loads(r#"{"a": [null, true, false, 1, 1.5, "x'y"], "b": {}}"#).unwrap();
    assert_eq!(
        value.repr(),
        r#"{'a': [None, True, False, 1, 1.5, "x'y"], 'b': {}}"#
    );
    assert_eq!(Json::str_obj("s").type_name(), "str");
    let mut list = Json::Array(vec![]);
    assert_eq!(list.get("a"), None);
    assert_eq!(list.get_mut("a"), None);
    for (value, truthy) in [
        (Json::Null, false),
        (Json::Bool(true), true),
        (Json::Bool(false), false),
        (Json::Int(BigInt::from(0)), false),
        (Json::Int(BigInt::from(-2)), true),
        (Json::Float(0.0), false),
        (Json::Float(0.5), true),
        (Json::str_obj(""), false),
        (Json::str_obj("x"), true),
        (Json::Array(vec![]), false),
        (Json::Array(vec![Json::Null]), true),
        (Json::Object(vec![]), false),
        (Json::Object(vec![("k".into(), Json::Null)]), true),
    ] {
        assert_eq!(value.truthy(), truthy, "{value:?}");
    }
}

#[test]
fn literals_exponents_and_escapes_read_as_python_reads_them() {
    assert_eq!(
        pyjson::loads("-Infinity").unwrap(),
        Json::Float(f64::NEG_INFINITY)
    );
    assert_eq!(pyjson::loads("1e+2").unwrap(), Json::Float(100.0));
    assert_eq!(pyjson::loads("1e2").unwrap(), Json::Float(100.0));
    assert_eq!(
        pyjson::loads("[1E-2]").unwrap(),
        Json::Array(vec![Json::Float(0.01)])
    );
    assert_eq!(
        pyjson::loads(r#""\\\/\b\f\n\r""#).unwrap(),
        Json::str_obj("\\/\x08\x0c\n\r")
    );
    assert_eq!(
        pyjson::loads(r#""\ud83d\ude00""#).unwrap(),
        Json::str_obj("\u{1f600}")
    );
    assert_eq!(
        pyjson::loads(r#"{"a": 1, "a": 2, "b": [3, {"c": 4}]}"#).unwrap(),
        pyjson::loads(r#"{"a": 2, "b": [3, {"c": 4}]}"#).unwrap()
    );
}

#[test]
fn refusals_name_the_line_column_and_escape() {
    assert_eq!(
        err("[\n1 2]"),
        "Expecting ',' delimiter: line 2 column 3 (char 4)"
    );
    assert_eq!(
        err(r#""\u12G4""#),
        "Invalid \\uXXXX escape: line 1 column 3 (char 2)"
    );
    assert_eq!(
        err(r#""\ud83d\uZZZZ""#),
        "Invalid \\uXXXX escape: line 1 column 9 (char 8)"
    );
    // Python keeps a lone surrogate; the port refuses it at the escape.
    assert_eq!(
        err(r#""\ud83d\u0041""#),
        "Unpaired surrogate in \\uXXXX escape: line 1 column 2 (char 1)"
    );
}

#[test]
fn control_characters_and_infinities_are_written_as_python_writes_them() {
    let value = Json::Array(vec![
        Json::str_obj("\\\n\r\t\x08\x0c"),
        Json::Float(f64::INFINITY),
        Json::Float(f64::NEG_INFINITY),
    ]);
    assert_eq!(
        pyjson::dumps(&value, false),
        "[\n  \"\\\\\\n\\r\\t\\b\\f\",\n  Infinity,\n  -Infinity\n]"
    );
}

#[test]
fn only_an_array_reads_as_a_list() {
    assert_eq!(
        Json::Array(vec![Json::Null]).as_array(),
        Some(&[Json::Null][..])
    );
    assert_eq!(Json::str_obj("[]").as_array(), None);
}
