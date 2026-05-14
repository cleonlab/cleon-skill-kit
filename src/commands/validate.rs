use std::fs;
use std::path::Path;
use std::process::ExitCode;

use crate::error::Result;
use crate::paint::{bold, green_bold, red, red_bold, On};
use crate::schema::{validate, SkillManifest};

pub fn run(manifest_path: &Path) -> Result<ExitCode> {
    let raw = fs::read_to_string(manifest_path)?;
    let manifest: SkillManifest = serde_json::from_str(&raw)?;

    let issues = validate(&manifest)?;

    if issues.is_empty() {
        println!(
            "{} {}",
            green_bold("✓", On::Stdout),
            bold(
                format!(
                    "manifest valid — {} v{} ({})",
                    manifest.id, manifest.version, manifest.schema_version,
                ),
                On::Stdout,
            ),
        );
        Ok(ExitCode::SUCCESS)
    } else {
        eprintln!(
            "{} {} issue(s) found:",
            red_bold("✗", On::Stderr),
            bold(issues.len(), On::Stderr),
        );
        for issue in &issues {
            eprintln!(
                "  {} {}: {}",
                red("•", On::Stderr),
                bold(&issue.path, On::Stderr),
                issue.message,
            );
        }
        Ok(ExitCode::from(1))
    }
}
