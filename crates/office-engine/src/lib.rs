//! Shared interfaces for the three native Office document engines.

pub mod document;
pub mod registry;

pub use document::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, ReportIssue, SaveReport,
    ValidationReport,
};
pub use registry::{EngineFormat, MAIN_PARTS};
