use thiserror::Error;

#[derive(Debug, Error)]
pub enum IoError {
    #[error("Decode error: {0}")]
    Decode(String),
    #[error("Encode error: {0}")]
    Encode(String),
    #[error("Version mismatch: {0}")]
    Version(String),
    #[error("Underlying: {0}")]
    Other(String),
}
