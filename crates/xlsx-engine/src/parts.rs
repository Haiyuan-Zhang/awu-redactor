//! XLSX part scope and V1 incomplete carriers.

pub const MAIN_PART: &str = "xl/workbook.xml";
pub const SHARED_STRINGS_PART: &str = "xl/sharedStrings.xml";

/// XLSX parts that may carry text but are not processed in the first cell slice.
pub fn known_incomplete_parts(entry_names: &[String]) -> Vec<String> {
    let mut out =
        ooxml_core::known_unsupported_carriers(ooxml_core::OfficeFormat::Xlsx, entry_names);
    for name in entry_names {
        if name.starts_with("xl/threadedComments/")
            || name.starts_with("xl/persons/")
            || name.starts_with("xl/tables/")
            || name.starts_with("xl/externalLinks/")
            || name.starts_with("xl/pivotTables/")
            || name.starts_with("xl/pivotCache/")
            || name.starts_with("xl/slicers/")
            || name.starts_with("xl/slicerCaches/")
            || name.starts_with("xl/timelines/")
            || name.starts_with("xl/timelineCaches/")
            || name.starts_with("xl/queryTables/")
            || name.starts_with("xl/media/")
            || name.starts_with("customXml/")
            || name == "docProps/app.xml"
            || name == "docProps/custom.xml"
        {
            out.push(name.clone());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// XML-level XLSX carriers that are outside the V1 text replacement scope.
pub fn known_incomplete_xml(xml: &str, part_name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut reader = quick_xml::reader::Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(quick_xml::events::Event::Start(event))
            | Ok(quick_xml::events::Event::Empty(event)) => {
                let qname = event.name().as_ref().to_vec();
                let raw = String::from_utf8_lossy(&qname);
                let local = raw.rsplit(':').next().unwrap_or(raw.as_ref());
                let label = match local {
                    "definedName" => Some("defined names are not processed in V1"),
                    "hyperlink" => Some("hyperlink targets are not processed in V1"),
                    "tablePart" => Some("table definitions are not processed in V1"),
                    "drawing" | "legacyDrawing" => Some("drawing text/OCR is not processed in V1"),
                    "oleObject" => Some("embedded object text is not processed in V1"),
                    "externalReference" => {
                        Some("external workbook references are not processed in V1")
                    }
                    "pivotCache" | "pivotTable" => {
                        Some("pivot table/cache text is not processed in V1")
                    }
                    "slicer" | "timeline" | "queryTable" => {
                        Some("slicer/timeline/query table text is not processed in V1")
                    }
                    _ => None,
                };
                if let Some(label) = label {
                    let message = format!("{part_name}: {label}");
                    if !out.contains(&message) {
                        out.push(message);
                    }
                }
            }
            Ok(quick_xml::events::Event::Eof) => break,
            Ok(_) => {}
            Err(error) => {
                out.push(format!("{part_name}: XML parse error: {error}"));
                break;
            }
        }
    }
    out
}
