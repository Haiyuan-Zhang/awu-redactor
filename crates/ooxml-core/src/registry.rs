//! Format registry: which parts define a DOCX / XLSX / PPTX package and which
//! parts carry user text (coverage list for redaction reporting).

/// Supported OOXML package families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfficeFormat {
    Docx,
    Xlsx,
    Pptx,
}

impl OfficeFormat {
    pub fn name(&self) -> &'static str {
        match self {
            OfficeFormat::Docx => "docx",
            OfficeFormat::Xlsx => "xlsx",
            OfficeFormat::Pptx => "pptx",
        }
    }
}

/// Static profile of one OOXML family.
#[derive(Debug, Clone)]
pub struct FormatProfile {
    pub format: OfficeFormat,
    /// Main document part (used as `required_main_part` for validation/rewrite).
    pub main_part: &'static str,
    /// Control parts every package of this family must carry.
    pub control_parts: &'static [&'static str],
    /// Part name patterns that carry user-visible text in V1 scope.
    pub text_part_patterns: &'static [&'static str],
}

const DOCX: FormatProfile = FormatProfile {
    format: OfficeFormat::Docx,
    main_part: "word/document.xml",
    control_parts: &["[Content_Types].xml", "_rels/.rels", "word/document.xml"],
    text_part_patterns: &[
        "word/document.xml",
        "word/header",
        "word/footer",
        "word/footnotes.xml",
        "word/endnotes.xml",
        "word/comments.xml",
    ],
};

const XLSX: FormatProfile = FormatProfile {
    format: OfficeFormat::Xlsx,
    main_part: "xl/workbook.xml",
    control_parts: &["[Content_Types].xml", "_rels/.rels", "xl/workbook.xml"],
    text_part_patterns: &[
        "xl/sharedStrings.xml",
        "xl/worksheets/sheet",
        "xl/comments",
        "xl/threadedComments/",
    ],
};

const PPTX: FormatProfile = FormatProfile {
    format: OfficeFormat::Pptx,
    main_part: "ppt/presentation.xml",
    control_parts: &["[Content_Types].xml", "_rels/.rels", "ppt/presentation.xml"],
    text_part_patterns: &[
        "ppt/slides/slide",
        "ppt/notesSlides/notesSlide",
        "ppt/slideLayouts/slideLayout",
        "ppt/slideMasters/slideMaster",
    ],
};

/// Detect the package family from its entry names.
pub fn detect_format(entry_names: &[String]) -> Option<OfficeFormat> {
    if entry_names.iter().any(|n| n == DOCX.main_part) {
        Some(OfficeFormat::Docx)
    } else if entry_names.iter().any(|n| n == XLSX.main_part) {
        Some(OfficeFormat::Xlsx)
    } else if entry_names.iter().any(|n| n == PPTX.main_part) {
        Some(OfficeFormat::Pptx)
    } else {
        None
    }
}

/// Static profile of a family.
pub fn profile_for(format: OfficeFormat) -> FormatProfile {
    match format {
        OfficeFormat::Docx => DOCX,
        OfficeFormat::Xlsx => XLSX,
        OfficeFormat::Pptx => PPTX,
    }
}

/// List every part of the package that is in V1 text scope.
/// Parts outside this list must be reported as `INCOMPLETE` carriers when they
/// may contain text (see `docs/OFFICE_ENGINE_TEST_PLAN.md` §1).
pub fn text_parts(format: OfficeFormat, entry_names: &[String]) -> Vec<String> {
    let profile = profile_for(format);
    let mut out: Vec<String> = entry_names
        .iter()
        .filter(|name| {
            !name.ends_with('/')
                && profile
                    .text_part_patterns
                    .iter()
                    .any(|pat| name.as_str() == *pat || name.starts_with(pat))
        })
        .cloned()
        .collect();
    out.sort();
    out
}

/// Parts that may carry text but are **not** processed in V1 (INCOMPLETE triggers).
pub fn known_unsupported_carriers(format: OfficeFormat, entry_names: &[String]) -> Vec<String> {
    let patterns: &[&str] = match format {
        OfficeFormat::Docx => &["word/embeddings/", "word/diagrams/", "word/drawings/"],
        OfficeFormat::Xlsx => &["xl/charts/", "xl/drawings/", "xl/embeddings/"],
        OfficeFormat::Pptx => &["ppt/charts/", "ppt/diagrams/", "ppt/embeddings/"],
    };
    let mut out: Vec<String> = entry_names
        .iter()
        .filter(|name| patterns.iter().any(|pat| name.starts_with(pat)))
        .cloned()
        .collect();
    out.sort();
    out
}
