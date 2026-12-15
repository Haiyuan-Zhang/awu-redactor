use std::fs;
use std::io::Write;
use std::path::Path;

use legacy_engine::{LegacyDocument, LegacyFormat};
use ooxml_core::OoxmlPackage;

fn utf16le(value: &str) -> Vec<u8> {
    value
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect()
}

fn write_cfb(path: &Path, streams: &[(&str, Vec<u8>)]) {
    let mut compound = cfb::create(path).unwrap();
    for (name, bytes) in streams {
        let mut stream = compound.create_stream(format!("/{name}")).unwrap();
        stream.write_all(bytes).unwrap();
    }
}

#[test]
fn doc_cfb_is_upgraded_to_docx_with_explicit_low_fidelity_report() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("legacy.doc");
    let output = dir.path().join("legacy.docx");
    write_cfb(
        &input,
        &[
            (
                "WordDocument",
                utf16le("SECRETDATA contract\r甲方:SECRETDATA"),
            ),
            ("1Table", b"\x00binary\x00".to_vec()),
        ],
    );
    let source_bytes = fs::read(&input).unwrap();

    let document = LegacyDocument::open(&input).unwrap();
    assert_eq!(document.format(), LegacyFormat::Doc);
    let extraction = document.extract_legacy_text().unwrap();
    assert!(extraction.text.contains("SECRETDATA"));
    assert!(extraction
        .stream_names
        .contains(&"WordDocument".to_string()));
    let report = document.convert_to_ooxml(&output).unwrap();
    assert!(report.format_upgraded);
    assert_eq!(report.output_format, "docx");
    assert_eq!(report.conversion_engine, "minimal-cfb-text-v1");
    assert!(report.legacy_text.contains("SECRETDATA"));
    assert!(report.converted_text.contains("SECRETDATA"));
    assert!(report
        .dropped_carriers
        .iter()
        .any(|item| item.contains("formatting")));
    assert_eq!(fs::read(&input).unwrap(), source_bytes);
    assert!(OoxmlPackage::open(&output).is_ok());
}

#[test]
fn xls_cfb_is_upgraded_to_xlsx_with_explicit_low_fidelity_report() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("legacy.xls");
    let output = dir.path().join("legacy.xlsx");
    write_cfb(
        &input,
        &[("Workbook", utf16le("SECRETDATA sheet\tSECRETDATA"))],
    );

    let document = LegacyDocument::open(&input).unwrap();
    assert_eq!(document.format(), LegacyFormat::Xls);
    let report = document.convert_to_ooxml(&output).unwrap();
    assert!(report.format_upgraded);
    assert_eq!(report.output_format, "xlsx");
    assert!(report.legacy_text.contains("SECRETDATA"));
    assert!(report.converted_text.contains("SECRETDATA"));
    assert!(report
        .dropped_carriers
        .iter()
        .any(|item| item.contains("formulas")));
    assert!(OoxmlPackage::open(&output).is_ok());
}

#[test]
fn non_cfb_and_missing_required_stream_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let raw = dir.path().join("not-legacy.doc");
    fs::write(&raw, b"not a compound file").unwrap();
    assert!(LegacyDocument::open(&raw).is_err());

    let missing = dir.path().join("missing.doc");
    write_cfb(&missing, &[("Data", b"other".to_vec())]);
    let document = LegacyDocument::open(&missing).unwrap();
    let output = dir.path().join("missing.docx");
    assert!(document.convert_to_ooxml(&output).is_err());
}

#[test]
fn synthetic_legacy_doc_xls_corpus_regression() {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..10 {
        let token = format!("SECRETDATA-{index:02}");
        let doc_input = dir.path().join(format!("{index:02}.doc"));
        let doc_output = dir.path().join(format!("{index:02}.docx"));
        write_cfb(
            &doc_input,
            &[("WordDocument", utf16le(&format!("{token} contract")))],
        );
        let doc_report = LegacyDocument::open(&doc_input)
            .unwrap()
            .convert_to_ooxml(&doc_output)
            .unwrap();
        assert!(doc_report.format_upgraded);
        assert!(doc_report.legacy_text.contains(&token));
        assert!(doc_report.converted_text.contains(&token));

        let xls_input = dir.path().join(format!("{index:02}.xls"));
        let xls_output = dir.path().join(format!("{index:02}.xlsx"));
        write_cfb(
            &xls_input,
            &[("Workbook", utf16le(&format!("{token} sheet")))],
        );
        let xls_report = LegacyDocument::open(&xls_input)
            .unwrap()
            .convert_to_ooxml(&xls_output)
            .unwrap();
        assert!(xls_report.format_upgraded);
        assert!(xls_report.legacy_text.contains(&token));
        assert!(xls_report.converted_text.contains(&token));
    }
}
