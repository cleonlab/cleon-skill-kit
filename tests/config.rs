//! Config loading tests. All tests run in their own tempdir so env mutations
//! don't bleed across the suite.

use std::sync::Mutex;

use cleon_skill_kit::config::{Config, IpfsProvider, Network};
use tempfile::TempDir;

// Env mutation must be serialised because tests share the process env.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn clear_cleon_env() {
    for key in [
        "CLEON_NETWORK",
        "CLEON_RPC_URL",
        "CLEON_SKILL_REGISTRY",
        "CLEON_IPFS_PROVIDER",
        "CLEON_IPFS_ENDPOINT",
        "CLEON_IPFS_TOKEN",
        "CLEON_PRIVATE_KEY",
    ] {
        std::env::remove_var(key);
    }
}

#[test]
fn defaults_to_base_sepolia_when_no_config() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    let tmp = TempDir::new().unwrap();
    let cfg = Config::load(Some(&tmp.path().join("cleon.toml"))).unwrap();
    assert_eq!(cfg.network, Network::BaseSepolia);
    assert_eq!(cfg.rpc_url, "https://sepolia.base.org");
    assert!(cfg.private_key.is_none());
}

#[test]
fn env_overrides_network() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    std::env::set_var("CLEON_NETWORK", "base");
    let tmp = TempDir::new().unwrap();
    let cfg = Config::load(Some(&tmp.path().join("cleon.toml"))).unwrap();
    assert_eq!(cfg.network, Network::Base);
    assert_eq!(cfg.rpc_url, "https://mainnet.base.org");
    clear_cleon_env();
}

#[test]
fn env_overrides_rpc_url() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    std::env::set_var("CLEON_RPC_URL", "https://my-custom-rpc.example/");
    let tmp = TempDir::new().unwrap();
    let cfg = Config::load(Some(&tmp.path().join("cleon.toml"))).unwrap();
    assert_eq!(cfg.rpc_url, "https://my-custom-rpc.example/");
    clear_cleon_env();
}

#[test]
fn reads_toml_file() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("cleon.toml");
    std::fs::write(
        &path,
        r#"
network = "base"
skill-registry-address = "0x0000000000000000000000000000000000001234"
ipfs-provider = "pinata"
ipfs-token = "fake-jwt"
"#,
    )
    .unwrap();

    let cfg = Config::load(Some(&path)).unwrap();
    assert_eq!(cfg.network, Network::Base);
    assert_eq!(
        cfg.skill_registry_address.as_deref(),
        Some("0x0000000000000000000000000000000000001234"),
    );
    assert_eq!(cfg.ipfs_provider, Some(IpfsProvider::Pinata));
    assert_eq!(cfg.ipfs_token.as_deref(), Some("fake-jwt"));
}

#[test]
fn env_takes_precedence_over_toml() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("cleon.toml");
    std::fs::write(&path, r#"network = "base""#).unwrap();
    std::env::set_var("CLEON_NETWORK", "base-sepolia");

    let cfg = Config::load(Some(&path)).unwrap();
    assert_eq!(cfg.network, Network::BaseSepolia);

    clear_cleon_env();
}

#[test]
fn rejects_unknown_network_string() {
    use std::str::FromStr;
    assert!(Network::from_str("ethereum").is_err());
}

#[test]
fn require_private_key_errors_when_unset() {
    let _guard = ENV_LOCK.lock().unwrap();
    clear_cleon_env();
    let tmp = TempDir::new().unwrap();
    let cfg = Config::load(Some(&tmp.path().join("cleon.toml"))).unwrap();
    assert!(cfg.require_private_key().is_err());
}
