//! Integration tests for `ooxml-core` (M1 acceptance slice).

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use ooxml_core::{
    validate_package, ContentTypes, OoxmlError, OoxmlPackage, OoxmlRewriter, Relationships,
};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

const MAIN_PART: &str = "word/document.xml";

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;

const ROOT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

fn document_xml(text: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:body></w:document>"#
    )
}

/// Build a minimal valid `.docx` fixture. `extra` adds raw parts after the required ones.
fn build_docx(path: &Path, text: &str, extra: &[(&str, &str)], broken_rel: bool) {
    let file = File::create(path).unwrap();
    let mut writer = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();
    writer.start_file("[Content_Types].xml", opts).unwrap();
    writer.write_all(CONTENT_TYPES_XML.as_bytes()).unwrap();
    writer.start_file("_rels/.rels", opts).unwrap();
    let root_rels = if broken_rel {
        ROOT_RELS_XML.replace("word/document.xml", "word/missing.xml")
    } else {
        ROOT_RELS_XML.to_string()
    };
    writer.write_all(root_rels.as_bytes()).unwrap();
    writer.start_file(MAIN_PART, opts).unwrap();
    writer.write_all(document_xml(text).as_bytes()).unwrap();
    for (name, content) in extra {
        writer.start_file(*name, opts).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
}

fn tmp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ooxml-core-test-{name}-{}", std::process::id()))
}

#[test]
fn open_reads_parts_and_hashes() {
    let path = tmp_path("open.docx");
    build_docx(&path, "中国人民银行", &[], false);
    let package = OoxmlPackage::open(&path).unwrap();
    assert!(package.contains_part(MAIN_PART));
    let bytes = package.read_part(MAIN_PART).unwrap();
    assert!(String::from_utf8(bytes).unwrap().contains("中国人民银行"));
    let hashes = package.part_hashes().unwrap();
    assert_eq!(hashes.len(), 3);
    assert!(hashes.contains_key(MAIN_PART));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn validation_passes_for_minimal_docx() {
    let path = tmp_path("valid.docx");
    build_docx(&path, "合同", &[], false);
    let package = OoxmlPackage::open(&path).unwrap();
    let report = validate_package(&package, MAIN_PART).unwrap();
    assert!(report.is_valid(), "errors: {:?}", report.errors);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn validation_detects_missing_rel_target() {
    let path = tmp_path("broken-rel.docx");
    build_docx(&path, "x", &[], true);
    let package = OoxmlPackage::open(&path).unwrap();
    let report = validate_package(&package, MAIN_PART).unwrap();
    assert!(!report.is_valid());
    assert!(report
        .errors
        .iter()
        .any(|e| e.contains("missing part `word/missing.xml`")));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn validation_detects_malformed_xml() {
    let path = tmp_path("broken-xml.docx");
    build_docx(&path, "x", &[("docProps/core.xml", "<not-closed>")], false);
    let package = OoxmlPackage::open(&path).unwrap();
    let report = validate_package(&package, MAIN_PART).unwrap();
    assert!(!report.is_valid());
    assert!(report
        .errors
        .iter()
        .any(|e| e.contains("docProps/core.xml")));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn rewrite_replaces_only_target_part_and_preserves_bytes() {
    let src = tmp_path("rewrite-src.docx");
    let dst = tmp_path("rewrite-dst.docx");
    build_docx(
        &src,
        "中国人民银行",
        &[("docProps/core.xml", "<coreProperties/>")],
        false,
    );
    let before = OoxmlPackage::open(&src).unwrap().part_hashes().unwrap();

    let mut replacements = HashMap::new();
    replacements.insert(MAIN_PART.to_string(), document_xml("Z*银行").into_bytes());
    let changed = OoxmlRewriter::rewrite(&src, &dst, &replacements, MAIN_PART).unwrap();
    assert_eq!(changed, vec![MAIN_PART.to_string()]);

    let after_package = OoxmlPackage::open(&dst).unwrap();
    let after = after_package.part_hashes().unwrap();
    for (name, hash) in &before {
        if name == MAIN_PART {
            assert_ne!(after[name], *hash, "replaced part must change");
        } else {
            assert_eq!(
                after[name], *hash,
                "unchanged part bytes must be preserved: {name}"
            );
        }
    }
    let text = String::from_utf8(after_package.read_part(MAIN_PART).unwrap()).unwrap();
    assert!(text.contains("Z*银行"));
    std::fs::remove_file(&src).unwrap();
    std::fs::remove_file(&dst).unwrap();
}

#[test]
fn rewrite_refuses_existing_target() {
    let src = tmp_path("exists-src.docx");
    let dst = tmp_path("exists-dst.docx");
    build_docx(&src, "a", &[], false);
    build_docx(&dst, "b", &[], false);
    let err = OoxmlRewriter::rewrite(&src, &dst, &HashMap::new(), MAIN_PART).unwrap_err();
    assert!(matches!(err, OoxmlError::TargetExists(_)));
    std::fs::remove_file(&src).unwrap();
    std::fs::remove_file(&dst).unwrap();
}

#[test]
fn rewrite_refuses_missing_replacement_part() {
    let src = tmp_path("missing-src.docx");
    let dst = tmp_path("missing-dst.docx");
    build_docx(&src, "a", &[], false);
    let mut replacements = HashMap::new();
    replacements.insert("word/nope.xml".to_string(), b"<x/>".to_vec());
    let err = OoxmlRewriter::rewrite(&src, &dst, &replacements, MAIN_PART).unwrap_err();
    assert!(matches!(err, OoxmlError::PartNotFound(_)));
    assert!(!dst.exists(), "target must not be created on failure");
    std::fs::remove_file(&src).unwrap();
}

#[test]
fn rewrite_refuses_removal_of_required_part() {
    let src = tmp_path("removal-src.docx");
    let dst = tmp_path("removal-dst.docx");
    build_docx(&src, "a", &[], false);
    let mut removals = HashSet::new();
    removals.insert(MAIN_PART.to_string());
    let err = OoxmlRewriter::rewrite_with_changes(
        &src,
        &dst,
        &HashMap::new(),
        &HashMap::new(),
        &removals,
        MAIN_PART,
    )
    .unwrap_err();
    assert!(matches!(err, OoxmlError::ConflictingChange(_)));
    std::fs::remove_file(&src).unwrap();
}

#[test]
fn open_rejects_path_traversal_entry() {
    let path = tmp_path("traversal.docx");
    {
        let file = File::create(&path).unwrap();
        let mut writer = ZipWriter::new(file);
        let accepted = writer
            .start_file("../evil.xml", SimpleFileOptions::default())
            .is_ok();
        if accepted {
            writer.write_all(b"<a/>").unwrap();
            writer.finish().unwrap();
            let err = OoxmlPackage::open(&path).unwrap_err();
            assert!(matches!(err, OoxmlError::InvalidEntryName(_)));
        }
    }
    std::fs::remove_file(&path).ok();
}

#[test]
fn open_rejects_high_ratio_zip_entry() {
    let path = tmp_path("ratio.docx");
    {
        let file = File::create(&path).unwrap();
        let mut writer = ZipWriter::new(file);
        writer
            .start_file("word/document.xml", SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&vec![b'A'; 16 * 1024 * 1024]).unwrap();
        writer.finish().unwrap();
    }

    let err = OoxmlPackage::open(&path).unwrap_err();
    assert!(matches!(err, OoxmlError::ResourceLimit(_)));
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn content_types_resolves_overrides_and_defaults() {
    let ct = ContentTypes::parse(CONTENT_TYPES_XML.as_bytes()).unwrap();
    assert_eq!(
        ct.content_type_for(MAIN_PART),
        Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml")
    );
    assert_eq!(
        ct.content_type_for("_rels/.rels"),
        Some("application/vnd.openxmlformats-package.relationships+xml")
    );
    assert_eq!(ct.content_type_for("word/other.txt"), None);
}

#[test]
fn rels_resolve_targets_relative_to_owning_part() {
    let rels = Relationships::parse("_rels/.rels", ROOT_RELS_XML.as_bytes()).unwrap();
    assert_eq!(
        rels.resolved_targets("_rels/.rels"),
        vec!["word/document.xml"]
    );
    let sub = Relationships::parse(
        "word/_rels/document.xml.rels",
        br#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="t" Target="../media/a.png"/></Relationships>"#,
    )
    .unwrap();
    assert_eq!(
        sub.resolved_targets("word/_rels/document.xml.rels"),
        vec!["media/a.png"]
    );
}
