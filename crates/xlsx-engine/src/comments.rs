//! Spreadsheet comments text extraction for the first XLSX carrier slice.

use quick_xml::escape::{resolve_predefined_entity, unescape};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextSegmentSource};

use crate::cells::{CellContent, CellKey, CellModel, RawElement, SpanOwner, WorksheetModel};
use crate::error::{Result, XlsxError};

#[derive(Debug, Clone)]
pub struct SupportingExtraction {
    pub map: TextOffsetMap,
    pub models: Vec<WorksheetModel>,
    pub span_owners: Vec<SpanOwner>,
    pub incomplete: Vec<String>,
}

pub fn extract(
    sheet_index_base: usize,
    parts: &[(String, String, String)],
) -> Result<SupportingExtraction> {
    let mut sources = Vec::new();
    let mut owners = Vec::new();
    let mut models = Vec::with_capacity(parts.len());
    let mut incomplete = Vec::new();

    for (model_index, (part_name, sheet_name, xml)) in parts.iter().enumerate() {
        let (model, issues) = extract_part(
            sheet_index_base + model_index,
            part_name,
            sheet_name,
            xml,
            &mut sources,
            &mut owners,
        )?;
        incomplete.extend(issues);
        models.push(model);
    }

    let map = TextOffsetMap::from_segment_sources(TextMapFormat::Xlsx, sources)?;
    Ok(SupportingExtraction {
        map,
        models,
        span_owners: owners,
        incomplete,
    })
}

fn extract_part(
    sheet_index: usize,
    part_name: &str,
    sheet_name: &str,
    xml: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) -> Result<(WorksheetModel, Vec<String>)> {
    let mut reader = Reader::from_str(xml);
    let mut cells = Vec::new();
    let mut incomplete = Vec::new();
    let mut comment_ref: Option<String> = None;
    let mut author_capture: Option<TextCapture> = None;
    let mut text_capture: Option<TextCapture> = None;
    let mut text_count = 0;
    let mut author_count = 0;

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
                match local.as_str() {
                    "comment" => {
                        comment_ref = find_attribute(&event, "ref");
                        text_count = 0;
                    }
                    "author" => {
                        author_count += 1;
                        author_capture = Some(TextCapture {
                            raw_start: event_start,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
                            text: String::new(),
                        });
                    }
                    "t" if comment_ref.is_some() => {
                        text_count += 1;
                        if text_count > 1 {
                            incomplete.push(format!(
                                "{part_name}: comment `{}` has multiple rich-text runs; only one-run comments are replaced",
                                comment_ref.as_deref().unwrap_or_default()
                            ));
                        }
                        text_capture = Some(TextCapture {
                            raw_start: event_start,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
                            text: String::new(),
                        });
                    }
                    _ => {}
                }
            }
            Event::Empty(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                if local == "comment" {
                    comment_ref = find_attribute(&event, "ref");
                } else if local == "author" {
                    author_count += 1;
                } else if local == "t" && comment_ref.is_some() {
                    text_count += 1;
                    if text_count == 1 {
                        text_capture = Some(TextCapture {
                            raw_start: event_start,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
                            text: String::new(),
                        });
                    }
                }
            }
            Event::Text(event) => {
                if let Some(capture) = author_capture.as_mut() {
                    capture.text.push_str(&decode_text(&event, part_name)?);
                } else if let Some(capture) = text_capture.as_mut() {
                    capture.text.push_str(&decode_text(&event, part_name)?);
                }
            }
            Event::GeneralRef(event) => {
                let capture = author_capture.as_mut().or(text_capture.as_mut());
                if let Some(capture) = capture {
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
                if local == "author" {
                    if let Some(capture) = author_capture.take() {
                        if !capture.text.is_empty() {
                            let path = format!("/comments[1]/authors[1]/author[{author_count}]");
                            let text = capture.text.clone();
                            sources.push(TextSegmentSource {
                                text: text.clone(),
                                part_name: part_name.to_string(),
                                node_path: path.clone(),
                                stable_id: Some(format!("author[{author_count}]")),
                                element_type: "comment-author".to_string(),
                                node_text_start: 0,
                                node_text_end: text.len(),
                            });
                            owners.push(SpanOwner::Cell(CellKey {
                                sheet_index,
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
                        }
                    }
                } else if local == "t" {
                    if let Some(capture) = text_capture.take() {
                        if text_count == 1 {
                            if let Some(cell_ref) = comment_ref.clone() {
                                if !capture.text.is_empty() {
                                    let path = format!("/{sheet_name}!{cell_ref}:comment[1]");
                                    let text = capture.text.clone();
                                    let span_index = sources.len();
                                    sources.push(TextSegmentSource {
                                        text: text.clone(),
                                        part_name: part_name.to_string(),
                                        node_path: path.clone(),
                                        stable_id: Some(format!("{cell_ref}:comment[1]")),
                                        element_type: "comment".to_string(),
                                        node_text_start: 0,
                                        node_text_end: text.len(),
                                    });
                                    owners.push(SpanOwner::Cell(CellKey {
                                        sheet_index,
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
                        }
                    }
                } else if local == "comment" {
                    comment_ref = None;
                    text_count = 0;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok((
        WorksheetModel {
            name: part_name.to_string(),
            xml: xml.to_string(),
            cells,
            formulas: Vec::new(),
        },
        incomplete,
    ))
}

struct TextCapture {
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

fn find_attribute(event: &quick_xml::events::BytesStart<'_>, local: &str) -> Option<String> {
    event
        .attributes()
        .with_checks(false)
        .flatten()
        .find(|attribute| {
            let key = String::from_utf8_lossy(attribute.key.as_ref());
            key.rsplit(':').next().unwrap_or(key.as_ref()) == local
        })
        .and_then(|attribute| attribute.unescape_value().ok().map(|v| v.into_owned()))
}
