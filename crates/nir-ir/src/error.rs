use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid ID: {0}")]
    InvalidId(String),
    #[error("Validation failed: {0}")]
    Validation(String),
    #[error("IO error: {0}")]
    Io(String),
    #[error("Serde error: {0}")]
    Serde(String),
}
