//! # cleon-skill-kit
//!
//! Library backing the `cleon-skill` CLI. Exposes:
//!
//! - [`hashing`] — RFC 8785 canonical JSON + keccak256, matching the TS SDK
//! - [`schema`]  — `cleon/skill/v1` manifest types + validation rules
//! - [`templates`] — embedded scaffolding templates
//! - [`commands`] — implementations behind each CLI subcommand
//! - [`cli`] — the clap-derived command line interface
//!
//! v0.2 additions:
//!
//! - [`config`]  — layered config loader (defaults → cleon.toml → env)
//! - [`ipfs`]    — pluggable IPFS pinning (Pinata, web3.storage, Kubo)
//! - [`chain`]   — alloy-based bindings for the on-chain SkillRegistry
//! - [`mcp`]     — Model Context Protocol → Cleon skill manifest converter
//!
//! The library is `#![deny(unsafe_code)]` and contains no I/O outside of the
//! filesystem reads/writes performed by the command implementations and the
//! HTTP/RPC calls performed by `ipfs`, `chain`, and `mcp`.

#![deny(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod chain;
pub mod cli;
pub mod commands;
pub mod config;
pub mod error;
pub mod hashing;
pub mod ipfs;
pub mod mcp;
pub mod paint;
pub mod schema;
pub mod templates;

pub use error::{Error, Result};
