//! Native XLSX engine: cell text extraction, SharedStrings splitting and
//! byte-preserving package rewrite.

mod cells;
mod comments;
mod document;
mod error;
mod metadata;
mod parts;
mod shared_strings;
mod workbook;

pub use document::{ExtractionReport, XlsxDocument, XlsxExtraction};
pub use error::{Result, XlsxError};
pub use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
