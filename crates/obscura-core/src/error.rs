//! Crate-wide error type. Library code MUST NOT `unwrap` / `expect` / `panic` —
//! everything fallible returns [`Result`].

use thiserror::Error;

pub type Result<T, E = ObfuscationError> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum ObfuscationError {
    #[error("parse error: {0}")]
    Parse(String),

    #[error("semantic analysis error: {0}")]
    Semantic(String),

    #[error("codegen error: {0}")]
    Codegen(String),

    #[error("invalid option: {0}")]
    InvalidOption(String),

    #[error("transform `{transform}` failed: {message}")]
    Transform { transform: &'static str, message: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
