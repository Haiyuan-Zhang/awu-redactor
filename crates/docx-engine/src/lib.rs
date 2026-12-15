//! Native DOCX engine: WordprocessingML run extraction, offset mapping and
//! cross-run text replacement with byte-preserving package rewrite.

pub mod document;
pub mod error;
mod metadata;
mod parts;
mod revisions;
mod runs;

pub use document::{DocxDocument, DocxExtraction, ExtractionReport};
pub use error::{DocxError, Result};
pub use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
