//! Skill handler for `{{name}}`.
//!
//! This is a minimal scaffold. Replace the `invoke` body with your actual
//! logic. Inputs and outputs must conform to the JSON Schemas declared in
//! `manifest.json`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Input {
    pub query: String,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub result: String,
}

pub fn invoke(input: Input) -> Result<Output, String> {
    // TODO: implement {{name}}
    Ok(Output {
        result: format!("echo: {}", input.query),
    })
}
