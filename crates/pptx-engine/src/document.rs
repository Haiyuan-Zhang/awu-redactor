//! PPTX document lifecycle: extraction, replacement, validation and save.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
use ooxml_core::{detect_format, ensure_valid, validate_package, OfficeFormat, OoxmlPackage};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextReplacement};

use crate::error::{PptxError, Result};
use crate::metadata;
use crate::parts;
use crate::presentation;
use crate::runs::{self, ExtractedRuns};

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

#[derive(Debug, Clone)]
pub struct PptxExtraction {
    pub map: TextOffsetMap,
    pub report: ExtractionReport,
    pub(crate) inner: ExtractedRuns,
}

#[derive(Debug)]
pub struct PptxDocument {
    source: PathBuf,
    package: OoxmlPackage,
    extraction: Option<PptxExtraction>,
    modified_parts: HashMap<String, Vec<u8>>,
    applied_replacements: usize,
}

impl PptxDocument {
    pub fn path(&self) -> &Path {
        &self.source
    }

    pub fn extract_text_with_report(
        &self,
        options: &ExtractOptions,
    ) -> Result<(TextOffsetMap, ExtractionReport)> {
        let extraction = self.build_extraction(options)?;
        Ok((extraction.map.clone(), extraction.report.clone()))
    }

    pub fn extraction_report(&self) -> Option<&ExtractionReport> {
        self.extraction.as_ref().map(|e| &e.report)
    }

    pub fn applied_replacements(&self) -> usize {
        self.applied_replacements
    }

    fn build_extraction(&self, options: &ExtractOptions) -> Result<PptxExtraction> {
        let names: Vec<String> = self.package.entry_names().map(str::to_string).collect();
        if detect_format(&names) != Some(OfficeFormat::Pptx) {
            return Err(PptxError::NotPptx);
        }

        let infos = presentation::parse_parts(&self.package)?;
        let mut selected = Vec::new();
        let mut report = ExtractionReport::default();
        for info in infos {
            let xml = presentation::read_xml(&self.package, &info.name)?;
            let unsupported = detect_unsupported(&xml, &info.name);
            if unsupported.is_empty() {
                selected.push((info, xml));
            } else {
                report.incomplete.extend(unsupported);
            }
        }

        let mut inner = runs::extract(&selected)?;
        if options.include_metadata && self.package.contains_part("docProps/core.xml") {
            let part_name = "docProps/core.xml";
            let xml = presentation::read_xml(&self.package, part_name)?;
            let metadata_extraction = metadata::extract(inner.parts.len(), part_name, &xml)?;
            inner = combine_runs_metadata(inner, metadata_extraction)?;
        }

        for name in parts::known_incomplete_parts(&names) {
            report.incomplete.push(format!(
                "unsupported PPTX carrier `{name}` is not processed in V1"
            ));
        }

        Ok(PptxExtraction {
            map: inner.map.clone(),
            report,
            inner,
        })
    }

    fn ensure_extraction(&mut self) -> Result<&PptxExtraction> {
        if self.extraction.is_none() {
            self.extraction = Some(self.build_extraction(&ExtractOptions::default())?);
        }
        Ok(self
            .extraction
            .as_ref()
            .expect("extraction was initialized above"))
    }
}

impl OfficeDocument for PptxDocument {
    type Error = PptxError;

    fn open(path: &Path) -> Result<Self> {
        let package = OoxmlPackage::open(path)?;
        let names: Vec<String> = package.entry_names().map(str::to_string).collect();
        if detect_format(&names) != Some(OfficeFormat::Pptx) {
            return Err(PptxError::NotPptx);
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
        let extraction = self.ensure_extraction()?;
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
        let package_report = validate_package(&self.package, parts::MAIN_PART)?;
        let mut report = ValidationReport {
            errors: package_report.errors,
            warnings: package_report.warnings,
            incomplete: Vec::new(),
        };

        if let Ok(parts) = presentation::parse_parts(&self.package) {
            for info in parts {
                if let Ok(xml) = presentation::read_xml(&self.package, &info.name) {
                    report
                        .incomplete
                        .extend(detect_unsupported(&xml, &info.name));
                }
            }
        }
        for name in parts::known_incomplete_parts(&names) {
            report.incomplete.push(format!(
                "unsupported PPTX carrier `{name}` is not processed in V1"
            ));
        }
        Ok(report)
    }

    fn save(&mut self, output: &Path) -> Result<SaveReport> {
        if output.exists() {
            return Err(PptxError::TargetExists(output.to_path_buf()));
        }
        let mut changed_parts = ooxml_core::OoxmlRewriter::rewrite(
            &self.source,
            output,
            &self.modified_parts,
            parts::MAIN_PART,
        )
        .map_err(|error| match error {
            ooxml_core::OoxmlError::TargetExists(path) => PptxError::TargetExists(path),
            other => PptxError::Ooxml(other),
        })?;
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

fn combine_runs_metadata(
    mut run_extraction: ExtractedRuns,
    metadata_extraction: metadata::MetadataExtraction,
) -> Result<ExtractedRuns> {
    let offset = run_extraction.map.full_text.len();
    let mut full_text = run_extraction.map.full_text.clone();
    let mut spans = run_extraction.map.spans.clone();
    for mut span in metadata_extraction.map.spans {
        span.logical_start += offset;
        span.logical_end += offset;
        spans.push(span);
    }
    full_text.push_str(&metadata_extraction.map.full_text);
    let map = TextOffsetMap::try_new(TextMapFormat::Pptx, full_text, spans)?;
    run_extraction.parts.push(metadata_extraction.model);
    run_extraction
        .span_owners
        .extend(metadata_extraction.span_owners);
    Ok(ExtractedRuns {
        map,
        parts: run_extraction.parts,
        span_owners: run_extraction.span_owners,
    })
}

fn detect_unsupported(xml: &str, part_name: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                let qname = event.name().as_ref().to_vec();
                let raw = String::from_utf8_lossy(&qname);
                let local = raw.rsplit(':').next().unwrap_or(raw.as_ref());
                let label = match local {
                    "timing" | "anim" | "animEffect" | "animMotion" | "transition" => {
                        Some("animation/transition text is not processed in V1".to_string())
                    }
                    "video" | "audio" | "media" => {
                        Some("media text/OCR is not processed in V1".to_string())
                    }
                    "oleObj" => Some("embedded object text is not processed in V1".to_string()),
                    "hlinkClick" => Some("hyperlink targets are not processed in V1".to_string()),
                    _ => None,
                };
                if let Some(label) = label {
                    let message = format!("{part_name}: {label}");
                    if !found.contains(&message) {
                        found.push(message);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => {
                found.push(format!("{part_name}: XML parse error: {error}"));
                break;
            }
        }
    }
    found
}
