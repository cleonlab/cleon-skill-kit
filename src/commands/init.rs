use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::error::{Error, Result};
use crate::paint::{bold, dim, green_bold, On};
use crate::templates::{render, SKILL_TEMPLATE};

pub fn run(name: &str, dir: Option<&Path>, force: bool) -> Result<()> {
    validate_slug(name)?;

    let target: PathBuf = dir
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from(name));

    if target.exists() {
        if !force {
            return Err(Error::InvalidArgument(format!(
                "{} already exists. Use --force to overwrite.",
                target.display()
            )));
        }
    } else {
        fs::create_dir_all(&target)?;
    }

    write_file(
        &target.join("manifest.json"),
        &render(SKILL_TEMPLATE.manifest_json, name),
    )?;
    write_file(
        &target.join("handler.rs"),
        &render(SKILL_TEMPLATE.handler_rs, name),
    )?;
    write_file(
        &target.join("Cargo.toml"),
        &render(SKILL_TEMPLATE.cargo_toml, name),
    )?;
    write_file(
        &target.join("README.md"),
        &render(SKILL_TEMPLATE.readme_md, name),
    )?;
    write_file(&target.join(".gitignore"), SKILL_TEMPLATE.gitignore)?;

    println!(
        "{} {} at {}",
        green_bold("✓", On::Stdout),
        bold(format!("scaffolded skill '{name}'"), On::Stdout),
        dim(target.display(), On::Stdout),
    );
    println!();
    println!("Next steps:");
    println!("  cd {}", target.display());
    println!("  cleon-skill validate");
    println!("  cleon-skill hash");

    Ok(())
}

fn validate_slug(name: &str) -> Result<()> {
    let re = Regex::new(r"^[a-z0-9][a-z0-9-]{1,62}[a-z0-9]$").unwrap();
    if !re.is_match(name) {
        return Err(Error::InvalidArgument(format!(
            "'{name}' is not a valid skill id. Use a lowercase kebab-case slug (3..64 chars, [a-z0-9-])."
        )));
    }
    Ok(())
}

fn write_file(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, contents)?;
    Ok(())
}
