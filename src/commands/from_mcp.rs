use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::mcp::{convert_tool, fetch_tools};
use crate::paint::{bold, dim, green_bold, On};

/// `cleon-skill from-mcp <endpoint>` — fetch the tool list from an MCP
/// server and emit one manifest stub per tool.
pub async fn run(
    endpoint: &str,
    out_dir: &Path,
    category: Option<&str>,
    filter: Option<&str>,
) -> Result<()> {
    let tools = fetch_tools(endpoint).await?;

    if tools.is_empty() {
        return Err(Error::InvalidArgument(format!(
            "MCP server {endpoint} returned no tools"
        )));
    }

    fs::create_dir_all(out_dir)?;

    let mut written = 0u32;
    for tool in &tools {
        if let Some(needle) = filter {
            if !tool.name.contains(needle) {
                continue;
            }
        }
        let stub = convert_tool(tool, category);
        let id = stub.manifest["id"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();
        let dir: PathBuf = out_dir.join(&id);
        fs::create_dir_all(&dir)?;
        let path = dir.join("manifest.json");
        let pretty = serde_json::to_string_pretty(&stub.manifest)?;
        fs::write(&path, pretty)?;

        println!(
            "{} {} → {}",
            green_bold("✓", On::Stdout),
            bold(&id, On::Stdout),
            path.display(),
        );
        for w in &stub.warnings {
            println!("  {} {}", dim("note:", On::Stdout), w);
        }
        written += 1;
    }

    println!();
    println!(
        "{} converted {} tool(s) from {endpoint}",
        green_bold("done", On::Stdout),
        written,
    );

    Ok(())
}
