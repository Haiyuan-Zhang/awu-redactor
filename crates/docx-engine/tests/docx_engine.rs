use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use docx_engine::{DocxDocument, ExtractOptions, OfficeDocument};
use ooxml_core::OoxmlPackage;
use text_mapping_engine::TextReplacement;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn content_types() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#
}

fn package_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#
}

fn document_xml(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml"><w:body>{body}</w:body></w:document>"#
    )
}

fn write_docx(path: &Path, body: &str) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types().as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(package_rels().as_bytes()).unwrap();
    zip.start_file("word/document.xml", options).unwrap();
    zip.write_all(document_xml(body).as_bytes()).unwrap();
    zip.finish().unwrap();
}

fn cross_run_body() -> &'static str {
    r#"<w:p w14:paraId="12345678"><w:r><w:t>中国人民</w:t></w:r><w:r><w:t>银行</w:t></w:r></w:p>"#
}

#[test]
fn extracts_cross_run_text_with_run_and_paragraph_spans() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    write_docx(&input, cross_run_body());

    let document = DocxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();

    assert_eq!(map.full_text, "中国人民银行\n");
    assert_eq!(map.spans.len(), 3);
    assert_eq!(map.spans[0].element_type, "run");
    assert_eq!(map.spans[1].element_type, "run");
    assert_eq!(map.spans[2].element_type, "paragraph-break");
    assert_eq!(report.status(), docx_engine::EngineStatus::Pass);
}

#[test]
fn replaces_cross_run_text_and_preserves_unmodified_parts() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(&input, cross_run_body());

    let source_hashes = OoxmlPackage::open(&input).unwrap().part_hashes().unwrap();
    let mut document = DocxDocument::open(&input).unwrap();
    let report = document
        .apply_replacements(&[TextReplacement {
            range: 0..18,
            entity_type: "company".to_string(),
            replacement: "Z*银行".to_string(),
        }])
        .unwrap();

    assert_eq!(report.status(), docx_engine::EngineStatus::Pass);
    assert_eq!(report.changed_parts, vec!["word/document.xml".to_string()]);
    let save = document.save(&output).unwrap();
    assert_eq!(save.changed_parts, vec!["word/document.xml".to_string()]);

    let output_package = OoxmlPackage::open(&output).unwrap();
    let output_hashes = output_package.part_hashes().unwrap();
    assert_eq!(source_hashes["_rels/.rels"], output_hashes["_rels/.rels"]);
    assert_eq!(
        source_hashes["[Content_Types].xml"],
        output_hashes["[Content_Types].xml"]
    );

    let output_document = DocxDocument::open(&output).unwrap();
    let (map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "Z*银行\n");
}

#[test]
fn partial_cross_run_replacement_keeps_unmatched_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(
        &input,
        r#"<w:p w14:paraId="87654321"><w:r><w:t>张</w:t></w:r><w:r><w:t>三丰</w:t></w:r></w:p>"#,
    );

    let mut document = DocxDocument::open(&input).unwrap();
    document
        .apply_replacements(&[TextReplacement {
            range: 0..6,
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    document.save(&output).unwrap();

    let output_document = DocxDocument::open(&output).unwrap();
    let (map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "Z*丰\n");
}

#[test]
fn rejects_replacement_crossing_paragraph_break() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    write_docx(&input, cross_run_body());

    let mut document = DocxDocument::open(&input).unwrap();
    let error = document
        .apply_replacements(&[TextReplacement {
            range: 18..19,
            entity_type: "person".to_string(),
            replacement: "X".to_string(),
        }])
        .unwrap_err();
    assert!(error.to_string().contains("paragraph/part break"));
}

#[test]
fn tracked_revision_text_and_authors_are_replaced_without_losing_history() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(
        &input,
        r#"<w:p><w:ins w:author="Alice"><w:r><w:t>秘密插入</w:t></w:r></w:ins><w:del w:author="Bob"><w:r><w:delText>秘密删除</w:delText></w:r></w:del><w:moveFrom w:author="Carol"><w:r><w:t>秘密来源</w:t></w:r></w:moveFrom><w:moveTo w:author="Dave"><w:r><w:t>秘密目标</w:t></w:r></w:moveTo><w:r><w:t>公开</w:t></w:r></w:p>"#,
    );

    let document = DocxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(
        map.full_text,
        "Alice秘密插入Bob秘密删除Carol秘密来源Dave秘密目标公开\n"
    );
    assert_eq!(report.status(), docx_engine::EngineStatus::Pass);

    let replacements = [
        "Alice",
        "秘密插入",
        "Bob",
        "秘密删除",
        "Carol",
        "秘密来源",
        "Dave",
        "秘密目标",
    ]
    .into_iter()
    .map(|text| {
        let start = map.full_text.find(text).unwrap();
        TextReplacement {
            range: start..start + text.len(),
            entity_type: "synthetic-secret".to_string(),
            replacement: "Z*".to_string(),
        }
    })
    .collect::<Vec<_>>();
    let mut document = DocxDocument::open(&input).unwrap();
    let apply = document.apply_replacements(&replacements).unwrap();
    assert_eq!(apply.status(), docx_engine::EngineStatus::Pass);
    assert_eq!(apply.changed_parts, vec!["word/document.xml".to_string()]);
    document.save(&output).unwrap();

    let package = OoxmlPackage::open(&output).unwrap();
    let xml = String::from_utf8(package.read_part("word/document.xml").unwrap()).unwrap();
    assert!(xml.contains(r#"w:author="Z*""#));
    assert!(xml.contains("<w:delText>Z*</w:delText>"));
    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "Z*Z*Z*Z*Z*Z*Z*Z*公开\n");
}

#[test]
fn table_runs_get_cell_scoped_paths() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    write_docx(
        &input,
        r#"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>甲</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>乙</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );

    let document = DocxDocument::open(&input).unwrap();
    let (map, _) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "甲\n乙\n");
    assert_eq!(map.spans[0].node_path, "/body/tbl[1]/tr[1]/tc[1]/p[1]/r[1]");
    assert_eq!(map.spans[2].node_path, "/body/tbl[1]/tr[1]/tc[2]/p[1]/r[1]");
}

fn metadata_content_types() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#
}

fn metadata_package_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#
}

fn core_properties_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>Alice</dc:creator><cp:lastModifiedBy>Bob</cp:lastModifiedBy><dc:title>Report</dc:title></cp:coreProperties>"#
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/docx")
}

fn token_replacements(text: &str) -> Vec<TextReplacement> {
    let token = "SECRETDATA";
    let mut replacements = Vec::new();
    let mut offset = 0;
    while let Some(relative) = text[offset..].find(token) {
        let start = offset + relative;
        let end = start + token.len();
        replacements.push(TextReplacement {
            range: start..end,
            entity_type: "synthetic-secret".to_string(),
            replacement: "Z*".to_string(),
        });
        offset = end;
    }
    replacements
}

#[test]
fn synthetic_docx_corpus_regression() {
    let dir = corpus_dir();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "docx"))
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        40,
        "synthetic DOCX corpus must contain 40 files"
    );

    let temp = tempfile::tempdir().unwrap();
    for input in files {
        let file_name = input.file_name().unwrap().to_string_lossy().into_owned();
        let expect_incomplete = file_name.contains("incomplete");
        let source_bytes = std::fs::read(&input).unwrap();

        let document = DocxDocument::open(&input).unwrap();
        let (map, extraction) = document
            .extract_text_with_report(&ExtractOptions::default())
            .unwrap();
        let validation = document.validate().unwrap();
        assert_eq!(
            extraction.status() == docx_engine::EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: extraction status {:?}",
            extraction.status()
        );
        assert_eq!(
            validation.status() == docx_engine::EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: validation status {:?}",
            validation.status()
        );

        let replacements = token_replacements(&map.full_text);
        let mut document = DocxDocument::open(&input).unwrap();
        let apply = document.apply_replacements(&replacements).unwrap();
        assert_eq!(
            apply.status() == docx_engine::EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: apply status {:?}",
            apply.status()
        );

        let output = temp.path().join(format!("out-{file_name}"));
        let save = document.save(&output).unwrap();
        assert!(save.preserved_part_count > 0);
        assert_eq!(std::fs::read(&input).unwrap(), source_bytes);

        let output_document = DocxDocument::open(&output).unwrap();
        let output_validation = output_document.validate().unwrap();
        assert_eq!(
            output_validation.status() == docx_engine::EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: output validation status {:?}",
            output_validation.status()
        );
        let (output_map, _) = output_document
            .extract_text_with_report(&ExtractOptions::default())
            .unwrap();
        if !expect_incomplete {
            assert!(
                !output_map.full_text.contains("SECRETDATA"),
                "{file_name}: supported carrier still contains synthetic token"
            );
        }
    }
}

fn write_docx_with_metadata(path: &Path, body: &str) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(metadata_content_types().as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(metadata_package_rels().as_bytes()).unwrap();
    zip.start_file("word/document.xml", options).unwrap();
    zip.write_all(document_xml(body).as_bytes()).unwrap();
    zip.start_file("docProps/core.xml", options).unwrap();
    zip.write_all(core_properties_xml().as_bytes()).unwrap();
    zip.finish().unwrap();
}

#[test]
fn extracts_and_replaces_core_metadata_without_touching_word_body() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx_with_metadata(&input, cross_run_body());

    let document = DocxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), docx_engine::EngineStatus::Pass);
    let metadata_span = map
        .spans
        .iter()
        .find(|span| span.element_type == "metadata")
        .unwrap();
    assert_eq!(metadata_span.node_path, "/core/creator[1]");
    let start = map.full_text.find("Alice").unwrap();
    let end = start + "Alice".len();

    let mut document = DocxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: start..end,
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), docx_engine::EngineStatus::Pass);
    assert_eq!(apply.changed_parts, vec!["docProps/core.xml".to_string()]);
    document.save(&output).unwrap();

    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert!(output_map.full_text.contains("Z*"));
    assert!(!output_map.full_text.contains("Alice"));
    assert!(output_map.full_text.contains("中国人民银行"));
}

#[test]
fn escapes_xml_text_and_preserves_explicit_whitespace() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(
        &input,
        r#"<w:p><w:r><w:t xml:space="preserve">  A &amp; B &lt; C  </w:t></w:r></w:p>"#,
    );

    let document = DocxDocument::open(&input).unwrap();
    let (map, _) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "  A & B < C  \n");

    let start = map.full_text.find("A & B < C").unwrap();
    let end = start + "A & B < C".len();
    let mut document = DocxDocument::open(&input).unwrap();
    document
        .apply_replacements(&[TextReplacement {
            range: start..end,
            entity_type: "company".to_string(),
            replacement: "X & < Y".to_string(),
        }])
        .unwrap();
    document.save(&output).unwrap();

    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "  X & < Y  \n");
}

#[test]
fn adds_xml_space_when_replacement_introduces_edge_whitespace() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(&input, r#"<w:p><w:r><w:t>keep</w:t></w:r></w:p>"#);

    let mut document = DocxDocument::open(&input).unwrap();
    document
        .apply_replacements(&[TextReplacement {
            range: 0..4,
            entity_type: "company".to_string(),
            replacement: "  done  ".to_string(),
        }])
        .unwrap();
    document.save(&output).unwrap();

    let output_package = OoxmlPackage::open(&output).unwrap();
    let xml = String::from_utf8(output_package.read_part("word/document.xml").unwrap()).unwrap();
    assert!(xml.contains("xml:space=\"preserve\""));

    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "  done  \n");
}

#[test]
fn empty_replacement_removes_empty_text_run_without_leaving_text_element() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    write_docx(
        &input,
        r#"<w:p><w:r><w:t>secret</w:t></w:r><w:r><w:t>tail</w:t></w:r></w:p>"#,
    );

    let mut document = DocxDocument::open(&input).unwrap();
    document
        .apply_replacements(&[TextReplacement {
            range: 0..6,
            entity_type: "person".to_string(),
            replacement: String::new(),
        }])
        .unwrap();
    document.save(&output).unwrap();

    let output_package = OoxmlPackage::open(&output).unwrap();
    let xml = String::from_utf8(output_package.read_part("word/document.xml").unwrap()).unwrap();
    assert!(!xml.contains("secret"));
    assert!(!xml.contains("<w:t></w:t>"));
    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "tail\n");
}

#[test]
fn numbering_and_glossary_text_are_extracted_and_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let output = dir.path().join("out.docx");
    let file = File::create(&input).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types().as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(package_rels().as_bytes()).unwrap();
    zip.start_file("word/document.xml", options).unwrap();
    zip.write_all(document_xml(cross_run_body()).as_bytes())
        .unwrap();
    zip.start_file("word/numbering.xml", options).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?><w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:lvlText w:val="SECRETDATA %1"/></w:lvl></w:abstractNum></w:numbering>"#,
    )
    .unwrap();
    zip.start_file("word/glossary/document.xml", options)
        .unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:docPart><w:docPartBody><w:p><w:r><w:t>SECRETDATA glossary</w:t></w:r></w:p></w:docPartBody></w:docPart></w:body></w:document>"#,
    )
    .unwrap();
    zip.finish().unwrap();

    let document = DocxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), docx_engine::EngineStatus::Pass);
    assert!(map.full_text.contains("SECRETDATA %1"));
    assert!(map.full_text.contains("SECRETDATA glossary"));

    let replacements = token_replacements(&map.full_text);
    let mut document = DocxDocument::open(&input).unwrap();
    let apply = document.apply_replacements(&replacements).unwrap();
    assert_eq!(apply.status(), docx_engine::EngineStatus::Pass);
    document.save(&output).unwrap();

    let package = OoxmlPackage::open(&output).unwrap();
    let numbering = String::from_utf8(package.read_part("word/numbering.xml").unwrap()).unwrap();
    let glossary =
        String::from_utf8(package.read_part("word/glossary/document.xml").unwrap()).unwrap();
    assert!(numbering.contains(r#"w:val="Z* %1""#));
    assert!(glossary.contains("<w:t>Z* glossary</w:t>"));
    let output_document = DocxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert!(!output_map.full_text.contains("SECRETDATA"));
}

#[test]
fn textboxes_smartart_and_field_instructions_are_formally_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    write_docx(
        &input,
        r#"<w:p><w:r><w:txbxContent><w:p><w:r><w:t>secret textbox</w:t></w:r></w:p></w:txbxContent><w:instrText> SECRET </w:instrText></w:r></w:p><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice><w:p><w:r><w:t>secret SmartArt</w:t></w:r></w:p></mc:Choice></mc:AlternateContent>"#,
    );

    let document = DocxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "");
    assert_eq!(report.status(), docx_engine::EngineStatus::Incomplete);
    for label in ["text box", "alternate content", "field instruction"] {
        assert!(report.incomplete.iter().any(|issue| issue.contains(label)));
    }
    let validation = document.validate().unwrap();
    assert_eq!(validation.status(), docx_engine::EngineStatus::Incomplete);
}

#[test]
fn comment_extensions_and_docx_charts_are_formally_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.docx");
    let file = File::create(&input).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types().as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(package_rels().as_bytes()).unwrap();
    zip.start_file("word/document.xml", options).unwrap();
    zip.write_all(document_xml(cross_run_body()).as_bytes())
        .unwrap();
    for name in [
        "word/commentsExtended.xml",
        "word/commentsIds.xml",
        "word/commentsExtensible.xml",
        "word/people.xml",
        "word/charts/chart1.xml",
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(b"<root/>").unwrap();
    }
    zip.finish().unwrap();

    let document = DocxDocument::open(&input).unwrap();
    let (_, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), docx_engine::EngineStatus::Incomplete);
    for name in [
        "word/commentsExtended.xml",
        "word/commentsIds.xml",
        "word/commentsExtensible.xml",
        "word/people.xml",
        "word/charts/chart1.xml",
    ] {
        assert!(report.incomplete.iter().any(|issue| issue.contains(name)));
    }
}
