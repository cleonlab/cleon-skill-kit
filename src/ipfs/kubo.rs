//! Local Kubo (go-ipfs) daemon pinner via the `/api/v0/add` HTTP RPC endpoint.

use serde::Deserialize;

use crate::error::{Error, Result};

use super::{PinReceipt, Pinner};

#[derive(Debug)]
pub struct KuboPinner {
    endpoint: String,
    client: reqwest::Client,
}

impl KuboPinner {
    pub fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct AddResponse {
    #[serde(rename = "Hash")]
    cid: String,
    #[serde(rename = "Size")]
    size: String,
}

#[async_trait::async_trait]
impl Pinner for KuboPinner {
    async fn pin_json(&self, name: &str, payload: &[u8]) -> Result<PinReceipt> {
        let file_name = format!("{name}.json");
        let part = reqwest::multipart::Part::bytes(payload.to_vec())
            .file_name(file_name)
            .mime_str("application/json")
            .map_err(|e| Error::InvalidArgument(format!("multipart build failed: {e}")))?;
        let form = reqwest::multipart::Form::new().part("file", part);

        // pin=true ensures the daemon retains the block; cid-version=1 yields
        // CIDv1 (recommended for new content).
        let url = format!(
            "{}/api/v0/add?pin=true&cid-version=1",
            self.endpoint.trim_end_matches('/'),
        );
        let resp = self
            .client
            .post(&url)
            .multipart(form)
            .send()
            .await
            .map_err(|e| Error::InvalidArgument(format!("kubo request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(Error::InvalidArgument(format!(
                "kubo returned {status}: {text}"
            )));
        }

        let parsed: AddResponse = resp
            .json()
            .await
            .map_err(|e| Error::InvalidArgument(format!("kubo response decode failed: {e}")))?;

        let size = parsed.size.parse::<u64>().unwrap_or(payload.len() as u64);

        Ok(PinReceipt {
            cid: parsed.cid,
            size,
            provider: "kubo",
        })
    }

    fn provider_name(&self) -> &'static str {
        "kubo"
    }
}
