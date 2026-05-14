use sha3::{Digest, Keccak256};

/// keccak256 of arbitrary bytes. Returns a 0x-prefixed 64-char hex string.
pub fn keccak256(input: &[u8]) -> String {
    let mut hasher = Keccak256::new();
    hasher.update(input);
    let digest = hasher.finalize();
    format!("0x{}", hex::encode(digest))
}

/// keccak256 of a UTF-8 string.
pub fn keccak256_of_str(input: &str) -> String {
    keccak256(input.as_bytes())
}
