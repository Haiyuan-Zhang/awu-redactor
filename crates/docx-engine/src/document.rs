//! DOCX document lifecycle: extraction, replacement planning, validation and save.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
use ooxml_core::{detect_format, ensure_valid, validate_package, OfficeFormat, OoxmlPackage};
use text_mapping_engine::{TextOffsetMap, TextReplacement};

use crate::error::{DocxError, Result};
use crate::parts;
use crate::revisions;
use crate::runs;

/// Extraction issues that must not be silently treated as complete.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractionReport {
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
}

impl ExtractionReport {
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

/// Extracted DOCX text map plus the raw run model used for safe write-back.
#[derive(Debug, Clone)]
pub struct DocxExtraction {
    pub map: TextOffsetMap,
    pub report: ExtractionReport,
    pub(crate) inner: runs::ExtractedRuns,
}

/// Native DOCX engine state.
#[derive(Debug)]
pub struct DocxDocument {
    source: PathBuf,
    package: OoxmlPackage,
    extraction: Option<DocxExtraction>,
    modified_parts: HashMap<String, Vec<u8>>,
    applied_replacements: usize,
}

impl DocxDocument {
    pub fn path(&self) -> &Path {
        &self.source
    }

    /// Extract text and return the strict coverage report alongside the map.
    pub fn extract_text_with_report(
        &self,
        options: &ExtractOptions,
    ) -> Result<(TextOffsetMap, ExtractionReport)> {
        let extraction = self.build_extraction(options)?;
        Ok((extraction.map.clone(), extraction.report.clone()))
    }

    fn build_extraction(&self, options: &ExtractOptions) -> Result<DocxExtraction> {
        let names: Vec<String> = self.package.entry_names().map(str::to_string).collect();
        if !names.iter().any(|name| name == parts::MAIN_PART) {
            return Err(DocxError::NotDocx);
        }

        let mut report = ExtractionReport::default();
        let mut selected = Vec::new();
        for name in parts::text_parts(&names) {
            let include = name == parts::MAIN_PART
                || name == "word/numbering.xml"
                || name == "word/glossary/document.xml"
                || (options.include_headers
                    && (name.starts_with("word/header")
                        || name.starts_with("word/footer")
                        || name == "word/footnotes.xml"
                        || name == "word/endnotes.xml"))
                || (options.include_comments && name == "word/comments.xml");
            if !include {
                continue;
            }

            let bytes = self.package.read_part(&name)?;
            let xml = ooxml_core::xml_text::decode_xml_text(&name, &bytes).map_err(|error| {
                DocxError::Xml {
                    part: name.clone(),
                    message: error.to_string(),
                }
            })?;
            let unsupported = revisions::detect_unsupported(&xml, &name);
            if unsupported.is_empty() {
                selected.push((name, xml));
            } else {
                report.incomplete.extend(unsupported);
            }
        }

        if options.include_metadata && self.package.contains_part("docProps/core.xml") {
            let name = "docProps/core.xml".to_string();
            let bytes = self.package.read_part(&name)?;
            let xml = ooxml_core::xml_text::decode_xml_text(&name, &bytes).map_err(|error| {
                DocxError::Xml {
                    part: name.clone(),
                    message: error.to_string(),
                }
            })?;
            selected.push((name, xml));
        }

        for name in parts::known_incomplete_parts(&names) {
            report.incomplete.push(format!(
                "unsupported DOCX carrier `{name}` is not processed in V1"
            ));
        }

        let inner = runs::extract(&selected)?;
        let map = inner.map.clone();
        Ok(DocxExtraction { map, report, inner })
    }

    fn ensure_extraction(&mut self, options: &ExtractOptions) -> Result<&DocxExtraction> {
        if self.extraction.is_none() {
            self.extraction = Some(self.build_extraction(options)?);
        }
        Ok(self
            .extraction
            .as_ref()
            .expect("extraction was initialized above"))
    }

    /// The last extraction report, if extraction has been performed.
    pub fn extraction_report(&self) -> Option<&ExtractionReport> {
        self.extraction.as_ref().map(|e| &e.report)
    }

    /// Number of logical replacements applied in memory.
    pub fn applied_replacements(&self) -> usize {
        self.applied_replacements
    }
}

impl OfficeDocument for DocxDocument {
    type Error = DocxError;

    fn open(path: &Path) -> Result<Self> {
        let package = OoxmlPackage::open(path)?;
        let names: Vec<String> = package.entry_names().map(str::to_string).collect();
        if detect_format(&names) != Some(OfficeFormat::Docx) {
            return Err(DocxError::NotDocx);
        }
        ensure_valid(&package, parts::MAIN_PART)?;
        Ok(Self {
            source: path.to_path_buf(),
            package,
            extraction: None,
            modified_parts: HashMap::new(),
            applied_replacements: 0,
        })
    }

    fn extract_text(&self, options: &ExtractOptions) -> Result<TextOffsetMap> {
        Ok(self.extract_text_with_report(options)?.0)
    }

    fn apply_replacements(&mut self, replacements: &[TextReplacement]) -> Result<ApplyReport> {
        let options = ExtractOptions::default();
        let extraction = self.ensure_extraction(&options)?;
        let changed = runs::rewrite_replacements(&extraction.inner, replacements)?;
        let mut report = ApplyReport {
            replacement_count: replacements.len(),
            changed_parts: changed.keys().cloned().collect(),
            warnings: extraction.report.warnings.clone(),
            incomplete: extraction.report.incomplete.clone(),
        };
        report.changed_parts.sort();
        self.modified_parts.extend(changed);
        self.applied_replacements += replacements.len();
        Ok(report)
    }

    fn validate(&self) -> Result<ValidationReport> {
        let names: Vec<String> = self.package.entry_names().map(str::to_string).collect();
        let mut package_report = validate_package(&self.package, parts::MAIN_PART)?;
        let mut report = ValidationReport {
            errors: std::mem::take(&mut package_report.errors),
            warnings: std::mem::take(&mut package_report.warnings),
            incomplete: Vec::new(),
        };

        for name in parts::known_incomplete_parts(&names) {
            report.incomplete.push(format!(
                "unsupported DOCX carrier `{name}` is not processed in V1"
            ));
        }
        for name in parts::text_parts(&names) {
            let bytes = self.package.read_part(&name)?;
            let xml = ooxml_core::xml_text::decode_xml_text(&name, &bytes).map_err(|error| {
                DocxError::Xml {
                    part: name.clone(),
                    message: error.to_string(),
                }
            })?;
            report
                .incomplete
                .extend(revisions::detect_unsupported(&xml, &name));
        }
        if self.package.contains_part("docProps/core.xml") {
            let name = "docProps/core.xml";
            let bytes = self.package.read_part(name)?;
            let xml = ooxml_core::xml_text::decode_xml_text(name, &bytes).map_err(|error| {
                DocxError::Xml {
                    part: name.to_string(),
                    message: error.to_string(),
                }
            })?;
            let mut sources = Vec::new();
            let mut owners = Vec::new();
            if let Err(error) =
                crate::metadata::extract_part(0, name, &xml, &mut sources, &mut owners)
            {
                report.errors.push(error.to_string());
            }
        }
        Ok(report)
    }

    fn save(&mut self, output: &Path) -> Result<SaveReport> {
        if output.exists() {
            return Err(DocxError::TargetExists(output.to_path_buf()));
        }
        let changed_parts = ooxml_core::OoxmlRewriter::rewrite(
            &self.source,
            output,
            &self.modified_parts,
            parts::MAIN_PART,
        )
        .map_err(|error| match error {
            ooxml_core::OoxmlError::TargetExists(path) => DocxError::TargetExists(path),
            other => DocxError::Ooxml(other),
        })?;
        let mut changed_parts = changed_parts;
        changed_parts.sort();
        Ok(SaveReport {
            output: output.to_path_buf(),
            changed_parts,
            preserved_part_count: self
                .package
                .entries()
                .len()
                .saturating_sub(self.modified_parts.len()),
        })
    }
}
