//! Cross-language parity tests.
//!
//! These pin the canonical hashes that the TypeScript SDK produces for the
//! shared fixtures (`tests/fixtures/*.json`, identical copies of the files
//! under `cleon-sdk/test/fixtures/`). If either SDK's hash output ever drifts
//! from the other, these tests fail — keeping both implementations bound to
//! the same protocol-level definition of "the content hash of payload X".

use serde_json::Value;

use cleon_skill_kit::hashing::{canonicalize, hash_payload};

const PERSONA_HASH: &str = "0x2c1a669293d52b3540bec08b6945686e803e2880e61a7730cf8d0aa37b8acb3c";
const PERSONA_CANONICAL_LEN: usize = 855;

const SKILL_HASH: &str = "0x60fb79e7fd84db9e872294f3f9261387cf8229cb2524c8f118b1468d0333d64f";
const SKILL_CANONICAL_LEN: usize = 981;

fn load(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&path).expect("fixture exists");
    serde_json::from_str(&raw).expect("fixture is valid JSON")
}

#[test]
fn persona_hash_matches_ts_sdk() {
    let persona = load("persona-valid.json");
    assert_eq!(hash_payload(&persona).unwrap(), PERSONA_HASH);
}

#[test]
fn persona_canonical_length_matches_ts_sdk() {
    let persona = load("persona-valid.json");
    assert_eq!(canonicalize(&persona).unwrap().len(), PERSONA_CANONICAL_LEN,);
}

#[test]
fn skill_hash_matches_ts_sdk() {
    let skill = load("skill-valid.json");
    assert_eq!(hash_payload(&skill).unwrap(), SKILL_HASH);
}

#[test]
fn skill_canonical_length_matches_ts_sdk() {
    let skill = load("skill-valid.json");
    assert_eq!(canonicalize(&skill).unwrap().len(), SKILL_CANONICAL_LEN);
}
