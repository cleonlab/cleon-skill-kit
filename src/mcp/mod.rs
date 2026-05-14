//! Model Context Protocol (MCP) bridge.
//!
//! Fetches the `tools/list` response from an MCP server over HTTP+JSON-RPC
//! and maps each tool into a Cleon skill manifest stub. The conversion is
//! lossy by design: MCP tools describe *what* a tool does but not *where* it
//! is hosted or who is publishing it, so we leave `metadata` and
//! `execution.endpoint_pattern` to the user.

mod convert;
mod fetch;

pub use convert::{convert_tool, ManifestStub};
pub use fetch::{fetch_tools, McpTool};
