//! Engine-level format registry. Package-level detection lives in `ooxml-core`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EngineFormat {
    Docx,
    Xlsx,
    Pptx,
}

impl EngineFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
            Self::Pptx => "pptx",
        }
    }

    pub fn main_part(self) -> &'static str {
        MAIN_PARTS[self as usize]
    }
}

/// Main OOXML part for each engine format.
pub const MAIN_PARTS: [&str; 3] = [
    "word/document.xml",
    "xl/workbook.xml",
    "ppt/presentation.xml",
];
