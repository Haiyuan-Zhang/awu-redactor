//! DOCX part scope.

pub const MAIN_PART: &str = "word/document.xml";

/// WordprocessingML parts covered by the run-level V1 extractor.
pub fn text_parts(entry_names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = entry_names
        .iter()
        .filter(|name| {
            *name == MAIN_PART
                || name.starts_with("word/header")
                || name.starts_with("word/footer")
                || *name == "word/footnotes.xml"
                || *name == "word/endnotes.xml"
                || *name == "word/comments.xml"
                || *name == "word/numbering.xml"
                || *name == "word/glossary/document.xml"
        })
        .filter(|name| name.ends_with(".xml"))
        .cloned()
        .collect();

    out.sort_by_key(|name| match name.as_str() {
        MAIN_PART => (0, String::new()),
        name if name.starts_with("word/header") => (1, name.to_string()),
        name if name.starts_with("word/footer") => (2, name.to_string()),
        "word/footnotes.xml" => (3, name.to_string()),
        "word/endnotes.xml" => (4, name.to_string()),
        "word/comments.xml" => (5, name.to_string()),
        "word/glossary/document.xml" => (6, name.to_string()),
        "word/numbering.xml" => (7, name.to_string()),
        _ => (8, name.to_string()),
    });
    out
}

/// DOCX parts that can contain text but are not silently processed in V1.
pub fn known_incomplete_parts(entry_names: &[String]) -> Vec<String> {
    let mut out =
        ooxml_core::known_unsupported_carriers(ooxml_core::OfficeFormat::Docx, entry_names);
    for name in entry_names {
        if name.starts_with("word/commentsExtended")
            || name.starts_with("word/commentsIds")
            || name.starts_with("word/commentsExtensible")
            || name.starts_with("word/people")
            || name.starts_with("word/charts/")
        {
            out.push(name.clone());
        }
    }
    out.sort();
    out.dedup();
    out
}
