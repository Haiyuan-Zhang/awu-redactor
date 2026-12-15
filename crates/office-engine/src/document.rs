//! Common Office document lifecycle and report types.

use std::path::{Path, PathBuf};

use text_mapping_engine::{TextOffsetMap, TextReplacement};

/// Strict report state. `Incomplete` means coverage/validation is not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineStatus {
    Pass,
    Warning,
    Incomplete,
}

/// One non-fatal report issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportIssue {
    pub status: EngineStatus,
    pub message: String,
}

/// Text extraction options shared by all engines.
#[derive(Debug, Clone)]
pub struct ExtractOptions {
    pub include_metadata: bool,
    pub include_headers: bool,
    pub include_comments: bool,
}

impl Default for ExtractOptions {
    fn default() -> Self {
        Self {
            include_metadata: true,
            include_headers: true,
            include_comments: true,
        }
    }
}

/// Result of applying logical replacements inside an engine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyReport {
    pub replacement_count: usize,
    pub changed_parts: Vec<String>,
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
}

impl ApplyReport {
    pub fn status(&self) -> EngineStatus {
        if !self.incomplete.is_empty() {
            EngineStatus::Incomplete
        } else if !self.warnings.is_empty() {
            EngineStatus::Warning
        } else {
            EngineStatus::Pass
        }
    }
}

/// Structural/content validation report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
}

impl ValidationReport {
    pub fn status(&self) -> EngineStatus {
        if !self.errors.is_empty() || !self.incomplete.is_empty() {
            EngineStatus::Incomplete
        } else if !self.warnings.is_empty() {
            EngineStatus::Warning
        } else {
            EngineStatus::Pass
        }
    }
}

/// Result of saving to a new output path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveReport {
    pub output: PathBuf,
    pub changed_parts: Vec<String>,
    pub preserved_part_count: usize,
}

/// Common lifecycle implemented by DOCX/XLSX/PPTX engines.
pub trait OfficeDocument: Sized {
    type Error;

    fn open(path: &Path) -> Result<Self, Self::Error>;

    fn extract_text(&self, options: &ExtractOptions) -> Result<TextOffsetMap, Self::Error>;

    fn apply_replacements(
        &mut self,
        replacements: &[TextReplacement],
    ) -> Result<ApplyReport, Self::Error>;

    fn validate(&self) -> Result<ValidationReport, Self::Error>;

    fn save(&mut self, output: &Path) -> Result<SaveReport, Self::Error>;
}
