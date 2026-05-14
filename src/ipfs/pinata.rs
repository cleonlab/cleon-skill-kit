//! Pinata pinner using their `/pinning/pinJSONToIPFS` endpoint.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

use super::{PinReceipt, Pinner};

#[derive(Debug)]
pub struct PinataPinner {
    endpoint: String,
    jwt: String,
    client: reqwest::Client,
}

impl PinataPinner {
    pub fn new(endpoint: String, jwt: String) -> Self {
        Self {
            endpoint,
            jwt,
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Serialize)]
struct PinataRequest<'a> {
    #[serde(rename = "pinataContent")]
    content: serde_json::Value,
    #[serde(rename = "pinataMetadata")]
    metadata: PinataMetadata<'a>,
}

#[derive(Serialize)]
struct PinataMetadata<'a> {
    name: &'a str,
}

#[derive(Deserialize)]
struct PinataResponse {
    #[serde(rename = "IpfsHash")]
    cid: String,
    #[serde(rename = "PinSize")]
    size: u64,
}

#[async_trait::async_trait]
impl Pinner for PinataPinner {
    async fn pin_json(&self, name: &str, payload: &[u8]) -> Result<PinReceipt> {
        let content: serde_json::Value = serde_json::from_slice(payload)?;
        let body = PinataRequest {
            content,
            metadata: PinataMetadata { name },
        };

        let url = format!(
            "{}/pinning/pinJSONToIPFS",
            self.endpoint.trim_end_matches('/')
        );
        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.jwt)
            .json(&body)
            .send()
            .await
            .map_err(|e| Error::InvalidArgument(format!("pinata request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(Error::InvalidArgument(format!(
                "pinata returned {status}: {text}"
            )));
        }

        let parsed: PinataResponse = resp
            .json()
            .await
            .map_err(|e| Error::InvalidArgument(format!("pinata response decode failed: {e}")))?;

        Ok(PinReceipt {
            cid: parsed.cid,
            size: parsed.size,
            provider: "pinata",
        })
    }

    fn provider_name(&self) -> &'static str {
        "pinata"
    }
}
