//! Native PPTX engine: DrawingML run extraction, offset mapping and
//! cross-run replacement with byte-preserving package rewrite.

mod document;
mod error;
mod metadata;
mod parts;
mod presentation;
mod runs;

pub use document::{ExtractionReport, PptxDocument, PptxExtraction};
pub use error::{PptxError, Result};
pub use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
