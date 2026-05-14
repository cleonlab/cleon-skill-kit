//! On-chain bindings for the SkillRegistry contract.
//!
//! Uses the `alloy` family of crates. Read paths construct a plain HTTP
//! provider; write paths additionally configure a `PrivateKeySigner`
//! (loaded from `CLEON_PRIVATE_KEY`) and emit EIP-1559 transactions.

pub mod registry;

pub use registry::{
    publish_skill, read_latest, read_manifest, OnChainManifest, PublishParams, PublishReceipt,
};
