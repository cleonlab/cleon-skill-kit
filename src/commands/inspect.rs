use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::hashing::hash_payload;
use crate::paint::{bold, On};
use crate::schema::SkillManifest;

/// Read a local manifest file and pretty-print the structured summary that
/// would be registered on-chain (publisher, id, version, hash, risk class).
pub fn run(path: &Path) -> Result<()> {
    let raw = fs::read_to_string(path)?;
    let manifest: SkillManifest = serde_json::from_str(&raw)?;
    let value: serde_json::Value = serde_json::from_str(&raw)?;
    let hash = hash_payload(&value)?;

    let label = |s: &str| bold(s, On::Stdout);

    println!("{:30} {hash}", label("manifest_hash"));
    println!("{:30} {}", label("schema_version"), manifest.schema_version);
    println!("{:30} {}", label("id"), manifest.id);
    println!("{:30} {}", label("version"), manifest.version);
    println!("{:30} {}", label("category"), manifest.category);
    println!("{:30} {}", label("publisher"), manifest.metadata.publisher);
    println!(
        "{:30} {}",
        label("published_at"),
        manifest.metadata.published_at
    );
    println!(
        "{:30} {}",
        label("scopes"),
        manifest.permissions.scopes.join(", "),
    );
    println!(
        "{:30} {}",
        label("risk_class"),
        manifest.permissions.risk_class
    );
    println!(
        "{:30} {}",
        label("endpoint_pattern"),
        manifest.execution.endpoint_pattern,
    );
    println!(
        "{:30} {} ms",
        label("max_latency"),
        manifest.execution.max_latency_ms,
    );
    println!(
        "{:30} {}",
        label("deterministic"),
        manifest.execution.deterministic
    );

    Ok(())
}
