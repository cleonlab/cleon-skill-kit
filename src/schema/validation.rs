//! Validation rules for skill manifests.
//!
//! Performs structural and semantic checks on a parsed manifest beyond what
//! serde alone catches (e.g. SemVer well-formedness, scope enumeration,
//! risk-class bounds, slug formatting).

use jsonschema::{Draft, JSONSchema};
use regex::Regex;
use serde_json::Value;

use super::manifest::{
    SkillManifest, PERMISSION_SCOPES, RISK_CLASS_MAX, RISK_CLASS_MIN, SCHEMA_VERSION,
};
use crate::error::{Error, Result};

#[derive(Debug, Clone)]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
}

impl ValidationIssue {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

/// Validate a fully-parsed `SkillManifest`. Returns the list of issues found,
/// or `Ok(())` if the manifest is well-formed.
pub fn validate(manifest: &SkillManifest) -> Result<Vec<ValidationIssue>> {
    let mut issues = Vec::new();

    if manifest.schema_version != SCHEMA_VERSION {
        issues.push(ValidationIssue::new(
            "schema_version",
            format!(
                "expected '{}', got '{}'",
                SCHEMA_VERSION, manifest.schema_version
            ),
        ));
    }

    // id: kebab-case slug, 3..=64 chars
    let slug = Regex::new(r"^[a-z0-9][a-z0-9-]{1,62}[a-z0-9]$").unwrap();
    if !slug.is_match(&manifest.id) {
        issues.push(ValidationIssue::new(
            "id",
            "must be a lowercase kebab-case slug (3..64 chars, [a-z0-9-])",
        ));
    }

    // version: SemVer
    if semver::Version::parse(&manifest.version).is_err() {
        issues.push(ValidationIssue::new(
            "version",
            format!("'{}' is not a valid SemVer string", manifest.version),
        ));
    }

    // category: 1..=64 chars
    if manifest.category.is_empty() || manifest.category.len() > 64 {
        issues.push(ValidationIssue::new("category", "must be 1..=64 chars"));
    }

    // permissions
    if manifest.permissions.scopes.is_empty() {
        issues.push(ValidationIssue::new(
            "permissions.scopes",
            "must declare at least one scope",
        ));
    }
    for (i, scope) in manifest.permissions.scopes.iter().enumerate() {
        if !PERMISSION_SCOPES.contains(&scope.as_str()) {
            issues.push(ValidationIssue::new(
                format!("permissions.scopes[{i}]"),
                format!(
                    "unknown scope '{}'. allowed: {}",
                    scope,
                    PERMISSION_SCOPES.join(", ")
                ),
            ));
        }
    }
    let rc = manifest.permissions.risk_class;
    if !(RISK_CLASS_MIN..=RISK_CLASS_MAX).contains(&rc) {
        issues.push(ValidationIssue::new(
            "permissions.risk_class",
            format!("must be in {}..={}", RISK_CLASS_MIN, RISK_CLASS_MAX),
        ));
    }

    // execution
    if !manifest.execution.endpoint_pattern.starts_with("https://") {
        issues.push(ValidationIssue::new(
            "execution.endpoint_pattern",
            "must be an https:// URL",
        ));
    }
    if manifest.execution.max_latency_ms == 0 || manifest.execution.max_latency_ms > 10 * 60 * 1000
    {
        issues.push(ValidationIssue::new(
            "execution.max_latency_ms",
            "must be in 1..=600000 milliseconds",
        ));
    }

    // metadata.publisher: 0x-prefixed 20-byte address
    let addr = Regex::new(r"^0x[a-fA-F0-9]{40}$").unwrap();
    if !addr.is_match(&manifest.metadata.publisher) {
        issues.push(ValidationIssue::new(
            "metadata.publisher",
            "must be a 0x-prefixed 20-byte address",
        ));
    }

    // interface.input / .output must each parse as a JSON Schema Draft 2020-12
    if let Err(e) = compile_draft_2020(&manifest.interface.input) {
        issues.push(ValidationIssue::new("interface.input", e.to_string()));
    }
    if let Err(e) = compile_draft_2020(&manifest.interface.output) {
        issues.push(ValidationIssue::new("interface.output", e.to_string()));
    }

    Ok(issues)
}

fn compile_draft_2020(schema: &Value) -> Result<()> {
    JSONSchema::options()
        .with_draft(Draft::Draft202012)
        .compile(schema)
        .map(|_| ())
        .map_err(|e| Error::JsonSchema(e.to_string()))
}
