use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum LegacyError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("CFB error: {0}")]
    Cfb(String),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("not a legacy CFB document: {0}")]
    NotLegacy(PathBuf),

    #[error("unsupported legacy format: {0}")]
    UnsupportedFormat(String),

    #[error("missing legacy stream `{0}`")]
    MissingStream(String),

    #[error("target already exists: {0}")]
    TargetExists(PathBuf),

    #[error("invalid output extension for legacy input")]
    InvalidOutputExtension,

    #[error("legacy conversion failed: {0}")]
    Conversion(String),
}

pub type Result<T> = std::result::Result<T, LegacyError>;
