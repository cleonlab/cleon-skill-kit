//! Manifest parse + validation tests.

use serde_json::{json, Value};

use cleon_skill_kit::schema::{validate, SkillManifest};

fn load_valid() -> Value {
    let path = format!(
        "{}/tests/fixtures/skill-valid.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).expect("fixture exists");
    serde_json::from_str(&raw).expect("fixture parses")
}

fn parse(value: &Value) -> SkillManifest {
    serde_json::from_value(value.clone()).expect("parses as SkillManifest")
}

#[test]
fn accepts_valid_manifest() {
    let v = load_valid();
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.is_empty(), "expected no issues, got: {:?}", issues,);
}

#[test]
fn rejects_wrong_schema_version() {
    let mut v = load_valid();
    v["schema_version"] = json!("cleon/skill/v2");
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.iter().any(|i| i.path == "schema_version"));
}

#[test]
fn rejects_invalid_semver() {
    let mut v = load_valid();
    v["version"] = json!("1.0");
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.iter().any(|i| i.path == "version"));
}

#[test]
fn rejects_invalid_slug() {
    let mut v = load_valid();
    v["id"] = json!("Web Search!");
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.iter().any(|i| i.path == "id"));
}

#[test]
fn rejects_unknown_scope() {
    let mut v = load_valid();
    v["permissions"]["scopes"] = json!(["root_access"]);
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues
        .iter()
        .any(|i| i.path.starts_with("permissions.scopes")));
}

#[test]
fn rejects_risk_class_out_of_range() {
    let mut v = load_valid();
    v["permissions"]["risk_class"] = json!(9);
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.iter().any(|i| i.path == "permissions.risk_class"));
}

#[test]
fn rejects_non_https_endpoint() {
    let mut v = load_valid();
    v["execution"]["endpoint_pattern"] = json!("http://insecure.example.com");
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues
        .iter()
        .any(|i| i.path == "execution.endpoint_pattern"),);
}

#[test]
fn rejects_invalid_publisher_address() {
    let mut v = load_valid();
    v["metadata"]["publisher"] = json!("0xnotanaddress");
    let m = parse(&v);
    let issues = validate(&m).unwrap();
    assert!(issues.iter().any(|i| i.path == "metadata.publisher"));
}
