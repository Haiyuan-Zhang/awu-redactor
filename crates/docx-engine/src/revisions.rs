//! Detect WordprocessingML carriers that must be reported as INCOMPLETE.

use quick_xml::events::Event;
use quick_xml::reader::Reader;

/// Return stable labels for unsupported WordprocessingML structures.
pub fn detect_unsupported(xml: &str, part_name: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if let Some(label) = unsupported_label(event.name().as_ref(), part_name) {
                    if !found.contains(&label) {
                        found.push(label);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => {
                found.push(format!("{part_name}: XML parse error: {error}"));
                break;
            }
        }
    }
    found
}

fn unsupported_label(local_qname: &[u8], part_name: &str) -> Option<String> {
    let raw = String::from_utf8_lossy(local_qname);
    let local = raw.rsplit(':').next().unwrap_or(raw.as_ref());
    match local {
        "txbxContent" => Some(format!(
            "{part_name}: text box content (`w:txbxContent`) is not processed in V1"
        )),
        "AlternateContent" => Some(format!(
            "{part_name}: alternate content / SmartArt-style carrier is not processed in V1"
        )),
        "instrText" => Some(format!(
            "{part_name}: field instruction text (`w:instrText`) is not processed in V1"
        )),
        _ => None,
    }
}
