//! Error types for the OOXML package core.

use std::path::PathBuf;

/// Errors produced while opening, validating or rewriting an OOXML package.
#[derive(Debug, thiserror::Error)]
pub enum OoxmlError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("XML parse error in part `{part}`: {message}")]
    Xml { part: String, message: String },

    #[error("part not found: `{0}`")]
    PartNotFound(String),

    #[error("target already exists: {0}")]
    TargetExists(PathBuf),

    #[error("invalid zip entry name: `{0}`")]
    InvalidEntryName(String),

    #[error("resource limit exceeded: {0}")]
    ResourceLimit(String),

    #[error("missing required package part: `{0}`")]
    MissingRequiredPart(String),

    #[error("conflicting package change: {0}")]
    ConflictingChange(String),

    #[error("invalid package structure: {0}")]
    InvalidStructure(String),
}

pub type Result<T> = std::result::Result<T, OoxmlError>;
