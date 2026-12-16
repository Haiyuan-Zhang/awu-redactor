use std::path::{Path, PathBuf};

use docx_engine::{DocxDocument, OfficeDocument as DocxOfficeDocument};
use legacy_engine::LegacyDocument;
use office_engine::{EngineStatus, ExtractOptions};
use pptx_engine::{OfficeDocument as PptxOfficeDocument, PptxDocument};
use xlsx_engine::{OfficeDocument as XlsxOfficeDocument, XlsxDocument};

use crate::engine::{RedactionEngine, ScanResult};
use crate::report::{BatchReport, FileReport, FileStatus};

pub fn process_batch(
    inputs: &[PathBuf],
    output_dir: &Path,
    mut engine: RedactionEngine<'_>,
) -> BatchReport {
    let mut report = BatchReport::default();
    for input in inputs {
        report
            .files
            .push(process_path(input, output_dir, &mut engine));
    }
    report
}

pub fn process_path(
    input: &Path,
    output_dir: &Path,
    engine: &mut RedactionEngine<'_>,
) -> FileReport {
    match input
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "docx" => process_docx(input, output_dir, engine),
        "xlsx" => process_xlsx(input, output_dir, engine),
        "pptx" => process_pptx(input, output_dir, engine),
        "doc" | "xls" => process_legacy(input, output_dir, engine),
        _ => error_report(input, output_dir, "unsupported input extension"),
    }
}

pub fn process_docx(
    input: &Path,
    output_dir: &Path,
    engine: &mut RedactionEngine<'_>,
) -> FileReport {
    let output = output_path(input, output_dir, "docx");
    if output.exists() {
        return error_report(input, &output, "target already exists");
    }
    let mut document: DocxDocument = match <DocxDocument as DocxOfficeDocument>::open(input) {
        Ok(document) => document,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let (map, extraction) = match document.extract_text_with_report(&ExtractOptions::default()) {
        Ok(value) => value,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let scan = match engine.scan_text(&map.full_text) {
        Ok(scan) => scan,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let apply = match document.apply_replacements(&scan.replacements) {
        Ok(report) => report,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    if let Err(error) = document.save(&output) {
        return error_report(input, &output, &error.to_string());
    }
    finish_report(
        input,
        output.clone(),
        scan,
        extraction.status(),
        apply.status(),
        || {
            <DocxDocument as DocxOfficeDocument>::open(&output)
                .map_err(|error| error.to_string())
                .and_then(|document| {
                    document
                        .extract_text_with_report(&ExtractOptions::default())
                        .map_err(|error| error.to_string())
                        .and_then(|(map, _)| {
                            engine
                                .scan_text(&map.full_text)
                                .map_err(|error| error.to_string())
                        })
                })
        },
    )
}

pub fn process_xlsx(
    input: &Path,
    output_dir: &Path,
    engine: &mut RedactionEngine<'_>,
) -> FileReport {
    let output = output_path(input, output_dir, "xlsx");
    if output.exists() {
        return error_report(input, &output, "target already exists");
    }
    let mut document: XlsxDocument = match <XlsxDocument as XlsxOfficeDocument>::open(input) {
        Ok(document) => document,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let (map, extraction) = match document.extract_text_with_report(&ExtractOptions::default()) {
        Ok(value) => value,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let scan = match engine.scan_text(&map.full_text) {
        Ok(scan) => scan,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let apply = match document.apply_replacements(&scan.replacements) {
        Ok(report) => report,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    if let Err(error) = document.save(&output) {
        return error_report(input, &output, &error.to_string());
    }
    finish_report(
        input,
        output.clone(),
        scan,
        extraction.status(),
        apply.status(),
        || {
            <XlsxDocument as XlsxOfficeDocument>::open(&output)
                .map_err(|error| error.to_string())
                .and_then(|document| {
                    document
                        .extract_text_with_report(&ExtractOptions::default())
                        .map_err(|error| error.to_string())
                        .and_then(|(map, _)| {
                            engine
                                .scan_text(&map.full_text)
                                .map_err(|error| error.to_string())
                        })
                })
        },
    )
}

pub fn process_pptx(
    input: &Path,
    output_dir: &Path,
    engine: &mut RedactionEngine<'_>,
) -> FileReport {
    let output = output_path(input, output_dir, "pptx");
    if output.exists() {
        return error_report(input, &output, "target already exists");
    }
    let mut document: PptxDocument = match <PptxDocument as PptxOfficeDocument>::open(input) {
        Ok(document) => document,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let (map, extraction) = match document.extract_text_with_report(&ExtractOptions::default()) {
        Ok(value) => value,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let scan = match engine.scan_text(&map.full_text) {
        Ok(scan) => scan,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    let apply = match document.apply_replacements(&scan.replacements) {
        Ok(report) => report,
        Err(error) => return error_report(input, &output, &error.to_string()),
    };
    if let Err(error) = document.save(&output) {
        return error_report(input, &output, &error.to_string());
    }
    finish_report(
        input,
        output.clone(),
        scan,
        extraction.status(),
        apply.status(),
        || {
            <PptxDocument as PptxOfficeDocument>::open(&output)
                .map_err(|error| error.to_string())
                .and_then(|document| {
                    document
                        .extract_text_with_report(&ExtractOptions::default())
                        .map_err(|error| error.to_string())
                        .and_then(|(map, _)| {
                            engine
                                .scan_text(&map.full_text)
                                .map_err(|error| error.to_string())
                        })
                })
        },
    )
}

fn process_legacy(input: &Path, output_dir: &Path, engine: &mut RedactionEngine<'_>) -> FileReport {
    let temp = match tempfile::tempdir() {
        Ok(temp) => temp,
        Err(error) => return error_report(input, output_dir, &error.to_string()),
    };
    let (converted, output_extension) = match input
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
    {
        "doc" => (temp.path().join("converted.docx"), "docx"),
        "xls" => (temp.path().join("converted.xlsx"), "xlsx"),
        _ => return error_report(input, output_dir, "unsupported legacy extension"),
    };
    let legacy = match LegacyDocument::open(input) {
        Ok(document) => document,
        Err(error) => return error_report(input, output_dir, &error.to_string()),
    };
    if let Err(error) = legacy.convert_to_ooxml(&converted) {
        return error_report(input, output_dir, &error.to_string());
    }
    let mut report = if output_extension == "docx" {
        process_docx(&converted, output_dir, engine)
    } else {
        process_xlsx(&converted, output_dir, engine)
    };
    report.input = input.display().to_string();
    report
        .warnings
        .push("legacy input upgraded before redaction".to_string());
    report
}

fn finish_report(
    input: &Path,
    output: PathBuf,
    scan: ScanResult,
    extraction_status: EngineStatus,
    apply_status: EngineStatus,
    second_pass: impl FnOnce() -> Result<ScanResult, String>,
) -> FileReport {
    let mut incomplete = scan.incomplete.clone();
    if extraction_status == EngineStatus::Incomplete {
        incomplete.push("document extraction reported incomplete carriers".to_string());
    }
    if apply_status == EngineStatus::Incomplete {
        incomplete.push("replacement application reported incomplete carriers".to_string());
    }
    match second_pass() {
        Ok(scan) => {
            let remaining = scan.entities.iter().any(|entity| {
                !scan
                    .masked_entities
                    .iter()
                    .any(|masked| entity.text.contains(&masked.masked))
            });
            if remaining {
                incomplete.push("second-pass scan found remaining entities".to_string());
            }
            incomplete.extend(scan.incomplete);
        }
        Err(error) => incomplete.push(format!("second-pass scan failed: {error}")),
    }
    let status = if !incomplete.is_empty()
        || extraction_status == EngineStatus::Incomplete
        || apply_status == EngineStatus::Incomplete
    {
        FileStatus::Incomplete
    } else if extraction_status == EngineStatus::Warning || apply_status == EngineStatus::Warning {
        FileStatus::Warning
    } else {
        FileStatus::Pass
    };
    FileReport {
        input: input.display().to_string(),
        output: output.display().to_string(),
        status,
        entities: scan.masked_entities,
        replacement_count: scan.replacements.len(),
        warnings: scan.warnings,
        incomplete,
        errors: Vec::new(),
    }
}

fn output_path(input: &Path, output_dir: &Path, extension: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_string());
    output_dir.join(format!("{stem}.{extension}"))
}

fn error_report(input: &Path, output: &Path, error: &str) -> FileReport {
    FileReport {
        input: input.display().to_string(),
        output: output.display().to_string(),
        status: FileStatus::Error,
        entities: Vec::new(),
        replacement_count: 0,
        warnings: Vec::new(),
        incomplete: Vec::new(),
        errors: vec![error.to_string()],
    }
}
