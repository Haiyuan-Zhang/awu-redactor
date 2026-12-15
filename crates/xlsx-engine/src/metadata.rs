//! `docProps/core.xml` metadata extraction for XLSX.

use std::collections::HashMap;

use quick_xml::escape::{resolve_predefined_entity, unescape};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextSegmentSource};

use crate::cells::{CellContent, CellKey, CellModel, RawElement, SpanOwner, WorksheetModel};
use crate::comments::SupportingExtraction;
use crate::error::{Result, XlsxError};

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

pub fn extract(
    sheet_index_base: usize,
    part_name: &str,
    xml: &str,
) -> Result<SupportingExtraction> {
    let mut reader = Reader::from_str(xml);
    let mut sources = Vec::new();
    let mut owners = Vec::new();
    let mut cells = Vec::new();
    let mut counters: HashMap<String, usize> = HashMap::new();
    let mut capture: Option<Capture> = None;

    loop {
        let event_start = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|error| XlsxError::Xml {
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
                        return Err(XlsxError::Xml {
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
            Event::Text(event) => {
                if let Some(capture) = capture.as_mut() {
                    capture.text.push_str(&decode_text(&event, part_name)?);
                }
            }
            Event::GeneralRef(event) => {
                if let Some(capture) = capture.as_mut() {
                    let name = String::from_utf8_lossy(event.as_ref()).to_string();
                    let value = resolve_predefined_entity(&name).ok_or_else(|| XlsxError::Xml {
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
                    let span_index = sources.len();
                    let path = capture.path.clone();
                    let text = capture.text.clone();
                    sources.push(TextSegmentSource {
                        text: text.clone(),
                        part_name: part_name.to_string(),
                        node_path: path.clone(),
                        stable_id: Some(path.rsplit('/').next().unwrap_or_default().to_string()),
                        element_type: "metadata".to_string(),
                        node_text_start: 0,
                        node_text_end: text.len(),
                    });
                    owners.push(SpanOwner::Cell(CellKey {
                        sheet_index: sheet_index_base,
                        cell_index: cells.len(),
                    }));
                    cells.push(CellModel {
                        path,
                        text,
                        content: CellContent::Text {
                            value: RawElement {
                                raw_start: capture.raw_start,
                                raw_end: event_end,
                                raw_start_tag: capture.raw_start_tag,
                                tag_name: capture.tag_name,
                                self_closing: false,
                                text: capture.text,
                            },
                        },
                    });
                    let _ = span_index;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    let map = TextOffsetMap::from_segment_sources(TextMapFormat::Xlsx, sources)?;
    Ok(SupportingExtraction {
        map,
        models: vec![WorksheetModel {
            name: part_name.to_string(),
            xml: xml.to_string(),
            cells,
            formulas: Vec::new(),
        }],
        span_owners: owners,
        incomplete: Vec::new(),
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
    let decoded = event.decode().map_err(|error| XlsxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    let unescaped = unescape(&decoded).map_err(|error| XlsxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(unescaped.into_owned())
}

fn local_name(qname: &[u8]) -> String {
    let raw = String::from_utf8_lossy(qname);
    raw.rsplit(':').next().unwrap_or(raw.as_ref()).to_string()
}
