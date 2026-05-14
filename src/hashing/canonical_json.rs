//! RFC 8785 JSON Canonicalization Scheme (JCS).
//!
//! Produces a deterministic, byte-identical encoding of a JSON value across
//! implementations. Output is byte-for-byte equivalent to the TypeScript SDK's
//! `canonicalize()` function in `@cleonlab/sdk/hashing` for all values that
//! are valid in both languages.
//!
//! Conformance notes:
//!   - Object keys are sorted by their UTF-16 code unit sequence (same as
//!     JavaScript's default `Array.prototype.sort`).
//!   - Strings are escaped per RFC 8259 with the minimum required escapes.
//!   - Numbers are formatted via `serde_json`'s default float-to-string
//!     conversion, which matches ECMAScript `ToString(Number)` for typical
//!     IEEE 754 double values used in manifests.
//!   - This implementation rejects `null` only when nested inside a
//!     non-object context that disallows it at the schema layer; bare nulls
//!     are valid JSON and are emitted as `null`.

use serde_json::Value;

use crate::error::{Error, Result};

/// Encode a JSON `Value` as a canonical UTF-8 string per RFC 8785.
pub fn canonicalize(value: &Value) -> Result<String> {
    let mut out = String::new();
    encode(value, &mut out)?;
    Ok(out)
}

/// Encode and return as UTF-8 bytes. Suitable as direct hash input.
pub fn canonicalize_bytes(value: &Value) -> Result<Vec<u8>> {
    Ok(canonicalize(value)?.into_bytes())
}

fn encode(value: &Value, out: &mut String) -> Result<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => encode_number(n, out)?,
        Value::String(s) => encode_string(s, out),
        Value::Array(arr) => encode_array(arr, out)?,
        Value::Object(_) => encode_object(value, out)?,
    }
    Ok(())
}

fn encode_number(n: &serde_json::Number, out: &mut String) -> Result<()> {
    // Reject non-finite values defensively. serde_json's parser already
    // rejects NaN/Infinity at parse time, but a Number constructed
    // programmatically could carry them.
    if let Some(f) = n.as_f64() {
        if !f.is_finite() {
            return Err(Error::Canonicalize(format!(
                "NaN and Infinity are not valid JSON (got {f})"
            )));
        }
    }
    // serde_json formats integers without trailing ".0" and finite doubles
    // via Rust's default ryu-based formatter, which matches ECMAScript
    // ToString(Number) for the value ranges we care about in manifests.
    out.push_str(&n.to_string());
    Ok(())
}

fn encode_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn encode_array(arr: &[Value], out: &mut String) -> Result<()> {
    out.push('[');
    for (i, item) in arr.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        encode(item, out)?;
    }
    out.push(']');
    Ok(())
}

fn encode_object(value: &Value, out: &mut String) -> Result<()> {
    let obj = value
        .as_object()
        .expect("encode_object called on non-object");

    // Sort keys by UTF-16 code unit sequence to match JavaScript's default
    // string sort. For pure-ASCII keys this is identical to byte-order sort;
    // for non-ASCII it differs in BMP/supplementary-plane edge cases. We sort
    // explicitly on UTF-16 code units to remain consistent with JCS and with
    // the TypeScript SDK.
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort_by(|a, b| compare_utf16(a, b));

    out.push('{');
    for (i, key) in keys.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        encode_string(key, out);
        out.push(':');
        encode(&obj[*key], out)?;
    }
    out.push('}');
    Ok(())
}

fn compare_utf16(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ai = a.encode_utf16();
    let mut bi = b.encode_utf16();
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) => match x.cmp(&y) {
                std::cmp::Ordering::Equal => continue,
                other => return other,
            },
        }
    }
}
