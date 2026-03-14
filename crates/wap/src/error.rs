use thiserror::Error;

#[derive(Debug, Error)]
pub enum WapError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid signature: expected {expected:#010x}, got {got:#010x}")]
    InvalidSignature { expected: u32, got: u32 },

    #[error("Invalid format: {0}")]
    InvalidFormat(String),

    #[error("Invalid string encoding: {0}")]
    InvalidEncoding(#[from] std::string::FromUtf8Error),

    #[error("Unexpected end of file")]
    UnexpectedEof,

    #[error("File not found in archive: {0}")]
    FileNotFound(String),
}
