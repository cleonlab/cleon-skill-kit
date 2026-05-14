//! Skill manifest types (`cleon/skill/v1`).
//!
//! Mirrors the schema defined in the Cleon Protocol whitepaper Section 4.2
//! and in the TypeScript SDK (`@cleonlab/sdk/schemas`). Parsing and emitting
//! a manifest through these types round-trips through canonical JSON to
//! produce identical hashes in both languages.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SCHEMA_VERSION: &str = "cleon/skill/v1";

pub const PERMISSION_SCOPES: &[&str] = &[
    "read",
    "onchain_read",
    "onchain_action",
    "external_api",
    "persistent_state",
];

pub const RISK_CLASS_MIN: u8 = 0;
pub const RISK_CLASS_MAX: u8 = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillManifest {
    pub schema_version: String,
    pub id: String,
    pub version: String,
    pub category: String,
    pub interface: SkillInterface,
    pub permissions: SkillPermissions,
    pub execution: SkillExecution,
    pub metadata: SkillMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInterface {
    /// JSON Schema (Draft 2020-12) for the skill's input. Validated lazily at
    /// invocation time rather than at manifest-parse time.
    pub input: Value,
    /// JSON Schema (Draft 2020-12) for the skill's output.
    pub output: Value,
    #[serde(default)]
    pub errors: Vec<SkillError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillError {
    pub code: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillPermissions {
    pub scopes: Vec<String>,
    pub risk_class: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillExecution {
    pub endpoint_pattern: String,
    pub max_latency_ms: u32,
    pub deterministic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMetadata {
    pub publisher: String,
    pub published_at: u64,
}
