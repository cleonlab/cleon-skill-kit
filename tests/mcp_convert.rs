//! Unit tests for MCP → Cleon conversion. No network involved.

use serde_json::json;

use cleon_skill_kit::mcp::{convert_tool, McpTool};

#[test]
fn maps_minimal_tool() {
    let tool = McpTool {
        name: "web_search".into(),
        description: None,
        input_schema: Some(json!({ "type": "object" })),
        output_schema: Some(json!({ "type": "object" })),
    };
    let stub = convert_tool(&tool, Some("research"));
    assert_eq!(stub.manifest["id"], "web-search");
    assert_eq!(stub.manifest["category"], "research");
    assert_eq!(stub.manifest["version"], "0.1.0");
    assert_eq!(stub.manifest["permissions"]["scopes"][0], "external_api");
    assert_eq!(stub.manifest["permissions"]["risk_class"], 1);
}

#[test]
fn warns_when_input_schema_missing() {
    let tool = McpTool {
        name: "noop".into(),
        description: None,
        input_schema: None,
        output_schema: None,
    };
    let stub = convert_tool(&tool, None);
    assert!(stub.warnings.iter().any(|w| w.contains("inputSchema")));
    assert!(stub.warnings.iter().any(|w| w.contains("outputSchema")));
}

#[test]
fn always_warns_about_required_review_fields() {
    let tool = McpTool {
        name: "x".into(),
        description: None,
        input_schema: Some(json!({})),
        output_schema: Some(json!({})),
    };
    let stub = convert_tool(&tool, None);
    assert!(stub.warnings.iter().any(|w| w.contains("endpoint_pattern")));
}
