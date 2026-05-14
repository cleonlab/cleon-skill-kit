use std::fs;
use std::path::Path;

use alloy::primitives::{Address, FixedBytes};
use serde_json::Value;

use crate::chain::{publish_skill, read_manifest, PublishParams};
use crate::config::Config;
use crate::error::{Error, Result};
use crate::hashing::{canonicalize_bytes, hash_payload};
use crate::ipfs;
use crate::paint::{bold, dim, green_bold, On};
use crate::schema::{validate, SkillManifest};

/// `cleon-skill publish` — pin the manifest to IPFS, then register it on-chain.
///
/// The flow is:
///   1. Read + parse + validate the manifest.
///   2. Compute the canonical content hash.
///   3. Refuse if that hash is already registered (avoids accidental
///      re-publish or hash collision; users wanting to update should bump
///      the version, which changes the hash).
///   4. Pin the canonical JSON to the configured IPFS provider.
///   5. Submit `SkillRegistry.publish(...)` and wait one confirmation.
///   6. Print a structured receipt.
pub async fn run(
    manifest_path: &Path,
    cfg: &Config,
    registry_override: Option<&str>,
    skip_chain: bool,
) -> Result<()> {
    let raw = fs::read_to_string(manifest_path)?;
    let manifest: SkillManifest = serde_json::from_str(&raw)?;
    let value: Value = serde_json::from_str(&raw)?;

    let issues = validate(&manifest)?;
    if !issues.is_empty() {
        return Err(Error::Manifest(format!(
            "manifest has {} validation issue(s); fix them with `cleon-skill validate` first.",
            issues.len(),
        )));
    }

    let hash = hash_payload(&value)?;
    let canonical = canonicalize_bytes(&value)?;

    let registry_addr = parse_address(
        registry_override
            .map(str::to_string)
            .or_else(|| cfg.skill_registry_address.clone())
            .ok_or_else(|| {
                Error::InvalidArgument(
                    "no SkillRegistry address configured. Set CLEON_SKILL_REGISTRY or pass --registry."
                        .to_string(),
                )
            })?
            .as_str(),
    )?;

    if !skip_chain {
        let existing = read_manifest(&cfg.rpc_url, registry_addr, parse_hash(&hash)?).await?;
        if let Some(entry) = existing {
            return Err(Error::InvalidArgument(format!(
                "manifest hash {hash} is already registered by {publisher} as {id} v{version}. \
                 Bump the version to publish a new entry.",
                publisher = entry.publisher,
                id = entry.id,
                version = entry.version,
            )));
        }
    }

    let pinner = ipfs::from_config(cfg)?;
    let receipt = pinner.pin_json(&manifest.id, &canonical).await?;

    println!(
        "{} pinned to IPFS ({})",
        green_bold("✓", On::Stdout),
        dim(receipt.provider, On::Stdout),
    );
    println!("  {}: {}", bold("cid", On::Stdout), receipt.cid);
    println!("  {}: {} bytes", bold("size", On::Stdout), receipt.size);

    if skip_chain {
        println!();
        println!(
            "{} {}",
            bold("→", On::Stdout),
            dim(
                "--skip-chain set: stopping before on-chain registration.",
                On::Stdout,
            ),
        );
        println!("  manifest_hash: {hash}");
        return Ok(());
    }

    let signing_key = cfg.require_private_key()?;
    let params = PublishParams {
        registry_address: registry_addr,
        manifest_hash: parse_hash(&hash)?,
        id: &manifest.id,
        version: &manifest.version,
        category: &manifest.category,
        risk_class: manifest.permissions.risk_class,
    };

    let tx_receipt = publish_skill(&cfg.rpc_url, signing_key, params).await?;

    println!();
    println!("{} registered on-chain", green_bold("✓", On::Stdout),);
    println!("  {}: {hash}", bold("manifest_hash", On::Stdout));
    println!(
        "  {}: 0x{}",
        bold("tx_hash", On::Stdout),
        hex::encode(tx_receipt.tx_hash),
    );
    println!(
        "  {}: {}",
        bold("block", On::Stdout),
        tx_receipt.block_number,
    );
    println!(
        "  {}: {} ({})",
        bold("network", On::Stdout),
        format_network(cfg.network),
        cfg.network.chain_id(),
    );

    Ok(())
}

fn parse_address(s: &str) -> Result<Address> {
    s.parse::<Address>()
        .map_err(|e| Error::InvalidArgument(format!("invalid address '{s}': {e}")))
}

fn parse_hash(s: &str) -> Result<FixedBytes<32>> {
    let clean = s.strip_prefix("0x").unwrap_or(s);
    let bytes = hex::decode(clean)
        .map_err(|e| Error::InvalidArgument(format!("invalid hex '{s}': {e}")))?;
    if bytes.len() != 32 {
        return Err(Error::InvalidArgument(format!(
            "expected 32 bytes, got {} from '{s}'",
            bytes.len()
        )));
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(FixedBytes::from(out))
}

fn format_network(n: crate::config::Network) -> &'static str {
    match n {
        crate::config::Network::Base => "Base",
        crate::config::Network::BaseSepolia => "Base Sepolia",
    }
}
