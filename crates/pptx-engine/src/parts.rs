//! PPTX part scope and V1 incomplete carriers.

pub const MAIN_PART: &str = "ppt/presentation.xml";

/// PPTX parts that may carry text but are not processed in V1.
pub fn known_incomplete_parts(entry_names: &[String]) -> Vec<String> {
    let mut out =
        ooxml_core::known_unsupported_carriers(ooxml_core::OfficeFormat::Pptx, entry_names);
    for name in entry_names {
        if name.starts_with("ppt/comments")
            || name.starts_with("ppt/threadedComments/")
            || name.starts_with("ppt/persons/")
            || name.starts_with("ppt/media/")
            || name.starts_with("ppt/activeX/")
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
