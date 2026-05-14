//! Runtime configuration for v0.2 commands that touch network / chain state.
//!
//! Configuration is layered, in increasing precedence:
//!   1. defaults baked into the binary (Base Sepolia, no key, no pinner)
//!   2. values loaded from `cleon.toml` in the current directory (if present)
//!   3. environment variables: `CLEON_*` prefix
//!
//! No command in v0.2 mutates global state implicitly. The publish flow
//! requires explicit `--network` / `--ipfs-provider` selection unless the
//! defaults are already populated.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Network {
    Base,
    BaseSepolia,
}

impl Network {
    pub const fn chain_id(self) -> u64 {
        match self {
            Self::Base => 8453,
            Self::BaseSepolia => 84_532,
        }
    }

    pub fn default_rpc_url(self) -> &'static str {
        match self {
            Self::Base => "https://mainnet.base.org",
            Self::BaseSepolia => "https://sepolia.base.org",
        }
    }
}

impl std::str::FromStr for Network {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "base" | "base-mainnet" | "mainnet" => Ok(Self::Base),
            "base-sepolia" | "sepolia" | "testnet" => Ok(Self::BaseSepolia),
            other => Err(Error::InvalidArgument(format!(
                "unknown network '{other}'. expected one of: base, base-sepolia"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IpfsProvider {
    /// Pinata Cloud — pin via JWT against api.pinata.cloud.
    Pinata,
    /// web3.storage — pin via API token against api.web3.storage.
    Web3Storage,
    /// Local Kubo daemon on localhost:5001 (default port).
    Kubo,
}

impl std::str::FromStr for IpfsProvider {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "pinata" => Ok(Self::Pinata),
            "web3.storage" | "web3storage" | "w3s" => Ok(Self::Web3Storage),
            "kubo" | "ipfs" | "local" => Ok(Self::Kubo),
            other => Err(Error::InvalidArgument(format!(
                "unknown ipfs provider '{other}'. expected one of: pinata, web3.storage, kubo"
            ))),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FileConfig {
    pub network: Option<Network>,
    pub rpc_url: Option<String>,
    pub skill_registry_address: Option<String>,
    pub ipfs_provider: Option<IpfsProvider>,
    pub ipfs_endpoint: Option<String>,
    pub ipfs_token: Option<String>,
}

/// Effective config after merging file + env overrides.
#[derive(Debug, Clone)]
pub struct Config {
    pub network: Network,
    pub rpc_url: String,
    pub skill_registry_address: Option<String>,
    pub ipfs_provider: Option<IpfsProvider>,
    pub ipfs_endpoint: Option<String>,
    pub ipfs_token: Option<String>,
    pub private_key: Option<String>,
}

impl Config {
    /// Load the effective config. Reads `cleon.toml` from the supplied path
    /// (or `./cleon.toml` if `None`), then overlays environment variables.
    pub fn load(file_path: Option<&Path>) -> Result<Self> {
        let file = read_file_config(file_path)?;

        let network = std::env::var("CLEON_NETWORK")
            .ok()
            .and_then(|s| s.parse().ok())
            .or(file.network)
            .unwrap_or(Network::BaseSepolia);

        let rpc_url = std::env::var("CLEON_RPC_URL")
            .ok()
            .or(file.rpc_url)
            .unwrap_or_else(|| network.default_rpc_url().to_string());

        let skill_registry_address = std::env::var("CLEON_SKILL_REGISTRY")
            .ok()
            .or(file.skill_registry_address);

        let ipfs_provider = std::env::var("CLEON_IPFS_PROVIDER")
            .ok()
            .and_then(|s| s.parse().ok())
            .or(file.ipfs_provider);

        let ipfs_endpoint = std::env::var("CLEON_IPFS_ENDPOINT")
            .ok()
            .or(file.ipfs_endpoint);

        let ipfs_token = std::env::var("CLEON_IPFS_TOKEN").ok().or(file.ipfs_token);

        let private_key = std::env::var("CLEON_PRIVATE_KEY").ok();

        Ok(Self {
            network,
            rpc_url,
            skill_registry_address,
            ipfs_provider,
            ipfs_endpoint,
            ipfs_token,
            private_key,
        })
    }

    pub fn require_private_key(&self) -> Result<&str> {
        self.private_key.as_deref().ok_or_else(|| {
            Error::InvalidArgument(
                "no signing key configured. set CLEON_PRIVATE_KEY (0x-prefixed hex) before \
                 invoking publish."
                    .to_string(),
            )
        })
    }

    pub fn require_skill_registry(&self) -> Result<&str> {
        self.skill_registry_address.as_deref().ok_or_else(|| {
            Error::InvalidArgument(
                "no SkillRegistry address configured. set CLEON_SKILL_REGISTRY or supply \
                 --registry."
                    .to_string(),
            )
        })
    }

    pub fn require_ipfs_provider(&self) -> Result<IpfsProvider> {
        self.ipfs_provider.ok_or_else(|| {
            Error::InvalidArgument(
                "no IPFS provider configured. set CLEON_IPFS_PROVIDER (pinata|web3.storage|kubo) \
                 or supply --ipfs-provider."
                    .to_string(),
            )
        })
    }
}

fn read_file_config(path: Option<&Path>) -> Result<FileConfig> {
    let path: PathBuf = path
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("cleon.toml"));

    if !path.exists() {
        return Ok(FileConfig::default());
    }

    let raw = std::fs::read_to_string(&path)?;
    toml::from_str(&raw).map_err(|e| Error::InvalidArgument(format!("cleon.toml: {e}")))
}
