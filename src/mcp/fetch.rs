//! Minimal MCP client: issues a single `tools/list` JSON-RPC request and
//! returns the resulting tool definitions. Does not maintain a session and
//! does not support streaming.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(rename = "inputSchema", default)]
    pub input_schema: Option<Value>,
    #[serde(rename = "outputSchema", default)]
    pub output_schema: Option<Value>,
}

#[derive(Serialize)]
struct JsonRpcRequest<'a> {
    jsonrpc: &'a str,
    id: u64,
    method: &'a str,
    params: Value,
}

#[derive(Deserialize)]
struct JsonRpcResponse {
    #[serde(default)]
    result: Option<ToolsListResult>,
    #[serde(default)]
    error: Option<JsonRpcError>,
}

#[derive(Deserialize)]
struct ToolsListResult {
    tools: Vec<McpTool>,
}

#[derive(Deserialize, Debug)]
struct JsonRpcError {
    code: i64,
    message: String,
}

/// Fetch the tool list from an MCP server. The endpoint URL should point at
/// the JSON-RPC HTTP transport for the server (commonly `http(s)://host/mcp`).
pub async fn fetch_tools(endpoint: &str) -> Result<Vec<McpTool>> {
    let body = JsonRpcRequest {
        jsonrpc: "2.0",
        id: 1,
        method: "tools/list",
        params: Value::Object(Default::default()),
    };

    let resp = reqwest::Client::new()
        .post(endpoint)
        .json(&body)
        .send()
        .await
        .map_err(|e| Error::InvalidArgument(format!("MCP request failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(Error::InvalidArgument(format!(
            "MCP server returned {status}: {text}"
        )));
    }

    let parsed: JsonRpcResponse = resp
        .json()
        .await
        .map_err(|e| Error::InvalidArgument(format!("MCP response decode failed: {e}")))?;

    if let Some(err) = parsed.error {
        return Err(Error::InvalidArgument(format!(
            "MCP error {} ({})",
            err.code, err.message
        )));
    }

    Ok(parsed.result.map(|r| r.tools).unwrap_or_default())
}
