//! Unit tests for the RFC 8785 canonicalizer.

use serde_json::json;

use cleon_skill_kit::hashing::canonicalize;

#[test]
fn sorts_object_keys() {
    let v = json!({ "b": 1, "a": 2 });
    assert_eq!(canonicalize(&v).unwrap(), r#"{"a":2,"b":1}"#);
}

#[test]
fn preserves_array_order() {
    let v = json!([3, 1, 2]);
    assert_eq!(canonicalize(&v).unwrap(), "[3,1,2]");
}

#[test]
fn emits_primitives() {
    assert_eq!(canonicalize(&json!(null)).unwrap(), "null");
    assert_eq!(canonicalize(&json!(true)).unwrap(), "true");
    assert_eq!(canonicalize(&json!(false)).unwrap(), "false");
}

#[test]
fn escapes_control_chars_with_unicode_hex() {
    let control_char = "\u{0001}";
    let v = json!(control_char);
    let expected = "\"\\u0001\"";
    assert_eq!(canonicalize(&v).unwrap(), expected);
}

#[test]
fn uses_minimal_escapes_for_standard_sequences() {
    assert_eq!(
        canonicalize(&json!("hello\nworld")).unwrap(),
        r#""hello\nworld""#
    );
    assert_eq!(
        canonicalize(&json!("she said \"hi\"")).unwrap(),
        r#""she said \"hi\"""#,
    );
}

#[test]
fn recurses_into_nested_structures() {
    let v = json!({ "z": { "y": 1, "x": 2 }, "a": [3, 1] });
    assert_eq!(
        canonicalize(&v).unwrap(),
        r#"{"a":[3,1],"z":{"x":2,"y":1}}"#,
    );
}

#[test]
fn is_deterministic_across_insertion_orders() {
    let a = json!({ "foo": 1, "bar": 2, "baz": { "y": "y", "x": "x" }});
    let b = json!({ "baz": { "x": "x", "y": "y" }, "bar": 2, "foo": 1 });
    assert_eq!(canonicalize(&a).unwrap(), canonicalize(&b).unwrap());
}
