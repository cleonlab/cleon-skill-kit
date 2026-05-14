# cleon-skill-kit

> CLI and library for authoring, validating, hashing, and publishing [Cleon Protocol](https://cleonlab.com) skills. Written in Rust, ships as a single static binary.

[**Whitepaper**](https://cleonlab.com/whitepaper.pdf) · [**Docs**](https://docs.cleonlab.com) · [**Try the agent**](https://agent.cleonlab.com) · [**GitHub**](https://github.com/cleonlab) · [**Telegram**](https://t.me/cleonlab) · [**X**](https://x.com/cleonlab)

`cleon-skill` is the developer-side toolkit for the Cleon Protocol Skill Registry. It lets you scaffold a new skill, validate the manifest against the `cleon/skill/v1` schema, and compute the canonical content hash that identifies the skill on-chain.

This kit is intentionally **AI-utility-only**: it does not require any tokens, accounts, or paid services to use. Pure local tooling.

The hashing implementation is **byte-for-byte identical** to the TypeScript SDK (`@cleonlab/sdk`). A skill hashed with `cleon-skill hash` will produce the exact same 32-byte digest as `hashPayload(manifest)` in the SDK — verified by parity tests against shared fixtures.

---

## Table of contents

- [Install](#install)
- [Quick start](#quick-start)
- [Commands](#commands)
- [Configuration (v0.2)](#configuration-v02)
- [Publish flow (v0.2)](#publish-flow-v02)
- [Library API](#library-api)
- [Cross-language hashing parity](#cross-language-hashing-parity)
- [Development](#development)
- [License](#license)

---

## Install

### From source

```sh
cargo install --git https://github.com/cleonlab/cleon-skill-kit
```

This installs the `cleon-skill` binary to `~/.cargo/bin/`.

### From crates.io (once published)

```sh
cargo install cleon-skill-kit
```

### Pre-built binaries

Release builds for macOS, Linux, and Windows will be attached to each GitHub release once the project reaches v0.2.

---

## Quick start

```sh
# 1. Scaffold a new skill
cleon-skill init weather-lookup

# 2. Edit weather-lookup/manifest.json — declare your input/output JSON
#    schemas, permission scopes, endpoint URL.
$EDITOR weather-lookup/manifest.json

# 3. Validate the manifest
cleon-skill validate weather-lookup/manifest.json

# 4. Compute the canonical content hash
cleon-skill hash weather-lookup/manifest.json
# → hash: 0x9f8c4d...d3a2

# 5. Inspect a quick summary of the registry-facing fields
cleon-skill inspect weather-lookup/manifest.json
```

The hash from step 4 is the value you register on-chain via the `SkillRegistry.publish(...)` contract method (see whitepaper Section 9.2).

---

## Commands

### `cleon-skill init <name> [--dir <path>] [--force]`

Scaffold a new skill directory with:

- `manifest.json` — a valid `cleon/skill/v1` manifest stub
- `handler.rs` — a placeholder skill handler (replace with your actual implementation, or remove if writing in another language)
- `Cargo.toml` — minimal crate config
- `README.md` — per-skill documentation stub
- `.gitignore`

`<name>` must be a kebab-case slug (`[a-z0-9-]`, 3–64 chars).

### `cleon-skill validate [manifest]`

Validate a manifest against the `cleon/skill/v1` schema. Performs:

- Schema-version pinning (`cleon/skill/v1`)
- SemVer well-formedness on `version`
- Kebab-case slug check on `id`
- Permission scope enumeration check
- Risk-class bounds (0..=5)
- HTTPS-only endpoint pattern
- 0x-prefixed 20-byte publisher address
- JSON Schema Draft 2020-12 conformance for `interface.input` and `interface.output`

Exits non-zero with a structured issue list on failure. Defaults to `./manifest.json`.

### `cleon-skill hash [path] [--show-canonical]`

Print the canonical content hash of any JSON file. Computes:

1. RFC 8785 canonical JSON encoding
2. keccak256 of the resulting UTF-8 bytes

Works on skill manifests, persona payloads, or arbitrary JSON. With `--show-canonical`, also prints the canonical encoding for inspection.

### `cleon-skill inspect [manifest]`

Pretty-print the registry-facing summary of a local manifest: hash, schema version, id, version, category, publisher, scopes, risk class, endpoint, and so on. Useful for verifying a manifest before publishing.

### `cleon-skill publish [manifest] [--registry <addr>] [--skip-chain]` *(v0.2)*

Pin the manifest to IPFS via the configured provider, then submit `SkillRegistry.publish(...)` to the configured network. Refuses to overwrite an existing entry — bump `version` to publish a new one.

With `--skip-chain`, stops after the IPFS pin (useful for dry runs).

Requires:
- `CLEON_IPFS_PROVIDER` + `CLEON_IPFS_TOKEN` (or a Kubo daemon on localhost)
- `CLEON_PRIVATE_KEY` (0x-prefixed hex, owned by the publisher)
- `CLEON_SKILL_REGISTRY` (or `--registry`)
- `CLEON_NETWORK` (`base` or `base-sepolia`, defaults to `base-sepolia`)

### `cleon-skill inspect-chain <hash_or_id> [--registry <addr>]` *(v0.2)*

Read a registered manifest from the on-chain SkillRegistry. Accepts either a 0x-prefixed 32-byte hash or a skill id (resolved via `latest(id)`).

### `cleon-skill from-mcp <endpoint> [--out <dir>] [--category <c>] [--filter <substr>]` *(v0.2)*

Fetch the tool list from a Model Context Protocol server over HTTP+JSON-RPC and emit one Cleon skill manifest stub per tool. Stubs require human review of `endpoint_pattern`, `permissions`, and `metadata.publisher` before publishing.

---

## Configuration (v0.2)

Configuration is layered, in increasing precedence:

1. Built-in defaults (network=`base-sepolia`, RPC=public endpoint)
2. `cleon.toml` in the working directory (or supplied via `--config`)
3. Environment variables

### Environment variables

| Variable | Purpose |
|---|---|
| `CLEON_NETWORK` | `base` or `base-sepolia` |
| `CLEON_RPC_URL` | Override the RPC endpoint |
| `CLEON_SKILL_REGISTRY` | 0x-prefixed SkillRegistry contract address |
| `CLEON_IPFS_PROVIDER` | `pinata`, `web3.storage`, or `kubo` |
| `CLEON_IPFS_ENDPOINT` | Override the IPFS provider endpoint URL |
| `CLEON_IPFS_TOKEN` | API token / JWT (required for Pinata + web3.storage) |
| `CLEON_PRIVATE_KEY` | 0x-prefixed hex private key (required for `publish`) |
| `NO_COLOR` | Disable ANSI colors in terminal output |

### `cleon.toml` example

```toml
network = "base-sepolia"
skill-registry-address = "0x0000000000000000000000000000000000001234"
ipfs-provider = "pinata"
ipfs-token = "your-pinata-jwt"   # consider env vars for real secrets
```

Secrets like `ipfs-token` and `private-key` should normally come from the environment rather than a checked-in `cleon.toml`.

---

## Publish flow (v0.2)

End-to-end example:

```sh
# 1. Validate
cleon-skill validate

# 2. Set publishing config (or use a cleon.toml)
export CLEON_NETWORK=base-sepolia
export CLEON_SKILL_REGISTRY=0x...   # provided after mainnet/testnet deploy
export CLEON_IPFS_PROVIDER=pinata
export CLEON_IPFS_TOKEN=your-pinata-jwt
export CLEON_PRIVATE_KEY=0xabc...

# 3. Dry-run: pin to IPFS without submitting the tx
cleon-skill publish --skip-chain

# 4. Real publish
cleon-skill publish
# ✓ pinned to IPFS (pinata)
#   cid:  bafy...
#   size: 593 bytes
#
# ✓ registered on-chain
#   manifest_hash: 0x9b37...
#   tx_hash:       0xabc...
#   block:         12345678
#   network:       Base Sepolia (84532)

# 5. Verify the registration
cleon-skill inspect-chain weather-lookup
```

---

## Library API

The `cleon-skill-kit` crate is dual-purpose: it provides the `cleon-skill` binary and a library you can depend on from other Rust projects.

```toml
[dependencies]
cleon-skill-kit = "0.1"
```

Modules:

| Module | Purpose |
|---|---|
| `cleon_skill_kit::hashing` | `canonicalize`, `canonicalize_bytes`, `keccak256`, `hash_payload` |
| `cleon_skill_kit::schema` | `SkillManifest` serde types + `validate()` |
| `cleon_skill_kit::templates` | Embedded scaffolding templates |
| `cleon_skill_kit::commands` | Implementations behind each CLI subcommand |
| `cleon_skill_kit::cli` | clap-derived CLI types (for programmatic invocation) |
| `cleon_skill_kit::config` *(v0.2)* | Layered config loader (defaults → cleon.toml → env) |
| `cleon_skill_kit::ipfs` *(v0.2)* | `Pinner` trait + Pinata / web3.storage / Kubo implementations |
| `cleon_skill_kit::chain` *(v0.2)* | alloy-based `SkillRegistry` read/write helpers |
| `cleon_skill_kit::mcp` *(v0.2)* | MCP `tools/list` fetch + manifest stub converter |

Example — compute a hash programmatically:

```rust
use cleon_skill_kit::hashing::hash_payload;

let value: serde_json::Value =
    serde_json::from_str(std::fs::read_to_string("manifest.json")?.as_str())?;
let hash = hash_payload(&value)?;
println!("{hash}");
```

---

## Cross-language hashing parity

The protocol defines a single canonical content hash for every persona, skill, and composition payload. To be useful, the Rust kit and the TypeScript SDK must agree on that hash byte-for-byte.

This is enforced by the parity tests in `tests/parity.rs`, which pin the hash output of two shared fixture files:

| Fixture | Expected hash |
|---|---|
| `persona-valid.json` | `0x2c1a669293d52b3540bec08b6945686e803e2880e61a7730cf8d0aa37b8acb3c` |
| `skill-valid.json`   | `0x60fb79e7fd84db9e872294f3f9261387cf8229cb2524c8f118b1468d0333d64f` |

If either the Rust or TypeScript implementation drifts, the parity test fails — and any drift is treated as a protocol-level bug, not an SDK-level one.

The shared fixtures live in two mirrored locations:

- `cleon-sdk/test/fixtures/*.json` (TypeScript)
- `cleon-skill-kit/tests/fixtures/*.json` (Rust)

The Rust copies are identical bytes to the TS copies. Updating one and not the other will cause CI to fail in the other repository.

---

## Development

```sh
# Build
cargo build

# Run all tests (unit + integration + parity)
cargo test

# Lint with clippy (warnings treated as errors in CI)
cargo clippy --all-targets -- -D warnings

# Format
cargo fmt
```

Project layout:

```
src/
├── lib.rs                 # Public library entry
├── main.rs                # Thin binary that calls cli::run
├── error.rs               # Error / Result types
├── cli.rs                 # clap-derived Cli + subcommand dispatch
├── commands/              # One module per subcommand
│   ├── init.rs
│   ├── validate.rs
│   ├── hash.rs
│   └── inspect.rs
├── hashing/               # RFC 8785 + keccak256 + hash_payload
│   ├── canonical_json.rs
│   ├── keccak.rs
│   └── mod.rs
├── schema/                # Skill manifest types + validation
│   ├── manifest.rs
│   └── validation.rs
└── templates/             # Embedded scaffolding (include_str!)

templates/                 # Source templates rendered into init output
tests/                     # Integration tests + cross-language parity
└── fixtures/              # Mirrored shared fixtures
```

---

## Roadmap

**v0.2 (this release)** ✅
- `publish` — pin manifest to IPFS, then call `SkillRegistry.publish(...)` on Base
- `inspect-chain` — read a registered manifest from on-chain by hash or id
- `from-mcp` — import a Model Context Protocol tool spec as a Cleon skill manifest stub
- Layered config (`cleon.toml` + env vars)
- IPFS provider abstraction (Pinata, web3.storage, Kubo)
- alloy-based on-chain bindings

**v0.3 (planned)**
- Pre-built release binaries for macOS / Linux / Windows
- Multi-sig publishing flow (Safe wallet integration)
- `verify` command — re-fetch IPFS manifest by CID, confirm hash matches on-chain entry
- Signed CIDv1 attestations stored next to manifests

---

## License

[MIT](LICENSE) © 2026 Cleon Labs
