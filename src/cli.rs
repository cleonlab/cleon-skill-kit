use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::commands;
use crate::config::Config;
use crate::error::Result;

#[derive(Debug, Parser)]
#[command(
    name = "cleon-skill",
    version,
    about = "CLI for authoring, validating, hashing, and publishing Cleon Protocol skills.",
    long_about = "cleon-skill is the developer-side toolkit for the Cleon Protocol Skill Registry. \
        It scaffolds new skills, validates manifests against the cleon/skill/v1 schema and \
        the embedded JSON Schemas (Draft 2020-12), computes the canonical content hash that \
        identifies a skill on-chain, and (in v0.2) publishes manifests to IPFS + the on-chain \
        SkillRegistry and imports Model Context Protocol tool definitions."
)]
pub struct Cli {
    /// Optional path to cleon.toml. Defaults to ./cleon.toml if present.
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Scaffold a new skill directory.
    Init {
        /// Skill id (kebab-case slug). Used as the default directory name.
        name: String,
        /// Output directory. Defaults to ./<name>.
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Overwrite the target directory if it already exists.
        #[arg(long)]
        force: bool,
    },

    /// Validate a skill manifest against the cleon/skill/v1 schema and the
    /// embedded input/output JSON Schemas. Exits non-zero on failure.
    Validate {
        /// Path to manifest.json. Defaults to ./manifest.json.
        #[arg(default_value = "manifest.json")]
        manifest: PathBuf,
    },

    /// Print the canonical content hash (keccak256 of RFC 8785 JSON) of any
    /// JSON file. Works on manifests, personas, or arbitrary payloads.
    Hash {
        /// Path to the JSON file. Defaults to ./manifest.json.
        #[arg(default_value = "manifest.json")]
        path: PathBuf,
        /// Also print the canonical JSON string.
        #[arg(long)]
        show_canonical: bool,
    },

    /// Pretty-print the registry-facing summary of a local manifest file.
    Inspect {
        /// Path to manifest.json. Defaults to ./manifest.json.
        #[arg(default_value = "manifest.json")]
        manifest: PathBuf,
    },

    /// Pin a manifest to IPFS and register it in the SkillRegistry contract.
    /// Requires CLEON_PRIVATE_KEY (or --skip-chain) and an IPFS provider.
    Publish {
        /// Path to manifest.json. Defaults to ./manifest.json.
        #[arg(default_value = "manifest.json")]
        manifest: PathBuf,
        /// Override the SkillRegistry contract address.
        #[arg(long)]
        registry: Option<String>,
        /// Pin the manifest but do not submit the on-chain transaction.
        /// Useful for dry runs and CI.
        #[arg(long)]
        skip_chain: bool,
    },

    /// Read a manifest entry from the on-chain SkillRegistry by hash or id.
    InspectChain {
        /// Either a 0x-prefixed 32-byte manifest hash, or a skill id
        /// (resolved via `latest(id)`).
        target: String,
        /// Override the SkillRegistry contract address.
        #[arg(long)]
        registry: Option<String>,
    },

    /// Fetch the tool list from a Model Context Protocol server and emit one
    /// Cleon skill manifest stub per tool. The stubs require human review
    /// before publishing.
    FromMcp {
        /// MCP server JSON-RPC endpoint (e.g. https://example.com/mcp).
        endpoint: String,
        /// Output directory. Defaults to ./mcp-imported.
        #[arg(long, default_value = "mcp-imported")]
        out: PathBuf,
        /// Set the manifest `category` field for all imported tools.
        #[arg(long)]
        category: Option<String>,
        /// Only import tools whose name contains this substring.
        #[arg(long)]
        filter: Option<String>,
    },
}

pub fn run(cli: Cli) -> Result<ExitCode> {
    let config_path = cli.config.as_deref();

    match cli.command {
        Command::Init { name, dir, force } => {
            commands::init::run(&name, dir.as_deref(), force)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Validate { manifest } => commands::validate::run(&manifest),
        Command::Hash {
            path,
            show_canonical,
        } => {
            commands::hash::run(&path, show_canonical)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Inspect { manifest } => {
            commands::inspect::run(&manifest)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Publish {
            manifest,
            registry,
            skip_chain,
        } => {
            let cfg = Config::load(config_path)?;
            run_async(commands::publish::run(
                &manifest,
                &cfg,
                registry.as_deref(),
                skip_chain,
            ))?;
            Ok(ExitCode::SUCCESS)
        }
        Command::InspectChain { target, registry } => {
            let cfg = Config::load(config_path)?;
            run_async(commands::inspect_chain::run(
                &target,
                &cfg,
                registry.as_deref(),
            ))?;
            Ok(ExitCode::SUCCESS)
        }
        Command::FromMcp {
            endpoint,
            out,
            category,
            filter,
        } => {
            run_async(commands::from_mcp::run(
                &endpoint,
                &out,
                category.as_deref(),
                filter.as_deref(),
            ))?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn run_async<F>(fut: F) -> F::Output
where
    F: std::future::Future,
{
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
        .block_on(fut)
}
