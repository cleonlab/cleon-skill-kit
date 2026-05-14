use alloy::primitives::{Address, FixedBytes};

use crate::chain::{read_latest, read_manifest};
use crate::config::Config;
use crate::error::{Error, Result};
use crate::paint::{bold, On};

/// `cleon-skill inspect-chain <hash_or_id>` — read a registered manifest from
/// the SkillRegistry contract on Base. The argument may be either the
/// 0x-prefixed 32-byte hash or a skill id (resolved via `latest(id)`).
pub async fn run(target: &str, cfg: &Config, registry_override: Option<&str>) -> Result<()> {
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

    let hash = if looks_like_hash(target) {
        parse_hash(target)?
    } else {
        let resolved = read_latest(&cfg.rpc_url, registry_addr, target).await?;
        if resolved.iter().all(|b| *b == 0) {
            return Err(Error::InvalidArgument(format!(
                "no manifest registered for id '{target}'"
            )));
        }
        resolved
    };

    let entry = read_manifest(&cfg.rpc_url, registry_addr, hash)
        .await?
        .ok_or_else(|| {
            Error::InvalidArgument(format!(
                "no manifest registered for hash 0x{}",
                hex::encode(hash)
            ))
        })?;

    let label = |s: &str| bold(s, On::Stdout);

    println!("{:20} 0x{}", label("manifest_hash"), hex::encode(hash));
    println!("{:20} {}", label("id"), entry.id);
    println!("{:20} {}", label("version"), entry.version);
    println!("{:20} {}", label("publisher"), entry.publisher);
    println!("{:20} {}", label("published_at"), entry.published_at);
    println!("{:20} {}", label("network"), cfg.network.chain_id());

    Ok(())
}

fn looks_like_hash(s: &str) -> bool {
    s.starts_with("0x") && s.len() == 66 && s[2..].chars().all(|c| c.is_ascii_hexdigit())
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
            bytes.len(),
        )));
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(FixedBytes::from(out))
}
