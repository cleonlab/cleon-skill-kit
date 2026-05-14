//! End-to-end CLI tests. Exercises `init`, `validate`, `hash`, and `inspect`
//! by invoking the built binary in a temp directory.

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn bin() -> Command {
    Command::cargo_bin("cleon-skill").expect("binary builds")
}

#[test]
fn init_then_validate_then_hash() {
    let tmp = TempDir::new().unwrap();
    let target = tmp.path().join("my-skill");

    bin()
        .args(["init", "my-skill", "--dir"])
        .arg(&target)
        .assert()
        .success()
        .stdout(predicate::str::contains("scaffolded skill"));

    // The scaffolded manifest should validate cleanly.
    bin()
        .args(["validate"])
        .arg(target.join("manifest.json"))
        .assert()
        .success()
        .stdout(predicate::str::contains("manifest valid"));

    // hash output is deterministic and contains a 0x-prefixed 32-byte hex.
    bin()
        .args(["hash"])
        .arg(target.join("manifest.json"))
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"hash:\s+0x[a-f0-9]{64}").unwrap());
}

#[test]
fn init_rejects_invalid_slug() {
    let tmp = TempDir::new().unwrap();
    bin()
        .args(["init", "Bad Name", "--dir"])
        .arg(tmp.path().join("bad"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a valid skill id"));
}

#[test]
fn validate_fails_on_broken_manifest() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("manifest.json");
    std::fs::write(
        &path,
        r#"{
            "schema_version": "cleon/skill/v9",
            "id": "X",
            "version": "not-semver",
            "category": "test",
            "interface": { "input": {}, "output": {}, "errors": [] },
            "permissions": { "scopes": [], "risk_class": 99 },
            "execution": { "endpoint_pattern": "http://x", "max_latency_ms": 0, "deterministic": false },
            "metadata": { "publisher": "0xnope", "published_at": 0 }
        }"#,
    )
    .unwrap();

    bin()
        .args(["validate"])
        .arg(&path)
        .assert()
        .failure()
        .stderr(predicate::str::contains("issue(s) found"));
}

#[test]
fn inspect_prints_summary() {
    let tmp = TempDir::new().unwrap();
    let target = tmp.path().join("inspectme");
    bin()
        .args(["init", "inspectme", "--dir"])
        .arg(&target)
        .assert()
        .success();

    bin()
        .args(["inspect"])
        .arg(target.join("manifest.json"))
        .assert()
        .success()
        .stdout(predicate::str::contains("manifest_hash"))
        .stdout(predicate::str::contains("schema_version"));
}
