use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::error::Result;
use crate::hashing::{canonicalize, hash_payload};
use crate::paint::{bold, On};

pub fn run(path: &Path, show_canonical: bool) -> Result<()> {
    let raw = fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&raw)?;

    let hash = hash_payload(&value)?;
    let canonical = canonicalize(&value)?;

    println!("{}: {hash}", bold("hash", On::Stdout));
    println!(
        "{}: {} bytes",
        bold("canonical_size", On::Stdout),
        canonical.len(),
    );

    if show_canonical {
        println!("{}:", bold("canonical_json", On::Stdout));
        println!("{canonical}");
    }

    Ok(())
}
