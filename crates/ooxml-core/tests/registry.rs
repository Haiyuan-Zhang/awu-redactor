//! Tests for format registry, UTF-16 XML decoding and xlsx/pptx packages.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use ooxml_core::{
    detect_format, known_unsupported_carriers, profile_for, text_parts, validate_package,
    xml_text::decode_xml_text, OfficeFormat, OoxmlPackage,
};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn tmp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ooxml-core-registry-{name}-{}", std::process::id()))
}

fn content_types_xml(main_part: &str, main_type: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/{main_part}" ContentType="{main_type}"/>
</Types>"#
    )
}

fn root_rels_xml(main_part: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="{main_part}"/>
</Relationships>"#
    )
}

/// Build a minimal valid package of any family.
fn build_package(
    path: &Path,
    main_part: &str,
    main_type: &str,
    body: &str,
    extra: &[(&str, &str)],
) {
    let file = File::create(path).unwrap();
    let mut writer = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();
    writer.start_file("[Content_Types].xml", opts).unwrap();
    writer
        .write_all(content_types_xml(main_part, main_type).as_bytes())
        .unwrap();
    writer.start_file("_rels/.rels", opts).unwrap();
    writer
        .write_all(root_rels_xml(main_part).as_bytes())
        .unwrap();
    writer.start_file(main_part, opts).unwrap();
    writer.write_all(body.as_bytes()).unwrap();
    for (name, content) in extra {
        writer.start_file(*name, opts).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
}

const XLSX_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";
const PPTX_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";

#[test]
fn detect_format_and_profiles() {
    let names: Vec<String> = ["[Content_Types].xml", "word/document.xml"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(detect_format(&names), Some(OfficeFormat::Docx));
    assert_eq!(
        profile_for(OfficeFormat::Docx).main_part,
        "word/document.xml"
    );

    let xlsx: Vec<String> = ["xl/workbook.xml"].iter().map(|s| s.to_string()).collect();
    assert_eq!(detect_format(&xlsx), Some(OfficeFormat::Xlsx));
    let pptx: Vec<String> = ["ppt/presentation.xml"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(detect_format(&pptx), Some(OfficeFormat::Pptx));
    let unknown: Vec<String> = ["foo.xml"].iter().map(|s| s.to_string()).collect();
    assert_eq!(detect_format(&unknown), None);
}

#[test]
fn text_parts_and_unsupported_carriers() {
    let names: Vec<String> = [
        "word/document.xml",
        "word/header1.xml",
        "word/styles.xml",
        "word/embeddings/oleObject1.bin",
        "word/diagrams/data1.xml",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(
        text_parts(OfficeFormat::Docx, &names),
        vec![
            "word/document.xml".to_string(),
            "word/header1.xml".to_string()
        ]
    );
    assert_eq!(
        known_unsupported_carriers(OfficeFormat::Docx, &names),
        vec![
            "word/diagrams/data1.xml".to_string(),
            "word/embeddings/oleObject1.bin".to_string()
        ]
    );
}

#[test]
fn utf16le_xml_decodes() {
    let xml = "<?xml version=\"1.0\"?><a>中文</a>";
    let mut bytes = vec![0xFF, 0xFE];
    for unit in xml.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let text = decode_xml_text("word/document.xml", &bytes).unwrap();
    assert!(text.contains("中文"));

    let be: Vec<u8> = std::iter::once(0xFEu8)
        .chain(std::iter::once(0xFFu8))
        .chain(
            xml.encode_utf16()
                .flat_map(|u| u.to_be_bytes().to_vec().into_iter()),
        )
        .collect();
    assert!(decode_xml_text("p.xml", &be).unwrap().contains("中文"));

    // No BOM -> UTF-8 path.
    assert!(decode_xml_text("p.xml", xml.as_bytes())
        .unwrap()
        .contains("中文"));
}

#[test]
fn xlsx_package_validates_and_lists_text_parts() {
    let path = tmp_path("book.xlsx");
    build_package(
        &path,
        "xl/workbook.xml",
        XLSX_TYPE,
        "<workbook/>",
        &[
            ("xl/sharedStrings.xml", "<sst><si><t>张三</t></si></sst>"),
            ("xl/worksheets/sheet1.xml", "<worksheet/>"),
            ("xl/charts/chart1.xml", "<chartSpace/>"),
        ],
    );
    let package = OoxmlPackage::open(&path).unwrap();
    let report = validate_package(&package, "xl/workbook.xml").unwrap();
    assert!(report.is_valid(), "errors: {:?}", report.errors);
    let names: Vec<String> = package.entry_names().map(|s| s.to_string()).collect();
    assert!(text_parts(OfficeFormat::Xlsx, &names).contains(&"xl/sharedStrings.xml".to_string()));
    assert!(known_unsupported_carriers(OfficeFormat::Xlsx, &names)
        .contains(&"xl/charts/chart1.xml".to_string()));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn pptx_package_validates() {
    let path = tmp_path("deck.pptx");
    build_package(
        &path,
        "ppt/presentation.xml",
        PPTX_TYPE,
        "<presentation/>",
        &[
            ("ppt/slides/slide1.xml", "<sld><cSld/></sld>"),
            ("ppt/notesSlides/notesSlide1.xml", "<notes/>"),
        ],
    );
    let package = OoxmlPackage::open(&path).unwrap();
    let report = validate_package(&package, "ppt/presentation.xml").unwrap();
    assert!(report.is_valid(), "errors: {:?}", report.errors);
    let names: Vec<String> = package.entry_names().map(|s| s.to_string()).collect();
    let texts = text_parts(OfficeFormat::Pptx, &names);
    assert!(texts.contains(&"ppt/slides/slide1.xml".to_string()));
    assert!(texts.contains(&"ppt/notesSlides/notesSlide1.xml".to_string()));
    std::fs::remove_file(&path).unwrap();
}
