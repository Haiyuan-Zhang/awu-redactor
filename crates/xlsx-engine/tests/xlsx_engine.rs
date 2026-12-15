use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use ooxml_core::OoxmlPackage;
use text_mapping_engine::TextReplacement;
use xlsx_engine::{EngineStatus, ExtractOptions, OfficeDocument, XlsxDocument};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn content_types(with_shared: bool) -> String {
    let shared = if with_shared {
        r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
{shared}
</Types>"#
    )
}

fn root_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#
}

fn workbook_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#
}

fn workbook_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#
}

fn write_xlsx(path: &Path, sheet_body: &str, shared_xml: Option<&str>) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types(shared_xml.is_some()).as_bytes())
        .unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    zip.write_all(workbook_rels().as_bytes()).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    zip.write_all(workbook_xml().as_bytes()).unwrap();
    zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
    zip.write_all(sheet_body.as_bytes()).unwrap();
    if let Some(shared) = shared_xml {
        zip.start_file("xl/sharedStrings.xml", options).unwrap();
        zip.write_all(shared.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn write_xlsx_with_unsupported_parts(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types(false).as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    zip.write_all(workbook_rels().as_bytes()).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    zip.write_all(workbook_xml().as_bytes()).unwrap();
    zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
    zip.write_all(sheet_xml(r#"<c r="A1" t="inlineStr"><is><t>value</t></is></c>"#).as_bytes())
        .unwrap();
    zip.start_file("xl/charts/chart1.xml", options).unwrap();
    zip.write_all(b"<chartSpace/>").unwrap();
    zip.start_file("xl/drawings/drawing1.xml", options).unwrap();
    zip.write_all(b"<wsDr/>").unwrap();
    zip.finish().unwrap();
}

fn write_xlsx_with_remaining_scope(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types(false).as_bytes()).unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    zip.write_all(workbook_rels().as_bytes()).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets><definedNames><definedName name="secretName">SECRETDATA</definedName></definedNames><externalReferences><externalReference r:id="rId9"/></externalReferences></workbook>"#,
    )
    .unwrap();
    zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
    zip.write_all(
        sheet_xml(
            r#"<c r="A1" t="inlineStr"><is><t>value</t></is></c><hyperlink ref="A1"/><tablePart/><drawing/><legacyDrawing/><oleObject/>"#,
        )
        .as_bytes(),
    )
    .unwrap();
    for name in [
        "xl/tables/table1.xml",
        "xl/externalLinks/externalLink1.xml",
        "xl/pivotTables/pivotTable1.xml",
        "xl/pivotCache/pivotCache1.xml",
        "xl/slicers/slicer1.xml",
        "xl/timelines/timeline1.xml",
        "xl/queryTables/queryTable1.xml",
        "xl/threadedComments/comment1.xml",
        "xl/persons/person1.xml",
        "docProps/app.xml",
        "docProps/custom.xml",
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(b"<root/>").unwrap();
    }
    zip.start_file("xl/media/image1.png", options).unwrap();
    zip.write_all(b"png").unwrap();
    zip.finish().unwrap();
}

fn sheet_xml(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">{body}</row></sheetData></worksheet>"#
    )
}

#[test]
fn shared_string_replacement_is_split_per_cell() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx(
        &input,
        &sheet_xml(r#"<c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>0</v></c>"#),
        Some(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="2" uniqueCount="1"><si><t>secret</t></si></sst>"#,
        ),
    );

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Pass);
    assert_eq!(map.full_text, "secretsecret");
    assert_eq!(map.spans[0].node_path, "/Sheet1!A1");
    assert_eq!(map.spans[1].node_path, "/Sheet1!B1");

    let mut document = XlsxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: 0..6,
            entity_type: "company".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Pass);
    assert_eq!(
        apply.changed_parts,
        vec![
            "xl/sharedStrings.xml".to_string(),
            "xl/worksheets/sheet1.xml".to_string()
        ]
    );
    document.save(&output).unwrap();

    let output_document = XlsxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "Z*secret");
}

#[test]
fn inline_string_replacement_updates_only_worksheet() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx(
        &input,
        &sheet_xml(r#"<c r="A1" t="inlineStr"><is><t>hello</t></is></c>"#),
        None,
    );

    let source_hashes = OoxmlPackage::open(&input).unwrap().part_hashes().unwrap();
    let mut document = XlsxDocument::open(&input).unwrap();
    document
        .apply_replacements(&[TextReplacement {
            range: 0..5,
            entity_type: "company".to_string(),
            replacement: "world".to_string(),
        }])
        .unwrap();
    document.save(&output).unwrap();

    let output_hashes = OoxmlPackage::open(&output).unwrap().part_hashes().unwrap();
    assert_eq!(
        source_hashes["xl/workbook.xml"],
        output_hashes["xl/workbook.xml"]
    );
    let output_document = XlsxDocument::open(&output).unwrap();
    let (map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "world");
}

#[test]
fn formula_cells_are_read_only_and_reported_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    write_xlsx(
        &input,
        &sheet_xml(r#"<c r="A1" t="str"><f>CONCATENATE("secret")</f><v>secret</v></c>"#),
        None,
    );

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "secret");
    assert_eq!(map.spans[0].element_type, "formula-literal");
    assert_eq!(map.spans[0].node_path, "/Sheet1!A1:formula-literal[1]");
    assert_eq!(report.status(), EngineStatus::Incomplete);
    assert!(report
        .incomplete
        .iter()
        .any(|issue| issue.contains("formula cell")));
}

#[test]
fn formula_literal_replacement_is_read_only_and_reported_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx(
        &input,
        &sheet_xml(r#"<c r="A1" t="str"><f>CONCATENATE("secret")</f><v>secret</v></c>"#),
        None,
    );

    let mut document = XlsxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: 0..6,
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Incomplete);
    assert!(apply
        .incomplete
        .iter()
        .any(|issue| issue.contains("read-only formula literal")));
    assert!(apply.changed_parts.is_empty());
    document.save(&output).unwrap();

    let output_document = XlsxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "secret");
}

#[test]
fn chart_and_drawing_parts_are_reported_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    write_xlsx_with_unsupported_parts(&input);

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "value");
    assert_eq!(report.status(), EngineStatus::Incomplete);
    assert!(report
        .incomplete
        .iter()
        .any(|issue| issue.contains("xl/charts/chart1.xml")));
    assert!(report
        .incomplete
        .iter()
        .any(|issue| issue.contains("xl/drawings/drawing1.xml")));
}

#[test]
fn xlsx_remaining_scope_carriers_are_formally_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    write_xlsx_with_remaining_scope(&input);

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(map.full_text, "value");
    assert_eq!(report.status(), EngineStatus::Incomplete);
    for marker in [
        "defined names",
        "hyperlink targets",
        "xl/tables/table1.xml",
        "xl/externalLinks/externalLink1.xml",
        "xl/pivotTables/pivotTable1.xml",
        "xl/pivotCache/pivotCache1.xml",
        "xl/slicers/slicer1.xml",
        "xl/timelines/timeline1.xml",
        "xl/queryTables/queryTable1.xml",
        "xl/threadedComments/comment1.xml",
        "xl/persons/person1.xml",
        "xl/media/image1.png",
        "docProps/app.xml",
        "docProps/custom.xml",
    ] {
        assert!(
            report.incomplete.iter().any(|issue| issue.contains(marker)),
            "missing XLSX scope marker: {marker}"
        );
    }
}

fn content_types_with_comments() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/comments1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"/>
</Types>"#
}

fn worksheet_comments_rels() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments1.xml"/>
</Relationships>"#
}

fn comments_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><authors><author>Alice</author></authors><commentList><comment ref="A1" authorId="0"><text><t>secret comment</t></text></comment></commentList></comments>"#
}

fn write_xlsx_with_comments(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types_with_comments().as_bytes())
        .unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels().as_bytes()).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    zip.write_all(workbook_rels().as_bytes()).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    zip.write_all(workbook_xml().as_bytes()).unwrap();
    zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
    zip.write_all(sheet_xml(r#"<c r="A1" t="inlineStr"><is><t>value</t></is></c>"#).as_bytes())
        .unwrap();
    zip.start_file("xl/worksheets/_rels/sheet1.xml.rels", options)
        .unwrap();
    zip.write_all(worksheet_comments_rels().as_bytes()).unwrap();
    zip.start_file("xl/comments1.xml", options).unwrap();
    zip.write_all(comments_xml().as_bytes()).unwrap();
    zip.finish().unwrap();
}

#[test]
fn comments_are_extracted_and_replaced_independently() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx_with_comments(&input);

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Pass);
    assert_eq!(map.full_text, "valueAlicesecret comment");
    let author_span = map
        .spans
        .iter()
        .find(|span| span.element_type == "comment-author")
        .unwrap();
    assert_eq!(author_span.node_path, "/comments[1]/authors[1]/author[1]");
    let comment_span = map
        .spans
        .iter()
        .find(|span| span.element_type == "comment")
        .unwrap();
    assert_eq!(comment_span.node_path, "/Sheet1!A1:comment[1]");

    let start = map.full_text.find("secret comment").unwrap();
    let mut document = XlsxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: start..start + "secret comment".len(),
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Pass);
    assert_eq!(apply.changed_parts, vec!["xl/comments1.xml".to_string()]);
    document.save(&output).unwrap();

    let output_document = XlsxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "valueAliceZ*");
}

#[test]
fn comment_authors_are_extracted_and_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx_with_comments(&input);

    let document = XlsxDocument::open(&input).unwrap();
    let (map, _) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    let start = map.full_text.find("Alice").unwrap();

    let mut document = XlsxDocument::open(&input).unwrap();
    let apply = document
        .apply_replacements(&[TextReplacement {
            range: start..start + "Alice".len(),
            entity_type: "person".to_string(),
            replacement: "Z*".to_string(),
        }])
        .unwrap();
    assert_eq!(apply.status(), EngineStatus::Pass);
    assert_eq!(apply.changed_parts, vec!["xl/comments1.xml".to_string()]);
    document.save(&output).unwrap();

    let output_document = XlsxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "valueZ*secret comment");
    assert!(!output_map.full_text.contains("Alice"));
}

fn content_types_with_metadata() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#
}

fn root_rels_with_metadata() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#
}

fn core_properties_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>Alice</dc:creator><dc:title>Book</dc:title></cp:coreProperties>"#
}

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/xlsx")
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
fn synthetic_xlsx_corpus_regression() {
    let dir = corpus_dir();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "xlsx"))
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        30,
        "synthetic XLSX corpus must contain 30 files"
    );

    let temp = tempfile::tempdir().unwrap();
    for input in files {
        let file_name = input.file_name().unwrap().to_string_lossy().into_owned();
        let expect_incomplete = file_name.contains("incomplete");
        let source_bytes = std::fs::read(&input).unwrap();

        let document = XlsxDocument::open(&input).unwrap();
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
        let mut document = XlsxDocument::open(&input).unwrap();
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

        let output_document = XlsxDocument::open(&output).unwrap();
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
        if file_name.contains("formula") {
            assert!(
                output_map.full_text.contains("SECRETDATA"),
                "{file_name}: read-only formula literal was modified"
            );
        }
    }
}

fn write_xlsx_with_metadata(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("[Content_Types].xml", options).unwrap();
    zip.write_all(content_types_with_metadata().as_bytes())
        .unwrap();
    zip.start_file("_rels/.rels", options).unwrap();
    zip.write_all(root_rels_with_metadata().as_bytes()).unwrap();
    zip.start_file("xl/_rels/workbook.xml.rels", options)
        .unwrap();
    zip.write_all(workbook_rels().as_bytes()).unwrap();
    zip.start_file("xl/workbook.xml", options).unwrap();
    zip.write_all(workbook_xml().as_bytes()).unwrap();
    zip.start_file("xl/worksheets/sheet1.xml", options).unwrap();
    zip.write_all(sheet_xml(r#"<c r="A1" t="inlineStr"><is><t>value</t></is></c>"#).as_bytes())
        .unwrap();
    zip.start_file("docProps/core.xml", options).unwrap();
    zip.write_all(core_properties_xml().as_bytes()).unwrap();
    zip.finish().unwrap();
}

#[test]
fn xlsx_core_metadata_is_extracted_and_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.xlsx");
    let output = dir.path().join("out.xlsx");
    write_xlsx_with_metadata(&input);

    let document = XlsxDocument::open(&input).unwrap();
    let (map, report) = document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(report.status(), EngineStatus::Pass);
    assert_eq!(map.full_text, "valueAliceBook");
    let metadata_span = map
        .spans
        .iter()
        .find(|span| span.element_type == "metadata")
        .unwrap();
    assert_eq!(metadata_span.node_path, "/core/creator[1]");

    let start = map.full_text.find("Alice").unwrap();
    let mut document = XlsxDocument::open(&input).unwrap();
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

    let output_document = XlsxDocument::open(&output).unwrap();
    let (output_map, _) = output_document
        .extract_text_with_report(&ExtractOptions::default())
        .unwrap();
    assert_eq!(output_map.full_text, "valueZ*Book");
}
