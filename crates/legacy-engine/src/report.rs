use office_engine::EngineStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyFormat {
    Doc,
    Xls,
}

impl LegacyFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Doc => "doc",
            Self::Xls => "xls",
        }
    }

    pub fn output_format(self) -> &'static str {
        match self {
            Self::Doc => "docx",
            Self::Xls => "xlsx",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LegacyTextExtraction {
    pub stream_names: Vec<String>,
    pub text: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LegacyConversionReport {
    pub input_format: LegacyFormat,
    pub output_format: &'static str,
    pub format_upgraded: bool,
    pub conversion_engine: String,
    pub legacy_text: String,
    pub converted_text: String,
    pub dropped_carriers: Vec<String>,
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
}

impl LegacyConversionReport {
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

pub type LegacyStatus = EngineStatus;
