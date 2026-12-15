//! XLSX document lifecycle: extraction, replacement, validation and save.

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use office_engine::{
    ApplyReport, EngineStatus, ExtractOptions, OfficeDocument, SaveReport, ValidationReport,
};
use ooxml_core::{detect_format, ensure_valid, validate_package, OfficeFormat, OoxmlPackage};
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextReplacement};

use crate::cells::{self, ExtractedXlsx};
use crate::comments;
use crate::error::{Result, XlsxError};
use crate::metadata;
use crate::parts;
use crate::shared_strings::SharedStrings;
use crate::workbook;
use ooxml_core::rels::{rels_part_for, resolve_target, Relationships};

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
pub struct XlsxExtraction {
    pub map: TextOffsetMap,
    pub report: ExtractionReport,
    pub(crate) inner: ExtractedXlsx,
}

#[derive(Debug)]
pub struct XlsxDocument {
    source: PathBuf,
    package: OoxmlPackage,
    extraction: Option<XlsxExtraction>,
    modified_parts: HashMap<String, Vec<u8>>,
    applied_replacements: usize,
}

impl XlsxDocument {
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

    fn build_extraction(&self, options: &ExtractOptions) -> Result<XlsxExtraction> {
        let names: Vec<String> = self.package.entry_names().map(str::to_string).collect();
        if detect_format(&names) != Some(OfficeFormat::Xlsx) {
            return Err(XlsxError::NotXlsx);
        }

        let sheets = workbook::parse_sheets(&self.package)?;
        let sheet_xmls = sheets
            .iter()
            .map(|sheet| workbook::read_xml(&self.package, &sheet.part_name))
            .collect::<Result<Vec<_>>>()?;
        let shared_strings = if self.package.contains_part(parts::SHARED_STRINGS_PART) {
            let xml = workbook::read_xml(&self.package, parts::SHARED_STRINGS_PART)?;
            Some(SharedStrings::parse(parts::SHARED_STRINGS_PART, &xml)?)
        } else {
            None
        };

        let workbook_xml = workbook::read_xml(&self.package, parts::MAIN_PART)?;
        let cell_extraction = cells::extract(&sheets, &sheet_xmls, shared_strings)?;
        let mut xml_issues = parts::known_incomplete_xml(&workbook_xml, parts::MAIN_PART);
        for (sheet, xml) in sheets.iter().zip(&sheet_xmls) {
            xml_issues.extend(parts::known_incomplete_xml(xml, &sheet.part_name));
        }
        let comment_parts = self.read_comment_parts(&sheets)?;
        let comment_extraction = comments::extract(cell_extraction.sheets.len(), &comment_parts)?;
        let mut support_issues = xml_issues;
        support_issues.extend(comment_extraction.incomplete.clone());
        let mut inner = combine_extractions(cell_extraction, comment_extraction)?;
        if options.include_metadata && self.package.contains_part("docProps/core.xml") {
            let part_name = "docProps/core.xml";
            let xml = workbook::read_xml(&self.package, part_name)?;
            let metadata_extraction = metadata::extract(inner.sheets.len(), part_name, &xml)?;
            support_issues.extend(metadata_extraction.incomplete.clone());
            inner = combine_extractions(inner, metadata_extraction)?;
        }
        let mut report = ExtractionReport::default();
        for name in parts::known_incomplete_parts(&names) {
            report.incomplete.push(format!(
                "unsupported XLSX carrier `{name}` is not processed in V1"
            ));
        }
        for issue in &support_issues {
            report.incomplete.push(issue.clone());
        }
        for sheet in &inner.sheets {
            for formula in &sheet.formulas {
                report.incomplete.push(format!(
                    "formula cell is read-only and not fully verified: {formula}"
                ));
            }
        }

        Ok(XlsxExtraction {
            map: inner.map.clone(),
            report,
            inner,
        })
    }

    fn read_comment_parts(
        &self,
        sheets: &[workbook::SheetInfo],
    ) -> Result<Vec<(String, String, String)>> {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for sheet in sheets {
            let rels_part = rels_part_for(&sheet.part_name);
            if !self.package.contains_part(&rels_part) {
                continue;
            }
            let rels = Relationships::parse(&rels_part, &self.package.read_part(&rels_part)?)?;
            for rel in rels
                .rels
                .iter()
                .filter(|rel| rel.rel_type.ends_with("/comments"))
            {
                let part_name = resolve_target(&sheet.part_name, &rel.target);
                if !seen.insert(part_name.clone()) || !self.package.contains_part(&part_name) {
                    continue;
                }
                let xml = workbook::read_xml(&self.package, &part_name)?;
                out.push((part_name, sheet.name.clone(), xml));
            }
        }
        Ok(out)
    }

    fn ensure_extraction(&mut self) -> Result<&XlsxExtraction> {
        if self.extraction.is_none() {
            self.extraction = Some(self.build_extraction(&ExtractOptions::default())?);
        }
        Ok(self
            .extraction
            .as_ref()
            .expect("extraction was initialized above"))
    }
}

fn combine_extractions(
    cell_extraction: ExtractedXlsx,
    comment_extraction: comments::SupportingExtraction,
) -> Result<ExtractedXlsx> {
    let offset = cell_extraction.map.full_text.len();
    let mut full_text = cell_extraction.map.full_text.clone();
    let mut spans = cell_extraction.map.spans.clone();
    for mut span in comment_extraction.map.spans {
        span.logical_start += offset;
        span.logical_end += offset;
        spans.push(span);
    }
    full_text.push_str(&comment_extraction.map.full_text);
    let map = TextOffsetMap::try_new(TextMapFormat::Xlsx, full_text, spans)?;
    let mut sheets = cell_extraction.sheets;
    sheets.extend(comment_extraction.models);
    let mut span_owners = cell_extraction.span_owners;
    span_owners.extend(comment_extraction.span_owners);
    Ok(ExtractedXlsx {
        map,
        shared_strings: cell_extraction.shared_strings,
        sheets,
        span_owners,
    })
}

impl OfficeDocument for XlsxDocument {
    type Error = XlsxError;

    fn open(path: &Path) -> Result<Self> {
        let package = OoxmlPackage::open(path)?;
        let names: Vec<String> = package.entry_names().map(str::to_string).collect();
        if detect_format(&names) != Some(OfficeFormat::Xlsx) {
            return Err(XlsxError::NotXlsx);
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
        extraction.inner.map.plan_replacements(replacements)?;
        let formula_ranges: Vec<Range<usize>> = extraction
            .inner
            .map
            .spans
            .iter()
            .filter(|span| span.element_type == "formula-literal")
            .map(|span| span.logical_start..span.logical_end)
            .collect();
        let mut safe_replacements = Vec::new();
        let mut formula_hits = Vec::new();
        for replacement in replacements {
            if formula_ranges
                .iter()
                .any(|range| ranges_intersect(&replacement.range, range))
            {
                formula_hits.push(replacement);
            } else {
                safe_replacements.push(replacement.clone());
            }
        }
        let changed = cells::rewrite_replacements(&extraction.inner, &safe_replacements)?;
        let mut report = ApplyReport {
            replacement_count: replacements.len(),
            changed_parts: changed.keys().cloned().collect(),
            warnings: extraction.report.warnings.clone(),
            incomplete: extraction.report.incomplete.clone(),
        };
        for replacement in formula_hits {
            report.incomplete.push(format!(
                "replacement intersects read-only formula literal at {}..{}",
                replacement.range.start, replacement.range.end
            ));
        }
        report.changed_parts.sort();
        self.modified_parts.extend(changed);
        self.applied_replacements += replacements.len();
        Ok(report)
    }

    fn validate(&self) -> Result<ValidationReport> {
        let package_report = validate_package(&self.package, parts::MAIN_PART)?;
        let mut report = ValidationReport {
            errors: package_report.errors,
            warnings: package_report.warnings,
            incomplete: Vec::new(),
        };
        if let Ok(extraction) = self.build_extraction(&ExtractOptions::default()) {
            report.incomplete.extend(extraction.report.incomplete);
        } else {
            report
                .incomplete
                .push("cell extraction could not be completed".to_string());
        }
        Ok(report)
    }

    fn save(&mut self, output: &Path) -> Result<SaveReport> {
        if output.exists() {
            return Err(XlsxError::TargetExists(output.to_path_buf()));
        }
        let mut changed_parts = ooxml_core::OoxmlRewriter::rewrite(
            &self.source,
            output,
            &self.modified_parts,
            parts::MAIN_PART,
        )
        .map_err(|error| match error {
            ooxml_core::OoxmlError::TargetExists(path) => XlsxError::TargetExists(path),
            other => XlsxError::Ooxml(other),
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

fn ranges_intersect(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}
