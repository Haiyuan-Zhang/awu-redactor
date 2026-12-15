//! M2.5 legacy compatibility: read CFB `.doc`/`.xls` text and upgrade it to OOXML.
//!
//! The converter is deliberately text-first and offline. It does not attempt
//! binary-format write-back or full Office rendering fidelity.

mod convert;
mod error;
mod extract;
mod report;

pub use convert::LegacyDocument;
pub use error::{LegacyError, Result};
pub use report::{LegacyConversionReport, LegacyFormat, LegacyStatus, LegacyTextExtraction};
