//! `docProps/core.xml` metadata extraction and text-preserving rewrite.

use std::collections::HashMap;

use quick_xml::escape::{resolve_predefined_entity, unescape};
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::error::{DocxError, Result};
use crate::runs::{PartModel, RunKey, RunRecord, SpanOwner, TextChunk};
use text_mapping_engine::TextSegmentSource;

const METADATA_FIELDS: &[&str] = &[
    "creator",
    "lastModifiedBy",
    "title",
    "subject",
    "description",
    "keywords",
    "category",
    "identifier",
    "language",
    "version",
    "contentStatus",
    "revision",
];

/// Extract metadata fields as synthetic text runs so the shared replacement
/// planner can treat them uniformly with WordprocessingML runs.
pub fn extract_part(
    part_index: usize,
    part_name: &str,
    xml: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) -> Result<PartModel> {
    let mut reader = Reader::from_str(xml);
    let mut counters: HashMap<String, usize> = HashMap::new();
    let mut runs = Vec::new();
    let mut capture: Option<Capture> = None;

    loop {
        let event_start = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|error| DocxError::Xml {
            part: part_name.to_string(),
            message: error.to_string(),
        })?;
        let event_end = reader.buffer_position() as usize;

        match event {
            Event::Start(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                if METADATA_FIELDS.contains(&local.as_str()) {
                    if capture.is_some() {
                        return Err(DocxError::Xml {
                            part: part_name.to_string(),
                            message: format!("nested metadata field `{local}`"),
                        });
                    }
                    let index = counters.entry(local.clone()).or_insert(0);
                    *index += 1;
                    capture = Some(Capture {
                        path: format!("/core/{local}[{index}]"),
                        raw_start: event_start,
                        raw_start_tag: xml[event_start..event_end].to_string(),
                        tag_name: String::from_utf8_lossy(&qname).to_string(),
                        text: String::new(),
                    });
                }
            }
            Event::Empty(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                if METADATA_FIELDS.contains(&local.as_str()) {
                    let index = counters.entry(local.clone()).or_insert(0);
                    *index += 1;
                    let path = format!("/core/{local}[{index}]");
                    let run_index = runs.len();
                    runs.push(RunRecord {
                        path,
                        raw_start: event_start,
                        raw_end: event_end,
                        chunks: vec![TextChunk {
                            run_start: 0,
                            run_end: 0,
                            raw_start: event_start,
                            raw_end: event_end,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
                            self_closing: true,
                            text: String::new(),
                        }],
                        controls: Vec::new(),
                        has_other_content: false,
                    });
                    let _ = run_index;
                }
            }
            Event::Text(event) => {
                if let Some(capture) = capture.as_mut() {
                    capture.text.push_str(&decode_text(&event, part_name)?);
                }
            }
            Event::GeneralRef(event) => {
                if let Some(capture) = capture.as_mut() {
                    let name = String::from_utf8_lossy(event.as_ref()).to_string();
                    let value = resolve_predefined_entity(&name).ok_or_else(|| DocxError::Xml {
                        part: part_name.to_string(),
                        message: format!("unsupported XML entity reference `&{name};`"),
                    })?;
                    capture.text.push_str(value);
                }
            }
            Event::End(event) => {
                let local = local_name(event.name().as_ref());
                if METADATA_FIELDS.contains(&local.as_str()) {
                    let Some(capture) = capture.take() else {
                        continue;
                    };
                    if capture.text.is_empty() {
                        continue;
                    }
                    let run_index = runs.len();
                    let span_index = sources.len();
                    sources.push(TextSegmentSource {
                        text: capture.text.clone(),
                        part_name: part_name.to_string(),
                        node_path: capture.path.clone(),
                        stable_id: None,
                        element_type: "metadata".to_string(),
                        node_text_start: 0,
                        node_text_end: capture.text.len(),
                    });
                    owners.push(SpanOwner::Run(RunKey {
                        part_index,
                        run_index,
                    }));
                    runs.push(RunRecord {
                        path: capture.path,
                        raw_start: capture.raw_start,
                        raw_end: event_end,
                        chunks: vec![TextChunk {
                            run_start: 0,
                            run_end: capture.text.len(),
                            raw_start: capture.raw_start,
                            raw_end: event_end,
                            raw_start_tag: capture.raw_start_tag,
                            tag_name: capture.tag_name,
                            self_closing: false,
                            text: capture.text,
                        }],
                        controls: Vec::new(),
                        has_other_content: false,
                    });
                    let _ = span_index;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if capture.is_some() {
        return Err(DocxError::Xml {
            part: part_name.to_string(),
            message: "unclosed metadata field".to_string(),
        });
    }

    Ok(PartModel {
        name: part_name.to_string(),
        xml: xml.to_string(),
        runs,
        attributes: Vec::new(),
    })
}

struct Capture {
    path: String,
    raw_start: usize,
    raw_start_tag: String,
    tag_name: String,
    text: String,
}

fn decode_text(event: &quick_xml::events::BytesText<'_>, part_name: &str) -> Result<String> {
    let decoded = event.decode().map_err(|error| DocxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    let unescaped = unescape(&decoded).map_err(|error| DocxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(unescaped.into_owned())
}

fn local_name(qname: &[u8]) -> String {
    let raw = String::from_utf8_lossy(qname);
    raw.rsplit(':').next().unwrap_or(raw.as_ref()).to_string()
}
