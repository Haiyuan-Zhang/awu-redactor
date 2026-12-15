//! OOXML package structure validation.

use crate::content_types::{ContentTypes, CONTENT_TYPES_PART, RELS_CONTENT_TYPE};
use crate::error::{OoxmlError, Result};
use crate::package::OoxmlPackage;
use crate::rels::{collect_rels, PACKAGE_RELS_PART};

/// Result of validating one package.
#[derive(Debug, Default, Clone)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationReport {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Validate package structure:
/// required control parts, content types, relationship targets and XML well-formedness.
pub fn validate_package(
    package: &OoxmlPackage,
    required_main_part: &str,
) -> Result<ValidationReport> {
    let mut report = ValidationReport::default();

    for required in [CONTENT_TYPES_PART, PACKAGE_RELS_PART, required_main_part] {
        if !package.contains_part(required) {
            report
                .errors
                .push(format!("missing required package part: {required}"));
        }
    }
    if !report.errors.is_empty() {
        return Ok(report);
    }

    // Content types must cover the main part.
    let ct_bytes = package.read_part(CONTENT_TYPES_PART)?;
    let content_types = match ContentTypes::parse(&ct_bytes) {
        Ok(ct) => ct,
        Err(e) => {
            report.errors.push(e.to_string());
            return Ok(report);
        }
    };
    if content_types.content_type_for(required_main_part).is_none() {
        report.errors.push(format!(
            "no content type declared for main part `{required_main_part}`"
        ));
    }

    // Relationships: parse and check internal targets exist.
    let names: Vec<String> = package.entry_names().map(|s| s.to_string()).collect();
    let rels_map = collect_rels(&names, |name| package.read_part(name))?;
    for (rels_part, rels) in &rels_map {
        for target in rels.resolved_targets(rels_part) {
            if !package.contains_part(&target) {
                report.errors.push(format!(
                    "relationship in `{rels_part}` points to missing part `{target}`"
                ));
            }
        }
    }
    if let Some(root_rels) = rels_map.get(PACKAGE_RELS_PART) {
        if root_rels.rels.is_empty() {
            report
                .warnings
                .push("package has no root relationships".to_string());
        }
        for rel in &root_rels.rels {
            if rel.rel_type.is_empty() {
                report
                    .warnings
                    .push(format!("root relationship `{}` has no Type", rel.id));
            }
        }
    } else {
        report.errors.push(format!("missing {PACKAGE_RELS_PART}"));
    }

    // XML well-formedness of every XML part.
    for name in &names {
        if !(name.ends_with(".xml") || name.ends_with(".rels")) {
            continue;
        }
        let bytes = package.read_part(name)?;
        match crate::xml_text::decode_xml_text(name, &bytes) {
            Ok(text) => {
                if let Err(e) = roxmltree::Document::parse(&text) {
                    report
                        .errors
                        .push(format!("malformed XML in `{name}`: {e}"));
                }
            }
            Err(e) => {
                report
                    .errors
                    .push(format!("undecodable XML part `{name}`: {e}"));
            }
        }
    }

    // The relationships content type should be declared by a Default or Override.
    if content_types.content_type_for("_rels/.rels").is_none() {
        let has_default = content_types
            .defaults()
            .values()
            .any(|v| v == RELS_CONTENT_TYPE);
        if !has_default {
            report
                .warnings
                .push("relationships content type not declared in [Content_Types].xml".to_string());
        }
    }

    Ok(report)
}

/// Validate and fail on any structural error (used before persisting a rewrite).
pub fn ensure_valid(package: &OoxmlPackage, required_main_part: &str) -> Result<()> {
    let report = validate_package(package, required_main_part)?;
    if report.is_valid() {
        Ok(())
    } else {
        Err(OoxmlError::InvalidStructure(report.errors.join("; ")))
    }
}
