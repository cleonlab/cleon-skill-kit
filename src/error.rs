use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("manifest validation failed: {0}")]
    Manifest(String),

    #[error("json schema error: {0}")]
    JsonSchema(String),

    #[error("canonicalization error: {0}")]
    Canonicalize(String),

    #[error("invalid template: {0}")]
    Template(String),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

pub type Result<T> = std::result::Result<T, Error>;
