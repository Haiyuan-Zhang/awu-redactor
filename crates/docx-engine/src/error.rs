//! DOCX engine errors.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum DocxError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("OOXML package error: {0}")]
    Ooxml(#[from] ooxml_core::OoxmlError),

    #[error("text mapping error: {0}")]
    TextMap(#[from] text_mapping_engine::MapError),

    #[error("XML error in part `{part}`: {message}")]
    Xml { part: String, message: String },

    #[error("unsupported DOCX carrier: {0}")]
    UnsupportedCarrier(String),

    #[error("input is not a DOCX package")]
    NotDocx,

    #[error("text extraction has not been performed")]
    MissingExtraction,

    #[error("target already exists: {0}")]
    TargetExists(PathBuf),
}

pub type Result<T> = std::result::Result<T, DocxError>;
