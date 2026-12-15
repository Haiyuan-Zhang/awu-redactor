//! WordprocessingML run extraction and text-preserving rewrite.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use quick_xml::escape::{escape, resolve_predefined_entity, unescape};
use quick_xml::events::{BytesDecl, BytesText, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextReplacement, TextSegmentSource};

use crate::error::{DocxError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunKey {
    pub part_index: usize,
    pub run_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttributeKey {
    pub part_index: usize,
    pub attribute_index: usize,
}

#[derive(Debug, Clone)]
pub enum SpanOwner {
    Run(RunKey),
    Attribute(AttributeKey),
    Break,
}

#[derive(Debug, Clone)]
pub struct TextChunk {
    pub run_start: usize,
    pub run_end: usize,
    pub raw_start: usize,
    pub raw_end: usize,
    pub raw_start_tag: String,
    pub tag_name: String,
    pub self_closing: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ControlChunk {
    pub run_start: usize,
    pub run_end: usize,
}

#[derive(Debug, Clone)]
pub struct RunRecord {
    pub path: String,
    pub raw_start: usize,
    pub raw_end: usize,
    pub chunks: Vec<TextChunk>,
    pub controls: Vec<ControlChunk>,
    pub has_other_content: bool,
}

#[derive(Debug, Clone)]
pub struct AttributeRecord {
    pub raw_start: usize,
    pub raw_end: usize,
    pub raw_start_tag: String,
    pub value_range: Range<usize>,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct PartModel {
    pub name: String,
    pub xml: String,
    pub runs: Vec<RunRecord>,
    pub attributes: Vec<AttributeRecord>,
}

#[derive(Debug, Clone)]
pub struct ExtractedRuns {
    pub map: TextOffsetMap,
    pub parts: Vec<PartModel>,
    pub span_owners: Vec<SpanOwner>,
}

#[derive(Debug, Clone)]
pub struct RunEdit {
    pub range: Range<usize>,
    pub replacement: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AttributeEdit {
    pub range: Range<usize>,
    pub replacement: Option<String>,
}

#[derive(Debug, Clone)]
struct ChunkEdit {
    pub range: Range<usize>,
    pub replacement: Option<String>,
}

#[derive(Debug, Clone)]
struct PathFrame {
    path: String,
    stable_id: Option<String>,
}

#[derive(Debug, Clone)]
struct RunBuilder {
    path: String,
    stable_id: Option<String>,
    text: String,
    raw_start: usize,
    chunks: Vec<TextChunk>,
    controls: Vec<ControlChunk>,
    has_other_content: bool,
}

#[derive(Debug, Clone)]
struct TextCapture {
    run_start: usize,
    raw_start: usize,
    raw_start_tag: String,
    tag_name: String,
    text: String,
}

#[derive(Debug, Clone)]
struct ControlCapture {
    run_start: usize,
    kind: &'static str,
}

/// Extract run-level logical text and source spans from decoded XML parts.
pub fn extract(parts: &[(String, String)]) -> Result<ExtractedRuns> {
    let mut sources: Vec<TextSegmentSource> = Vec::new();
    let mut owners: Vec<SpanOwner> = Vec::new();
    let mut models = Vec::with_capacity(parts.len());

    for (part_index, (part_name, xml)) in parts.iter().enumerate() {
        let source_start = sources.len();
        let model = if part_name == "docProps/core.xml" {
            crate::metadata::extract_part(part_index, part_name, xml, &mut sources, &mut owners)?
        } else {
            extract_part(part_index, part_name, xml, &mut sources, &mut owners)?
        };
        models.push(model);
        if part_index + 1 < parts.len() && sources.len() > source_start {
            sources.push(TextSegmentSource {
                text: "\n".to_string(),
                part_name: part_name.clone(),
                node_path: "/part-boundary".to_string(),
                stable_id: None,
                element_type: "part-break".to_string(),
                node_text_start: 0,
                node_text_end: 1,
            });
            owners.push(SpanOwner::Break);
        }
    }

    let map = TextOffsetMap::from_segment_sources(TextMapFormat::Docx, sources)?;
    Ok(ExtractedRuns {
        map,
        parts: models,
        span_owners: owners,
    })
}

/// Build replacement bytes for every modified part.
pub fn rewrite_replacements(
    extracted: &ExtractedRuns,
    replacements: &[TextReplacement],
) -> Result<HashMap<String, Vec<u8>>> {
    let plans = extracted.map.plan_replacements(replacements)?;
    let mut edits_by_run: BTreeMap<RunKey, Vec<RunEdit>> = BTreeMap::new();
    let mut edits_by_attribute: BTreeMap<AttributeKey, Vec<AttributeEdit>> = BTreeMap::new();
    let mut touched_parts: BTreeMap<usize, ()> = BTreeMap::new();

    for plan in &plans {
        for span_replacement in &plan.span_replacements {
            match extracted.span_owners.get(span_replacement.span_index) {
                Some(SpanOwner::Run(key)) => {
                    edits_by_run.entry(*key).or_default().push(RunEdit {
                        range: span_replacement.node_text_range.clone(),
                        replacement: span_replacement.replacement.clone(),
                    });
                    touched_parts.insert(key.part_index, ());
                }
                Some(SpanOwner::Attribute(key)) => {
                    edits_by_attribute
                        .entry(*key)
                        .or_default()
                        .push(AttributeEdit {
                            range: span_replacement.node_text_range.clone(),
                            replacement: span_replacement.replacement.clone(),
                        });
                    touched_parts.insert(key.part_index, ());
                }
                Some(SpanOwner::Break) => {
                    return Err(DocxError::UnsupportedCarrier(
                        "replacement intersects a paragraph/part break span".to_string(),
                    ));
                }
                None => {
                    return Err(DocxError::MissingExtraction);
                }
            }
        }
    }

    let mut output = HashMap::new();
    for part_index in touched_parts.keys().copied() {
        let part = extracted
            .parts
            .get(part_index)
            .ok_or(DocxError::MissingExtraction)?;
        let mut part_edits: BTreeMap<usize, Vec<RunEdit>> = BTreeMap::new();
        for (key, edits) in &edits_by_run {
            if key.part_index == part_index {
                part_edits.insert(key.run_index, edits.clone());
            }
        }
        let mut attribute_edits: BTreeMap<usize, Vec<AttributeEdit>> = BTreeMap::new();
        for (key, edits) in &edits_by_attribute {
            if key.part_index == part_index {
                attribute_edits.insert(key.attribute_index, edits.clone());
            }
        }
        let new_xml = rewrite_part(part, part_edits, attribute_edits)?;
        if new_xml != part.xml {
            output.insert(part.name.clone(), new_xml.into_bytes());
        }
    }
    Ok(output)
}

fn extract_part(
    part_index: usize,
    part_name: &str,
    xml: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) -> Result<PartModel> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<PathFrame> = Vec::new();
    let mut counters: HashMap<String, HashMap<String, usize>> = HashMap::new();
    let mut current_run: Option<RunBuilder> = None;
    let mut current_text: Option<TextCapture> = None;
    let mut current_control: Option<ControlCapture> = None;
    let mut runs: Vec<RunRecord> = Vec::new();
    let mut attributes: Vec<AttributeRecord> = Vec::new();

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
                let depth = stack.len();
                let parent_path = stack
                    .last()
                    .map(|frame| frame.path.clone())
                    .unwrap_or_default();
                let path_name = path_component(&local, depth == 0);
                let index = path_name.as_ref().and_then(|name| {
                    if depth == 0 || name == "body" {
                        None
                    } else {
                        let slot = counters
                            .entry(parent_path.clone())
                            .or_default()
                            .entry(name.clone())
                            .or_insert(0);
                        *slot += 1;
                        Some(*slot)
                    }
                });
                let path = match (path_name, index) {
                    (Some(name), Some(index)) => format!("{parent_path}/{name}[{index}]"),
                    (Some(name), None) => format!("{parent_path}/{name}"),
                    _ => parent_path,
                };
                capture_attribute(
                    part_index,
                    part_name,
                    &local,
                    &event,
                    &path,
                    event_start,
                    event_end,
                    xml,
                    sources,
                    owners,
                    &mut attributes,
                )?;
                let own_stable_id = if local == "p" {
                    find_attribute(&event, "paraId").map(|(_, value)| value)
                } else {
                    None
                };
                let stable_id =
                    own_stable_id.or_else(|| stack.last().and_then(|f| f.stable_id.clone()));
                stack.push(PathFrame {
                    path: path.clone(),
                    stable_id: stable_id.clone(),
                });

                if local == "r" {
                    if current_run.is_some() {
                        return Err(DocxError::Xml {
                            part: part_name.to_string(),
                            message: "nested w:r elements".to_string(),
                        });
                    }
                    current_run = Some(RunBuilder {
                        path,
                        stable_id,
                        text: String::new(),
                        raw_start: event_start,
                        chunks: Vec::new(),
                        controls: Vec::new(),
                        has_other_content: false,
                    });
                } else if is_text_local(&local) {
                    if current_run.is_some() {
                        let tag_name = String::from_utf8_lossy(&qname).to_string();
                        current_text = Some(TextCapture {
                            run_start: current_run
                                .as_ref()
                                .map(|r| r.text.len())
                                .unwrap_or_default(),
                            raw_start: event_start,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name,
                            text: String::new(),
                        });
                    }
                } else if let Some(kind) = control_kind(&local) {
                    if current_run.is_some() {
                        current_control = Some(ControlCapture {
                            run_start: current_run
                                .as_ref()
                                .map(|r| r.text.len())
                                .unwrap_or_default(),
                            kind,
                        });
                    }
                } else if let Some(run) = current_run.as_mut() {
                    if !matches!(
                        local.as_str(),
                        "rPr"
                            | "t"
                            | "delText"
                            | "tab"
                            | "br"
                            | "cr"
                            | "noBreakHyphen"
                            | "softHyphen"
                    ) {
                        run.has_other_content = true;
                    }
                }
            }
            Event::Empty(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                let depth = stack.len();
                let parent_path = stack
                    .last()
                    .map(|frame| frame.path.clone())
                    .unwrap_or_default();
                let path_name = path_component(&local, depth == 0);
                let index = path_name.as_ref().and_then(|name| {
                    if depth == 0 || name == "body" {
                        None
                    } else {
                        let slot = counters
                            .entry(parent_path.clone())
                            .or_default()
                            .entry(name.clone())
                            .or_insert(0);
                        *slot += 1;
                        Some(*slot)
                    }
                });
                let path = match (path_name, index) {
                    (Some(name), Some(index)) => format!("{parent_path}/{name}[{index}]"),
                    (Some(name), None) => format!("{parent_path}/{name}"),
                    _ => parent_path,
                };
                capture_attribute(
                    part_index,
                    part_name,
                    &local,
                    &event,
                    &path,
                    event_start,
                    event_end,
                    xml,
                    sources,
                    owners,
                    &mut attributes,
                )?;
                let stable_id = if local == "p" {
                    find_attribute(&event, "paraId").map(|(_, value)| value)
                } else {
                    stack.last().and_then(|f| f.stable_id.clone())
                };

                if is_text_local(&local) {
                    if let Some(run) = current_run.as_mut() {
                        let tag_name = String::from_utf8_lossy(&qname).to_string();
                        let run_start = run.text.len();
                        run.chunks.push(TextChunk {
                            run_start,
                            run_end: run_start,
                            raw_start: event_start,
                            raw_end: event_end,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name,
                            self_closing: true,
                            text: String::new(),
                        });
                    }
                } else if let Some(kind) = control_kind(&local) {
                    if let Some(run) = current_run.as_mut() {
                        let start = run.text.len();
                        run.text.push_str(control_text(kind));
                        run.controls.push(ControlChunk {
                            run_start: start,
                            run_end: run.text.len(),
                        });
                    }
                } else if local == "p" {
                    append_break(
                        part_name,
                        &format!("{path}/break"),
                        stable_id.as_deref(),
                        sources,
                        owners,
                    );
                } else if let Some(run) = current_run.as_mut() {
                    if !matches!(
                        local.as_str(),
                        "rPr"
                            | "t"
                            | "delText"
                            | "tab"
                            | "br"
                            | "cr"
                            | "noBreakHyphen"
                            | "softHyphen"
                    ) {
                        run.has_other_content = true;
                    }
                }
            }
            Event::Text(event) => {
                if let Some(capture) = current_text.as_mut() {
                    capture.text.push_str(&decode_text(&event, part_name)?);
                }
            }
            Event::CData(event) => {
                if let Some(capture) = current_text.as_mut() {
                    let text = event.decode().map_err(|error| DocxError::Xml {
                        part: part_name.to_string(),
                        message: error.to_string(),
                    })?;
                    capture.text.push_str(&text);
                }
            }
            Event::GeneralRef(event) => {
                if let Some(capture) = current_text.as_mut() {
                    let name = String::from_utf8_lossy(event.as_ref()).to_string();
                    let value = resolve_predefined_entity(&name).ok_or_else(|| DocxError::Xml {
                        part: part_name.to_string(),
                        message: format!("unsupported XML entity reference `&{name};`"),
                    })?;
                    capture.text.push_str(value);
                }
            }
            Event::End(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                if is_text_local(&local) {
                    if let Some(capture) = current_text.take() {
                        if let Some(run) = current_run.as_mut() {
                            let run_start = capture.run_start;
                            let run_end = run_start + capture.text.len();
                            run.text.push_str(&capture.text);
                            run.chunks.push(TextChunk {
                                run_start,
                                run_end,
                                raw_start: capture.raw_start,
                                raw_end: event_end,
                                raw_start_tag: capture.raw_start_tag,
                                tag_name: capture.tag_name,
                                self_closing: false,
                                text: capture.text,
                            });
                        }
                    }
                } else if let Some(capture) = current_control.take() {
                    if let Some(run) = current_run.as_mut() {
                        let run_start = capture.run_start;
                        run.text.push_str(control_text(capture.kind));
                        run.controls.push(ControlChunk {
                            run_start,
                            run_end: run.text.len(),
                        });
                    }
                } else if local == "r" {
                    if let Some(run) = current_run.take() {
                        if !run.text.is_empty() {
                            sources.push(TextSegmentSource {
                                text: run.text.clone(),
                                part_name: part_name.to_string(),
                                node_path: run.path.clone(),
                                stable_id: run.stable_id.clone(),
                                element_type: "run".to_string(),
                                node_text_start: 0,
                                node_text_end: run.text.len(),
                            });
                            owners.push(SpanOwner::Run(RunKey {
                                part_index,
                                run_index: runs.len(),
                            }));
                            runs.push(RunRecord {
                                path: run.path,
                                raw_start: run.raw_start,
                                raw_end: event_end,
                                chunks: run.chunks,
                                controls: run.controls,
                                has_other_content: run.has_other_content,
                            });
                        }
                    }
                } else if local == "p" {
                    let frame = stack.last().cloned();
                    if let Some(frame) = frame {
                        append_break(
                            part_name,
                            &format!("{}/break", frame.path),
                            frame.stable_id.as_deref(),
                            sources,
                            owners,
                        );
                    }
                }
                if let Some(frame) = stack.pop() {
                    if frame.path.is_empty() {
                        // Root frame has no path contribution.
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if current_run.is_some() || current_text.is_some() || current_control.is_some() {
        return Err(DocxError::Xml {
            part: part_name.to_string(),
            message: "unclosed run/text/control element".to_string(),
        });
    }

    Ok(PartModel {
        name: part_name.to_string(),
        xml: xml.to_string(),
        runs,
        attributes,
    })
}

#[allow(clippy::too_many_arguments)]
fn capture_attribute(
    part_index: usize,
    part_name: &str,
    local: &str,
    event: &quick_xml::events::BytesStart<'_>,
    path: &str,
    event_start: usize,
    event_end: usize,
    xml: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
    attributes: &mut Vec<AttributeRecord>,
) -> Result<()> {
    let attribute_local = match local {
        "ins" | "del" | "moveFrom" | "moveTo" => "author",
        "lvlText" => "val",
        _ => return Ok(()),
    };
    let Some((_, text)) = find_attribute(event, attribute_local) else {
        return Ok(());
    };
    if text.is_empty() {
        return Ok(());
    }
    let raw_start_tag = xml[event_start..event_end].to_string();
    let Some(value_range) = find_attribute_value_range(&raw_start_tag, attribute_local) else {
        return Err(DocxError::Xml {
            part: part_name.to_string(),
            message: format!("cannot locate `{attribute_local}` attribute in `{path}`"),
        });
    };
    let element_type = match local {
        "lvlText" => "numbering-text",
        _ => "revision-author",
    };
    let attribute_index = attributes.len();
    let stable_id = format!("{path}#{attribute_local}");
    sources.push(TextSegmentSource {
        text: text.clone(),
        part_name: part_name.to_string(),
        node_path: path.to_string(),
        stable_id: Some(stable_id),
        element_type: element_type.to_string(),
        node_text_start: 0,
        node_text_end: text.len(),
    });
    owners.push(SpanOwner::Attribute(AttributeKey {
        part_index,
        attribute_index,
    }));
    attributes.push(AttributeRecord {
        raw_start: event_start,
        raw_end: event_end,
        raw_start_tag,
        value_range,
        text,
    });
    Ok(())
}

fn append_break(
    part_name: &str,
    path: &str,
    stable_id: Option<&str>,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) {
    sources.push(TextSegmentSource {
        text: "\n".to_string(),
        part_name: part_name.to_string(),
        node_path: path.to_string(),
        stable_id: stable_id.map(str::to_string),
        element_type: "paragraph-break".to_string(),
        node_text_start: 0,
        node_text_end: 1,
    });
    owners.push(SpanOwner::Break);
}

fn rewrite_part(
    part: &PartModel,
    edits_by_run: BTreeMap<usize, Vec<RunEdit>>,
    edits_by_attribute: BTreeMap<usize, Vec<AttributeEdit>>,
) -> Result<String> {
    let mut raw_edits: Vec<(Range<usize>, String)> = Vec::new();

    for (run_index, mut edits) in edits_by_run {
        let run = part
            .runs
            .get(run_index)
            .ok_or(DocxError::MissingExtraction)?;
        edits.sort_by_key(|edit| (edit.range.start, edit.range.end));

        for edit in &edits {
            if run
                .controls
                .iter()
                .any(|control| ranges_intersect(&edit.range, control.run_start..control.run_end))
            {
                return Err(DocxError::UnsupportedCarrier(format!(
                    "replacement intersects tab/break control in `{}`",
                    run.path
                )));
            }
        }

        let mut chunk_edits: Vec<Vec<ChunkEdit>> = vec![Vec::new(); run.chunks.len()];
        for edit in &edits {
            let mut pieces = Vec::new();
            for (chunk_index, chunk) in run.chunks.iter().enumerate() {
                if let Some(intersection) =
                    intersect_range(&edit.range, chunk.run_start..chunk.run_end)
                {
                    pieces.push((chunk_index, intersection));
                }
            }
            if pieces.is_empty() {
                return Err(DocxError::UnsupportedCarrier(format!(
                    "replacement range does not map to text in `{}`",
                    run.path
                )));
            }
            for (piece_index, (chunk_index, range)) in pieces.into_iter().enumerate() {
                let chunk = &run.chunks[chunk_index];
                chunk_edits[chunk_index].push(ChunkEdit {
                    range: range.start - chunk.run_start..range.end - chunk.run_start,
                    replacement: (piece_index == 0)
                        .then(|| edit.replacement.clone().unwrap_or_default()),
                });
            }
        }

        let mut new_texts = Vec::with_capacity(run.chunks.len());
        for (chunk_index, chunk) in run.chunks.iter().enumerate() {
            let mut text = chunk.text.clone();
            let edits = &mut chunk_edits[chunk_index];
            edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
            for edit in edits.iter().rev() {
                text.replace_range(
                    edit.range.clone(),
                    edit.replacement.as_deref().unwrap_or(""),
                );
            }
            new_texts.push(text);
        }

        let run_is_empty = !run.has_other_content
            && run.controls.is_empty()
            && new_texts.iter().all(|text| text.is_empty());
        if run_is_empty {
            raw_edits.push((run.raw_start..run.raw_end, String::new()));
            continue;
        }

        for (chunk, new_text) in run.chunks.iter().zip(new_texts) {
            if new_text == chunk.text && !new_text.is_empty() {
                continue;
            }
            if new_text.is_empty() {
                raw_edits.push((chunk.raw_start..chunk.raw_end, String::new()));
            } else {
                raw_edits.push((
                    chunk.raw_start..chunk.raw_end,
                    render_text_element(chunk, &new_text),
                ));
            }
        }
    }

    for (attribute_index, mut edits) in edits_by_attribute {
        let attribute = part
            .attributes
            .get(attribute_index)
            .ok_or(DocxError::MissingExtraction)?;
        edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
        let new_text = apply_text_edits(&attribute.text, edits)?;
        if new_text != attribute.text {
            raw_edits.push((
                attribute.raw_start..attribute.raw_end,
                render_attribute_start_tag(attribute, &new_text),
            ));
        }
    }

    raw_edits.sort_by_key(|(range, _)| range.start);
    for pair in raw_edits.windows(2) {
        if pair[0].0.end > pair[1].0.start {
            return Err(DocxError::Xml {
                part: part.name.clone(),
                message: "overlapping raw XML edits".to_string(),
            });
        }
    }

    let mut xml = part.xml.clone();
    for (range, replacement) in raw_edits.into_iter().rev() {
        xml.replace_range(range, &replacement);
    }
    normalize_xml_declaration(&xml, &part.name)
}

fn render_text_element(chunk: &TextChunk, text: &str) -> String {
    let escaped = escape(text).into_owned();
    let mut start_tag = chunk.raw_start_tag.clone();
    let needs_space = text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace);
    if needs_space && !start_tag.contains("xml:space") {
        if let Some(pos) = start_tag.rfind('>') {
            let insert_pos = if start_tag[..pos].ends_with('/') {
                pos - 1
            } else {
                pos
            };
            start_tag.insert_str(insert_pos, " xml:space=\"preserve\"");
        }
    }

    if chunk.self_closing {
        if text.is_empty() {
            start_tag
        } else if let Some(stripped) = start_tag.trim_end().strip_suffix("/>") {
            format!("{stripped}>{escaped}</{}>", chunk.tag_name)
        } else {
            format!("{start_tag}{escaped}</{}>", chunk.tag_name)
        }
    } else {
        format!("{start_tag}{escaped}</{}>", chunk.tag_name)
    }
}

fn render_attribute_start_tag(attribute: &AttributeRecord, text: &str) -> String {
    let escaped = escape(text).into_owned();
    let mut start_tag = attribute.raw_start_tag.clone();
    start_tag.replace_range(attribute.value_range.clone(), &escaped);
    start_tag
}

fn apply_text_edits(text: &str, mut edits: Vec<AttributeEdit>) -> Result<String> {
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
    let mut output = text.to_string();
    for edit in edits.iter().rev() {
        if edit.range.end > output.len()
            || !output.is_char_boundary(edit.range.start)
            || !output.is_char_boundary(edit.range.end)
        {
            return Err(DocxError::UnsupportedCarrier(
                "replacement range outside attribute text".to_string(),
            ));
        }
        output.replace_range(
            edit.range.clone(),
            edit.replacement.as_deref().unwrap_or_default(),
        );
    }
    Ok(output)
}

fn normalize_xml_declaration(xml: &str, part_name: &str) -> Result<String> {
    let Some(start) = xml.find("<?xml") else {
        return Ok(xml.to_string());
    };
    let Some(end) = xml[start..].find("?>").map(|offset| start + offset) else {
        return Ok(xml.to_string());
    };
    let decl = &xml[start..end + 2];
    let mut reader = Reader::from_str(decl);
    let event = reader.read_event().map_err(|error| DocxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    let Event::Decl(source_decl) = event else {
        return Ok(xml.to_string());
    };
    let version = source_decl
        .version()
        .ok()
        .map(|value| String::from_utf8_lossy(&value).to_string())
        .unwrap_or_else(|| "1.0".to_string());
    let standalone = source_decl
        .standalone()
        .and_then(|value| value.ok())
        .map(|value| String::from_utf8_lossy(&value).to_string());
    let mut writer = Writer::new(Vec::new());
    writer
        .write_event(Event::Decl(BytesDecl::new(
            &version,
            Some("UTF-8"),
            standalone.as_deref(),
        )))
        .map_err(|error| DocxError::Xml {
            part: part_name.to_string(),
            message: error.to_string(),
        })?;
    let new_decl = String::from_utf8(writer.into_inner()).map_err(|error| DocxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(format!("{}{}{}", &xml[..start], new_decl, &xml[end + 2..]))
}

fn decode_text(event: &BytesText<'_>, part_name: &str) -> Result<String> {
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

fn find_attribute_value_range(start_tag: &str, local: &str) -> Option<Range<usize>> {
    let bytes = start_tag.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let Some(eq) = start_tag[index..].find('=').map(|offset| index + offset) else {
            break;
        };
        let key_start = start_tag[..eq]
            .rfind(|c: char| c.is_whitespace() || c == '<')
            .map(|offset| offset + 1)
            .unwrap_or(0);
        let key = &start_tag[key_start..eq];
        let value_start = start_tag[eq + 1..]
            .find(['"', '\''])
            .map(|offset| eq + 1 + offset)?;
        let quote = start_tag.as_bytes()[value_start];
        let value_end = start_tag[value_start + 1..]
            .find(quote as char)
            .map(|offset| value_start + 1 + offset)?;
        if key == local || key.ends_with(&format!(":{local}")) {
            return Some(value_start + 1..value_end);
        }
        index = value_end + 1;
    }
    None
}

fn is_text_local(local: &str) -> bool {
    matches!(local, "t" | "delText")
}

fn path_component(local: &str, is_root: bool) -> Option<String> {
    if is_root
        && matches!(
            local,
            "document" | "hdr" | "ftr" | "footnotes" | "endnotes" | "comments"
        )
    {
        return None;
    }
    match local {
        "body" | "p" | "tbl" | "tr" | "tc" | "r" | "comment" | "footnote" | "endnote" | "sdt"
        | "sdtContent" | "hyperlink" | "fldSimple" | "ins" | "del" | "moveFrom" | "moveTo"
        | "numbering" | "abstractNum" | "lvl" | "lvlText" | "num" | "docPart" | "docPartObj"
        | "docPartBody" | "docPartPr" | "docPartGallery" | "docPartUnique" => {
            Some(local.to_string())
        }
        _ => None,
    }
}

fn control_kind(local: &str) -> Option<&'static str> {
    match local {
        "tab" => Some("tab"),
        "br" | "cr" => Some("break"),
        "noBreakHyphen" => Some("hyphen"),
        "softHyphen" => Some("soft-hyphen"),
        _ => None,
    }
}

fn control_text(kind: &str) -> &'static str {
    match kind {
        "tab" => "\t",
        "break" => "\n",
        "hyphen" => "-",
        _ => "\u{00AD}",
    }
}

fn find_attribute(
    event: &quick_xml::events::BytesStart<'_>,
    local: &str,
) -> Option<(String, String)> {
    event
        .attributes()
        .with_checks(false)
        .flatten()
        .find(|attribute| {
            let key = String::from_utf8_lossy(attribute.key.as_ref());
            key.rsplit(':').next().unwrap_or(key.as_ref()) == local
        })
        .and_then(|attribute| {
            let value = attribute.unescape_value().ok()?.into_owned();
            Some((
                String::from_utf8_lossy(attribute.key.as_ref()).to_string(),
                value,
            ))
        })
}

fn ranges_intersect(left: &Range<usize>, right: Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

fn intersect_range(left: &Range<usize>, right: Range<usize>) -> Option<Range<usize>> {
    let start = left.start.max(right.start);
    let end = left.end.min(right.end);
    (start < end).then_some(start..end)
}
