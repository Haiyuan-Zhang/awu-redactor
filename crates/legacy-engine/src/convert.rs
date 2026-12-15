use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use docx_engine::{DocxDocument, OfficeDocument as DocxOfficeDocument};
use office_engine::ExtractOptions as OfficeExtractOptions;
use ooxml_core::{ensure_valid, OoxmlPackage};
use xlsx_engine::{OfficeDocument as XlsxOfficeDocument, XlsxDocument};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::error::{LegacyError, Result};
use crate::extract::inspect_streams;
use crate::report::{LegacyConversionReport, LegacyFormat, LegacyTextExtraction};

pub struct LegacyDocument {
    source: PathBuf,
    format: LegacyFormat,
}

impl LegacyDocument {
    pub fn open(path: &Path) -> Result<Self> {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let format = match extension.as_str() {
            "doc" => LegacyFormat::Doc,
            "xls" => LegacyFormat::Xls,
            _ => return Err(LegacyError::UnsupportedFormat(extension)),
        };
        let mut signature = [0u8; 8];
        let mut file = File::open(path)?;
        std::io::Read::read_exact(&mut file, &mut signature)?;
        if signature != [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            return Err(LegacyError::NotLegacy(path.to_path_buf()));
        }
        Ok(Self {
            source: path.to_path_buf(),
            format,
        })
    }

    pub fn format(&self) -> LegacyFormat {
        self.format
    }

    pub fn extract_legacy_text(&self) -> Result<LegacyTextExtraction> {
        let streams = inspect_streams(&self.source, self.format)?;
        Ok(LegacyTextExtraction {
            stream_names: streams.names,
            text: normalize_text(&streams.text),
            warnings: streams.warnings,
        })
    }

    pub fn convert_to_ooxml(&self, output: &Path) -> Result<LegacyConversionReport> {
        if output.exists() {
            return Err(LegacyError::TargetExists(output.to_path_buf()));
        }
        let expected_extension = self.format.output_format();
        if output.extension().and_then(|value| value.to_str()) != Some(expected_extension) {
            return Err(LegacyError::InvalidOutputExtension);
        }
        let streams = inspect_streams(&self.source, self.format)?;
        let legacy_text = normalize_text(&streams.text);
        let converted_text = match self.format {
            LegacyFormat::Doc => {
                write_docx(output, &legacy_text)?;
                extract_docx_text(output)?
            }
            LegacyFormat::Xls => {
                write_xlsx(output, &legacy_text)?;
                extract_xlsx_text(output)?
            }
        };
        let converted_text = normalize_text(&converted_text);
        let mut warnings = streams.warnings.clone();
        if comparable_text(&legacy_text) != comparable_text(&converted_text) {
            warnings.push(
                "legacy text and upgraded OOXML text differ after text-level conversion"
                    .to_string(),
            );
        }
        warnings.push("legacy formatting, layout and binary structures are not preserved by the minimal converter".to_string());
        let dropped_carriers = dropped_carriers(self.format, &streams.names);
        let incomplete = vec![
            "legacy binary carriers were upgraded text-only and cannot be fully verified"
                .to_string(),
        ];
        Ok(LegacyConversionReport {
            input_format: self.format,
            output_format: expected_extension,
            format_upgraded: true,
            conversion_engine: "minimal-cfb-text-v1".to_string(),
            legacy_text,
            converted_text,
            dropped_carriers,
            warnings,
            incomplete,
        })
    }
}

fn dropped_carriers(format: LegacyFormat, stream_names: &[String]) -> Vec<String> {
    let mut out = vec![
        "legacy formatting/layout".to_string(),
        "binary revision/history structures".to_string(),
    ];
    match format {
        LegacyFormat::Doc => {
            out.push("headers/footers/text boxes/field codes".to_string());
            out.push("embedded objects and image OCR".to_string());
        }
        LegacyFormat::Xls => {
            out.push("formulas and calculated display results".to_string());
            out.push("charts/drawings/pivot tables/macros".to_string());
            out.push("embedded objects and image OCR".to_string());
        }
    }
    for name in stream_names {
        if matches!(
            name.as_str(),
            "ObjectPool" | "Data" | "Pictures" | "Macros" | "_VBA_PROJECT_CUR"
        ) {
            out.push(format!("legacy stream `{name}`"));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn normalize_text(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn comparable_text(text: &str) -> String {
    text.chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

fn write_docx(path: &Path, text: &str) -> Result<()> {
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
    )?;
    zip.start_file("_rels/.rels", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
    )?;
    zip.start_file("word/document.xml", options)?;
    let body = text
        .lines()
        .map(|line| format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", escape_xml(line)))
        .collect::<String>();
    zip.write_all(
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}</w:body></w:document>"
        )
        .as_bytes(),
    )?;
    zip.finish()?;
    Ok(())
}

fn write_xlsx(path: &Path, text: &str) -> Result<()> {
    let file = File::create(path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
    )?;
    zip.start_file("_rels/.rels", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
    )?;
    zip.start_file("xl/_rels/workbook.xml.rels", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
    )?;
    zip.start_file("xl/workbook.xml", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Legacy" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
    )?;
    zip.start_file("xl/worksheets/sheet1.xml", options)?;
    let rows = text
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let row = index + 1;
            format!(
                "<row r=\"{row}\"><c r=\"A{row}\" t=\"inlineStr\"><is><t>{}</t></is></c></row>",
                escape_xml(line)
            )
        })
        .collect::<String>();
    zip.write_all(
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>{rows}</sheetData></worksheet>"
        )
        .as_bytes(),
    )?;
    zip.finish()?;
    Ok(())
}

fn extract_docx_text(path: &Path) -> Result<String> {
    let package =
        OoxmlPackage::open(path).map_err(|error| LegacyError::Conversion(error.to_string()))?;
    ensure_valid(&package, "word/document.xml")
        .map_err(|error| LegacyError::Conversion(error.to_string()))?;
    let document: DocxDocument = DocxOfficeDocument::open(path)
        .map_err(|error: docx_engine::DocxError| LegacyError::Conversion(error.to_string()))?;
    let (map, _) = document
        .extract_text_with_report(&OfficeExtractOptions::default())
        .map_err(|error: docx_engine::DocxError| LegacyError::Conversion(error.to_string()))?;
    Ok(map.full_text)
}

fn extract_xlsx_text(path: &Path) -> Result<String> {
    let package =
        OoxmlPackage::open(path).map_err(|error| LegacyError::Conversion(error.to_string()))?;
    ensure_valid(&package, "xl/workbook.xml")
        .map_err(|error| LegacyError::Conversion(error.to_string()))?;
    let document: XlsxDocument = XlsxOfficeDocument::open(path)
        .map_err(|error: xlsx_engine::XlsxError| LegacyError::Conversion(error.to_string()))?;
    let (map, _) = document
        .extract_text_with_report(&OfficeExtractOptions::default())
        .map_err(|error: xlsx_engine::XlsxError| LegacyError::Conversion(error.to_string()))?;
    Ok(map.full_text)
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "\u{0026}amp;")
        .replace('<', "\u{003c}lt;")
        .replace('>', "\u{003e}gt;")
        .replace('"', "\u{0022}quot;")
        .replace('\'', "\u{0027}apos;")
}
