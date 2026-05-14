//! Typed bindings for the `SkillRegistry` contract.
//!
//! Mirrors the ABI defined in the TypeScript SDK (`@cleonlab/sdk/contracts`)
//! so on-chain interactions from Rust produce bytewise-identical calldata as
//! from the SDK.

use alloy::network::EthereumWallet;
use alloy::primitives::{Address, FixedBytes, U256};
use alloy::providers::ProviderBuilder;
use alloy::signers::local::PrivateKeySigner;
use alloy::sol;
use alloy::transports::http::reqwest::Url;

use crate::error::{Error, Result};

sol! {
    #[sol(rpc)]
    interface SkillRegistry {
        function publish(
            bytes32 manifestHash,
            string id,
            string version,
            string category,
            uint8 riskClass
        ) external;

        function manifest(bytes32 manifestHash) external view returns (
            address publisher,
            string id,
            string version,
            uint64 publishedAt
        );

        function latest(string id) external view returns (bytes32);
    }
}

#[derive(Debug, Clone)]
pub struct OnChainManifest {
    pub publisher: Address,
    pub id: String,
    pub version: String,
    pub published_at: u64,
}

#[derive(Debug, Clone)]
pub struct PublishParams<'a> {
    pub registry_address: Address,
    pub manifest_hash: FixedBytes<32>,
    pub id: &'a str,
    pub version: &'a str,
    pub category: &'a str,
    pub risk_class: u8,
}

#[derive(Debug, Clone)]
pub struct PublishReceipt {
    pub tx_hash: FixedBytes<32>,
    pub block_number: u64,
}

/// Read a manifest entry from the registry by its content hash. Returns
/// `Ok(None)` if the hash is unregistered (publisher == zero address).
pub async fn read_manifest(
    rpc_url: &str,
    registry_address: Address,
    manifest_hash: FixedBytes<32>,
) -> Result<Option<OnChainManifest>> {
    let url = Url::parse(rpc_url)
        .map_err(|e| Error::InvalidArgument(format!("invalid RPC url '{rpc_url}': {e}")))?;
    let provider = ProviderBuilder::new().on_http(url);
    let registry = SkillRegistry::new(registry_address, provider);

    let result = registry
        .manifest(manifest_hash)
        .call()
        .await
        .map_err(|e| Error::InvalidArgument(format!("manifest() call failed: {e}")))?;

    if result.publisher == Address::ZERO {
        return Ok(None);
    }

    Ok(Some(OnChainManifest {
        publisher: result.publisher,
        id: result.id,
        version: result.version,
        published_at: result.publishedAt,
    }))
}

/// Resolve the latest manifest hash registered for a given skill id.
/// Returns the zero hash if no version has ever been published.
pub async fn read_latest(
    rpc_url: &str,
    registry_address: Address,
    id: &str,
) -> Result<FixedBytes<32>> {
    let url = Url::parse(rpc_url)
        .map_err(|e| Error::InvalidArgument(format!("invalid RPC url '{rpc_url}': {e}")))?;
    let provider = ProviderBuilder::new().on_http(url);
    let registry = SkillRegistry::new(registry_address, provider);

    let result = registry
        .latest(id.to_string())
        .call()
        .await
        .map_err(|e| Error::InvalidArgument(format!("latest() call failed: {e}")))?;

    Ok(result._0)
}

/// Submit a `publish(...)` transaction. Caller supplies their private key as
/// 0x-prefixed hex; this function does not touch any keystore.
pub async fn publish_skill(
    rpc_url: &str,
    private_key_hex: &str,
    params: PublishParams<'_>,
) -> Result<PublishReceipt> {
    let signer: PrivateKeySigner = private_key_hex
        .parse()
        .map_err(|e| Error::InvalidArgument(format!("invalid private key: {e}")))?;
    let wallet = EthereumWallet::from(signer);

    let url = Url::parse(rpc_url)
        .map_err(|e| Error::InvalidArgument(format!("invalid RPC url '{rpc_url}': {e}")))?;

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(url);

    let registry = SkillRegistry::new(params.registry_address, provider.clone());

    let call = registry.publish(
        params.manifest_hash,
        params.id.to_string(),
        params.version.to_string(),
        params.category.to_string(),
        U256::from(params.risk_class).try_into().unwrap_or(0u8),
    );

    let pending = call
        .send()
        .await
        .map_err(|e| Error::InvalidArgument(format!("publish() send failed: {e}")))?;

    let tx_hash = *pending.tx_hash();

    let receipt = pending
        .with_required_confirmations(1)
        .get_receipt()
        .await
        .map_err(|e| Error::InvalidArgument(format!("publish() receipt failed: {e}")))?;

    Ok(PublishReceipt {
        tx_hash,
        block_number: receipt.block_number.unwrap_or_default(),
    })
}
