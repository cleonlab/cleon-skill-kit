pub mod canonical_json;
pub mod keccak;

use serde_json::Value;

use crate::error::Result;

pub use canonical_json::{canonicalize, canonicalize_bytes};
pub use keccak::{keccak256, keccak256_of_str};

/// Compute the canonical content hash of any JSON payload: keccak256 of the
/// RFC 8785 canonical JSON encoding. This is the value stored in on-chain
/// anchors (e.g. `personaHash[tokenId]`) and used as the content identifier
/// in the Skill Registry. Matches `hashPayload()` in the TypeScript SDK
/// byte-for-byte.
pub fn hash_payload(value: &Value) -> Result<String> {
    Ok(keccak256(&canonicalize_bytes(value)?))
}
