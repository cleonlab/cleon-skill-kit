//! IPFS pinning abstraction.
//!
//! Skill manifests are pinned to IPFS *before* being registered on-chain so
//! the keccak256 hash that the registry indexes by maps to a payload anyone
//! can fetch. The protocol does not mandate a specific pinning service —
//! `cleon-skill-kit` ships three concrete providers covering the common
//! deployment shapes.

mod kubo;
mod pinata;
mod web3_storage;

use serde::{Deserialize, Serialize};

use crate::config::{Config, IpfsProvider};
use crate::error::{Error, Result};

pub use kubo::KuboPinner;
pub use pinata::PinataPinner;
pub use web3_storage::Web3StoragePinner;

/// Result of a successful pin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinReceipt {
    /// Content identifier returned by the provider (CIDv0 or CIDv1).
    pub cid: String,
    /// Size of the pinned payload in bytes.
    pub size: u64,
    /// Free-form provider identifier (for logging / debugging).
    pub provider: &'static str,
}

#[async_trait::async_trait]
pub trait Pinner: Send + Sync {
    /// Pin the given UTF-8 JSON bytes and return the resulting CID.
    async fn pin_json(&self, name: &str, payload: &[u8]) -> Result<PinReceipt>;

    fn provider_name(&self) -> &'static str;
}

/// Build the appropriate pinner from the effective `Config`.
pub fn from_config(cfg: &Config) -> Result<Box<dyn Pinner>> {
    let provider = cfg.require_ipfs_provider()?;
    match provider {
        IpfsProvider::Pinata => {
            let token = cfg.ipfs_token.as_deref().ok_or_else(|| {
                Error::InvalidArgument(
                    "Pinata requires CLEON_IPFS_TOKEN (JWT) to be set.".to_string(),
                )
            })?;
            let endpoint = cfg
                .ipfs_endpoint
                .clone()
                .unwrap_or_else(|| "https://api.pinata.cloud".to_string());
            Ok(Box::new(PinataPinner::new(endpoint, token.to_string())))
        }
        IpfsProvider::Web3Storage => {
            let token = cfg.ipfs_token.as_deref().ok_or_else(|| {
                Error::InvalidArgument(
                    "web3.storage requires CLEON_IPFS_TOKEN (API token) to be set.".to_string(),
                )
            })?;
            let endpoint = cfg
                .ipfs_endpoint
                .clone()
                .unwrap_or_else(|| "https://api.web3.storage".to_string());
            Ok(Box::new(Web3StoragePinner::new(
                endpoint,
                token.to_string(),
            )))
        }
        IpfsProvider::Kubo => {
            let endpoint = cfg
                .ipfs_endpoint
                .clone()
                .unwrap_or_else(|| "http://127.0.0.1:5001".to_string());
            Ok(Box::new(KuboPinner::new(endpoint)))
        }
    }
}
