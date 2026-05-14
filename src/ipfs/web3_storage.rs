//! web3.storage pinner using the classic HTTP upload endpoint.
//!
//! Note: web3.storage's classic API uploads any payload as a single file and
//! returns the resulting CID. We submit the manifest as a `multipart/form-data`
//! body keyed by filename, which keeps the IPFS root deterministic and easy
//! to dereference at `https://w3s.link/ipfs/<cid>/manifest.json`.

use serde::Deserialize;

use crate::error::{Error, Result};

use super::{PinReceipt, Pinner};

#[derive(Debug)]
pub struct Web3StoragePinner {
    endpoint: String,
    token: String,
    client: reqwest::Client,
}

impl Web3StoragePinner {
    pub fn new(endpoint: String, token: String) -> Self {
        Self {
            endpoint,
            token,
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct UploadResponse {
    cid: String,
}

#[async_trait::async_trait]
impl Pinner for Web3StoragePinner {
    async fn pin_json(&self, name: &str, payload: &[u8]) -> Result<PinReceipt> {
        let file_name = format!("{name}.json");
        let part = reqwest::multipart::Part::bytes(payload.to_vec())
            .file_name(file_name)
            .mime_str("application/json")
            .map_err(|e| Error::InvalidArgument(format!("multipart build failed: {e}")))?;
        let form = reqwest::multipart::Form::new().part("file", part);

        let url = format!("{}/upload", self.endpoint.trim_end_matches('/'));
        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .multipart(form)
            .send()
            .await
            .map_err(|e| Error::InvalidArgument(format!("web3.storage request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(Error::InvalidArgument(format!(
                "web3.storage returned {status}: {text}"
            )));
        }

        let parsed: UploadResponse = resp.json().await.map_err(|e| {
            Error::InvalidArgument(format!("web3.storage response decode failed: {e}"))
        })?;

        Ok(PinReceipt {
            cid: parsed.cid,
            size: payload.len() as u64,
            provider: "web3.storage",
        })
    }

    fn provider_name(&self) -> &'static str {
        "web3.storage"
    }
}
