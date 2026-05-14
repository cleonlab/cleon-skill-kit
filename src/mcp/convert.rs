//! Map an MCP tool definition into a Cleon skill manifest stub.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::schema::SCHEMA_VERSION as SKILL_SCHEMA_VERSION;

use super::fetch::McpTool;

/// A manifest stub. Some fields (metadata, endpoint_pattern, permissions)
/// require human judgment and are filled with conservative defaults. The
/// caller is expected to edit the stub before publishing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestStub {
    pub manifest: Value,
    pub warnings: Vec<String>,
}

/// Convert a single MCP tool into a manifest stub.
///
/// `category` is set from the optional `category` argument or defaults to
/// "general". Permissions default to `["external_api"]` with `risk_class = 1`
/// — since MCP tools are typically remote calls — but consumers must review.
pub fn convert_tool(tool: &McpTool, category: Option<&str>) -> ManifestStub {
    let mut warnings = Vec::new();

    let id = slugify(&tool.name);
    if id != tool.name {
        warnings.push(format!(
            "tool name '{}' normalised to id '{}'",
            tool.name, id,
        ));
    }

    let input_schema = tool
        .input_schema
        .clone()
        .unwrap_or_else(empty_object_schema);
    if tool.input_schema.is_none() {
        warnings.push(format!(
            "tool '{}' declared no inputSchema — defaulting to an empty object schema",
            tool.name,
        ));
    }

    let output_schema = tool
        .output_schema
        .clone()
        .unwrap_or_else(empty_object_schema);
    if tool.output_schema.is_none() {
        warnings.push(format!(
            "tool '{}' declared no outputSchema — defaulting to an empty object schema",
            tool.name,
        ));
    }

    let manifest = json!({
        "schema_version": SKILL_SCHEMA_VERSION,
        "id": id,
        "version": "0.1.0",
        "category": category.unwrap_or("general"),
        "interface": {
            "input": input_schema,
            "output": output_schema,
            "errors": []
        },
        "permissions": {
            "scopes": ["external_api"],
            "risk_class": 1
        },
        "execution": {
            "endpoint_pattern": "https://REPLACE_ME.example.com",
            "max_latency_ms": 30_000,
            "deterministic": false
        },
        "metadata": {
            "publisher": "0x0000000000000000000000000000000000000000",
            "published_at": 0
        }
    });

    if let Some(desc) = &tool.description {
        if desc.len() > 1024 {
            warnings.push(format!(
                "tool '{}' description was {} chars; Cleon manifests do not store the description \
                 (consider adding it to your skill's README instead)",
                tool.name,
                desc.len(),
            ));
        }
    }

    warnings.push(
        "endpoint_pattern, permissions.scopes, permissions.risk_class, and metadata.publisher \
         must be reviewed before publishing."
            .to_string(),
    );

    ManifestStub { manifest, warnings }
}

fn empty_object_schema() -> Value {
    json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false
    })
}

fn slugify(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_camel_case() {
        assert_eq!(slugify("WebSearchTool"), "websearchtool");
    }

    #[test]
    fn slugifies_with_underscores() {
        assert_eq!(slugify("web_search_v2"), "web-search-v2");
    }

    #[test]
    fn slugifies_with_spaces() {
        assert_eq!(slugify("Web Search!"), "web-search");
    }

    #[test]
    fn convert_emits_required_fields() {
        let tool = McpTool {
            name: "web_search".into(),
            description: Some("Search the web".into()),
            input_schema: Some(json!({ "type": "object" })),
            output_schema: Some(json!({ "type": "object" })),
        };
        let stub = convert_tool(&tool, None);
        assert_eq!(stub.manifest["schema_version"], SKILL_SCHEMA_VERSION);
        assert_eq!(stub.manifest["id"], "web-search");
        assert_eq!(stub.manifest["permissions"]["scopes"][0], "external_api");
    }
}
