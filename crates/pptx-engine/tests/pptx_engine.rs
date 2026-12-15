use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use ooxml_core::OoxmlPackage;
use pptx_engine::{EngineStatus, ExtractOptions, OfficeDocument, PptxDocument};
use text_mapping_engine::TextReplacement;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn content_types(with_notes: bool) -> String {
    let notes = if with_notes {
        r#"<Override PartName="/ppt/notesSlides/notesSlide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml"/>"#
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
<Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
{notes}
</Types>"#
    )
}

fn root_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
</Relationships>"#
}

fn presentation_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>
</Relationships>"#
}

fn slide_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide" Target="../notesSlides/notesSlide1.xml"/>
</Relationships>"#
}

fn presentation_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst></p:presentation>"#
}

fn slide_xml(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:sp><p:txBody>{body}</p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#
    )
}

fn notes_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:notes xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>speaker note</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>"#
}

fn write_pptx(path: &Path, body: &str, with_notes: bool) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types(with_notes).as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("ppt/_rels/presentation.xml.rels", options)
        .unwrap();
    zip.write_all(presentation_rels().as_bytes()).unwrap();
    zip.start_file("ppt/presentation.xml", options).unwrap();
    zip.write_all(presentation_xml().as_bytes()).unwrap();
    zip.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip.write_all(slide_xml(body).as_bytes()).unwrap();
    if with_notes {
        zip.start_file("ppt/slides/_rels/slide1.xml.rels", options)
            .unwrap();
        zip.write_all(slide_rels().as_bytes()).unwrap();
        zip.start_file("ppt/notesSlides/notesSlide1.xml", options)
            .unwrap();
        zip.write_all(notes_xml().as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn write_pptx_with_remaining_scope(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types(false).as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("ppt/_rels/presentation.xml.rels", options)
        .unwrap();
    zip.write_all(presentation_rels().as_bytes()).unwrap();
    zip.start_file("ppt/presentation.xml", options).unwrap();
    zip.write_all(presentation_xml().as_bytes()).unwrap();
    zip.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip.write_all(
        slide_xml(
            "<a:p><a:r><a:t>visible</a:t></a:r></a:p><p:transition/><p:video/><p:audio/><p:oleObj/><a:hlinkClick/>",
        )
        .as_bytes(),
    )
    .unwrap();
    for name in [
        "ppt/comments/comment1.xml",
        "ppt/threadedComments/comment1.xml",
        "ppt/persons/person1.xml",
        "ppt/charts/chart1.xml",
        "ppt/diagrams/data1.xml",
        "ppt/activeX/activeX1.bin",
        "docProps/app.xml",
        "docProps/custom.xml",
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(b"<root/>").unwrap();
    }
    zip.start_file("ppt/media/image1.png", options).unwrap();
    zip.write_all(b"png").unwrap();
    zip.finish().unwrap();
}

fn cross_run_body() -> &'static str {
    r#"<a:p><a:r><a:t>Hello</a:t></a:r><a:r><a:t>World</a:t></a:r></a:p>"#
}

#[test]
fn extracts_shape_runs_notes_and_paragraph_breaks() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    write_pptx(&input, cross_run_body(), true);

    let document = PptxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Pass);
    assert_eq!(map.full_text, "HelloWorld\n\nspeaker note\n");
    assert_eq!(
        map.spans[0].node_path,
        "/slide[1]/shape[1]/paragraph[1]/run[1]"
    );
    assert_eq!(
        map.spans[1].node_path,
        "/slide[1]/shape[1]/paragraph[1]/run[2]"
    );
    assert_eq!(
        map.spans[4].node_path,
        "/notesSlide[1]/shape[1]/paragraph[1]/run[1]"
    );
}

#[test]
fn replaces_cross_run_shape_text_without_touching_notes() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    let output = dir.path().join("out.pptx");
    write_pptx(&input, cross_run_body(), true);

    let source_hashes = OoxmlPackage::open(&input).unwrap().part_hashes().unwrap();
    let mut document = PptxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: 0..10,
            entity_type: "company".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Pass);
    assert_eq!(
        apply.changed_parts,
        vec!["ppt/slides/slide1.xml".to_string()]
    );
    document.save(&output).unwrap();

    let output_hashes = OoxmlPackage::open(&output).unwrap().part_hashes().unwrap();
    assert_eq!(
        source_hashes["ppt/notesSlides/notesSlide1.xml"],
        output_hashes["ppt/notesSlides/notesSlide1.xml"]
    );
    let output_document = PptxDocument::open(&output).unwrap();
    let (map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "Z*\n\nspeaker note\n");
}

#[test]
fn table_cell_runs_use_table_row_cell_paths() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    write_pptx(
        &input,
        r#"<a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>cell</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl>"#,
        false,
    );

    let document = PptxDocument::open(&input).unwrap();
    let (map, _) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "cell\n");
    assert_eq!(
        map.spans[0].node_path,
        "/slide[1]/shape[1]/table[1]/row[1]/cell[1]/paragraph[1]/run[1]"
    );
}

#[test]
fn animation_timing_is_reported_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    write_pptx(&input, "<p:timing/>", false);

    let document = PptxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "");
    assert_eq!(report.status(), EngineStatus::Incomplete);
    assert!(report
        .incomplete
        .iter()
        .any(|issue| issue.contains("animation/transition")));
}

#[test]
fn pptx_remaining_scope_carriers_are_formally_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    write_pptx_with_remaining_scope(&input);

    let document = PptxDocument::open(&input).unwrap();
    let (_, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Incomplete);
    for marker in [
        "animation/transition",
        "media text/OCR",
        "embedded object",
        "hyperlink targets",
        "ppt/comments/comment1.xml",
        "ppt/threadedComments/comment1.xml",
        "ppt/persons/person1.xml",
        "ppt/charts/chart1.xml",
        "ppt/diagrams/data1.xml",
        "ppt/activeX/activeX1.bin",
        "ppt/media/image1.png",
        "docProps/app.xml",
        "docProps/custom.xml",
    ] {
        assert!(
            report.incomplete.iter().any(|issue| issue.contains(marker)),
            "missing PPTX scope marker: {marker}"
        );
    }
}

fn content_types_with_metadata() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
<Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#
}

fn root_rels_with_metadata() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#
}

fn core_properties_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>Alice</dc:creator><dc:title>Deck</dc:title></cp:coreProperties>"#
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/pptx")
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
fn synthetic_pptx_corpus_regression() {
    let dir = corpus_dir();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "pptx"))
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        30,
        "synthetic PPTX corpus must contain 30 files"
    );

    let temp = tempfile::tempdir().unwrap();
    for input in files {
        let file_name = input.file_name().unwrap().to_string_lossy().into_owned();
        let expect_incomplete = file_name.contains("incomplete");
        let source_bytes = std::fs::read(&input).unwrap();

        let document = PptxDocument::open(&input).unwrap();
        let (map, extraction) = document
            .extract_text_with_report(&ExtractOptions::default())
            .unwrap();
        let validation = document.validate().unwrap();
        assert_eq!(
            extraction.status() == EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: extraction status {:?}",
            extraction.status()
        );
        assert_eq!(
            validation.status() == EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: validation status {:?}",
            validation.status()
        );

        let replacements = token_replacements(&map.full_text);
        let mut document = PptxDocument::open(&input).unwrap();
        let apply = document.apply_replacements(&replacements).unwrap();
        assert_eq!(
            apply.status() == EngineStatus::Incomplete,
            expect_incomplete,
            "{file_name}: apply status {:?}",
            apply.status()
        );

        let output = temp.path().join(format!("out-{file_name}"));
        let save = document.save(&output).unwrap();
        assert!(save.preserved_part_count > 0);
        assert_eq!(std::fs::read(&input).unwrap(), source_bytes);

        let output_document = PptxDocument::open(&output).unwrap();
        let output_validation = output_document.validate().unwrap();
        assert_eq!(
            output_validation.status() == EngineStatus::Incomplete,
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

fn write_pptx_with_metadata(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types_with_metadata().as_bytes())
        .unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels_with_metadata().as_bytes()).unwrap();
    zip.start_file("ppt/_rels/presentation.xml.rels", options)
        .unwrap();
    zip.write_all(presentation_rels().as_bytes()).unwrap();
    zip.start_file("ppt/presentation.xml", options).unwrap();
    zip.write_all(presentation_xml().as_bytes()).unwrap();
    zip.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip.write_all(slide_xml(cross_run_body()).as_bytes())
        .unwrap();
    zip.start_file("docProps/core.xml", options).unwrap();
    zip.write_all(core_properties_xml().as_bytes()).unwrap();
    zip.finish().unwrap();
}

#[test]
fn pptx_core_metadata_is_extracted_and_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.pptx");
    let output = dir.path().join("out.pptx");
    write_pptx_with_metadata(&input);

    let document = PptxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Pass);
    assert_eq!(map.full_text, "HelloWorld\nAliceDeck");
    let metadata_span = map
        .spans
        .iter()
        .find(|span| span.element_type == "metadata")
        .unwrap();
    assert_eq!(metadata_span.node_path, "/core/creator[1]");

    let start = map.full_text.find("Alice").unwrap();
    let mut document = PptxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: start..start + "Alice".len(),
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Pass);
    assert_eq!(apply.changed_parts, vec!["docProps/core.xml".to_string()]);
    document.save(&output).unwrap();

    let output_document = PptxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "HelloWorld\nZ*Deck");
}
