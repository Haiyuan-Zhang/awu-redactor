//! DrawingML run extraction and text-preserving rewrite.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use quick_xml::escape::{escape, resolve_predefined_entity, unescape};
use quick_xml::events::{BytesDecl, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextReplacement, TextSegmentSource};

use crate::error::{PptxError, Result};
use crate::presentation::PartInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunKey {
    pub part_index: usize,
    pub run_index: usize,
}

#[derive(Debug, Clone)]
pub enum SpanOwner {
    Run(RunKey),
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
pub struct PartModel {
    pub name: String,
    pub xml: String,
    pub runs: Vec<RunRecord>,
}

#[derive(Debug, Clone)]
pub struct ExtractedRuns {
    pub map: TextOffsetMap,
    pub parts: Vec<PartModel>,
    pub span_owners: Vec<SpanOwner>,
}

#[derive(Debug, Clone)]
struct RunEdit {
    range: Range<usize>,
    replacement: Option<String>,
}

#[derive(Debug, Clone)]
struct ChunkEdit {
    range: Range<usize>,
    replacement: Option<String>,
}

#[derive(Debug, Clone)]
struct PathFrame {
    path: String,
}

#[derive(Debug, Clone)]
struct RunBuilder {
    path: String,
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

pub fn extract(parts: &[(PartInfo, String)]) -> Result<ExtractedRuns> {
    let mut sources = Vec::new();
    let mut owners = Vec::new();
    let mut models = Vec::with_capacity(parts.len());

    for (part_index, (info, xml)) in parts.iter().enumerate() {
        let source_start = sources.len();
        let model = extract_part(part_index, info, xml, &mut sources, &mut owners)?;
        models.push(model);
        if part_index + 1 < parts.len() && sources.len() > source_start {
            sources.push(TextSegmentSource {
                text: "\n".to_string(),
                part_name: info.name.clone(),
                node_path: "/part-boundary".to_string(),
                stable_id: None,
                element_type: "part-break".to_string(),
                node_text_start: 0,
                node_text_end: 1,
            });
            owners.push(SpanOwner::Break);
        }
    }

    let map = TextOffsetMap::from_segment_sources(TextMapFormat::Pptx, sources)?;
    Ok(ExtractedRuns {
        map,
        parts: models,
        span_owners: owners,
    })
}

pub fn rewrite_replacements(
    extracted: &ExtractedRuns,
    replacements: &[TextReplacement],
) -> Result<HashMap<String, Vec<u8>>> {
    let plans = extracted.map.plan_replacements(replacements)?;
    let mut edits_by_run: BTreeMap<RunKey, Vec<RunEdit>> = BTreeMap::new();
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
                Some(SpanOwner::Break) => {
                    return Err(PptxError::UnsupportedCarrier(
                        "replacement intersects a paragraph/part break span".to_string(),
                    ));
                }
                None => return Err(PptxError::MissingExtraction),
            }
        }
    }

    let mut output = HashMap::new();
    for part_index in touched_parts.keys().copied() {
        let part = extracted
            .parts
            .get(part_index)
            .ok_or(PptxError::MissingExtraction)?;
        let mut part_edits: BTreeMap<usize, Vec<RunEdit>> = BTreeMap::new();
        for (key, edits) in &edits_by_run {
            if key.part_index == part_index {
                part_edits.insert(key.run_index, edits.clone());
            }
        }
        let new_xml = rewrite_part(part, part_edits)?;
        if new_xml != part.xml {
            output.insert(part.name.clone(), new_xml.into_bytes());
        }
    }
    Ok(output)
}

fn extract_part(
    part_index: usize,
    info: &PartInfo,
    xml: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) -> Result<PartModel> {
    let mut reader = Reader::from_str(xml);
    let mut stack = vec![PathFrame {
        path: info.prefix.clone(),
    }];
    let mut counters: HashMap<String, HashMap<String, usize>> = HashMap::new();
    let mut current_run: Option<RunBuilder> = None;
    let mut current_text: Option<TextCapture> = None;
    let mut current_control: Option<ControlCapture> = None;
    let mut runs = Vec::new();

    loop {
        let event_start = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|error| PptxError::Xml {
            part: info.name.clone(),
            message: error.to_string(),
        })?;
        let event_end = reader.buffer_position() as usize;

        match event {
            Event::Start(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                let parent_path = stack
                    .last()
                    .map(|frame| frame.path.clone())
                    .unwrap_or_default();
                let path_name = path_component(&local);
                let index = path_name.as_ref().map(|name| {
                    let slot = counters
                        .entry(parent_path.clone())
                        .or_default()
                        .entry(name.clone())
                        .or_insert(0);
                    *slot += 1;
                    *slot
                });
                let path = match (path_name, index) {
                    (Some(name), Some(index)) => format!("{parent_path}/{name}[{index}]"),
                    (Some(name), None) => format!("{parent_path}/{name}"),
                    _ => parent_path,
                };
                stack.push(PathFrame { path: path.clone() });

                if local == "r" {
                    if current_run.is_some() {
                        return Err(PptxError::Xml {
                            part: info.name.clone(),
                            message: "nested a:r elements".to_string(),
                        });
                    }
                    current_run = Some(RunBuilder {
                        path,
                        text: String::new(),
                        raw_start: event_start,
                        chunks: Vec::new(),
                        controls: Vec::new(),
                        has_other_content: false,
                    });
                } else if local == "t" {
                    if current_run.is_some() {
                        current_text = Some(TextCapture {
                            run_start: current_run
                                .as_ref()
                                .map(|r| r.text.len())
                                .unwrap_or_default(),
                            raw_start: event_start,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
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
                        "t" | "br" | "tab" | "fld" | "rPr" | "endParaRPr"
                    ) {
                        run.has_other_content = true;
                    }
                }
            }
            Event::Empty(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                let parent_path = stack
                    .last()
                    .map(|frame| frame.path.clone())
                    .unwrap_or_default();
                let path_name = path_component(&local);
                let index = path_name.as_ref().map(|name| {
                    let slot = counters
                        .entry(parent_path.clone())
                        .or_default()
                        .entry(name.clone())
                        .or_insert(0);
                    *slot += 1;
                    *slot
                });
                let path = match (path_name, index) {
                    (Some(name), Some(index)) => format!("{parent_path}/{name}[{index}]"),
                    (Some(name), None) => format!("{parent_path}/{name}"),
                    _ => parent_path,
                };

                if local == "t" {
                    if let Some(run) = current_run.as_mut() {
                        let run_start = run.text.len();
                        run.chunks.push(TextChunk {
                            run_start,
                            run_end: run_start,
                            raw_start: event_start,
                            raw_end: event_end,
                            raw_start_tag: xml[event_start..event_end].to_string(),
                            tag_name: String::from_utf8_lossy(&qname).to_string(),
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
                    append_break(info, &path, sources, owners);
                }
            }
            Event::Text(event) => {
                if let Some(capture) = current_text.as_mut() {
                    capture.text.push_str(&decode_text(&event, &info.name)?);
                }
            }
            Event::GeneralRef(event) => {
                if let Some(capture) = current_text.as_mut() {
                    let name = String::from_utf8_lossy(event.as_ref()).to_string();
                    let value = resolve_predefined_entity(&name).ok_or_else(|| PptxError::Xml {
                        part: info.name.clone(),
                        message: format!("unsupported XML entity reference `&{name};`"),
                    })?;
                    capture.text.push_str(value);
                }
            }
            Event::End(event) => {
                let local = local_name(event.name().as_ref());
                if local == "t" {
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
                        let start = capture.run_start;
                        run.text.push_str(control_text(capture.kind));
                        run.controls.push(ControlChunk {
                            run_start: start,
                            run_end: run.text.len(),
                        });
                    }
                } else if local == "r" {
                    if let Some(run) = current_run.take() {
                        if !run.text.is_empty() {
                            let span_index = sources.len();
                            sources.push(TextSegmentSource {
                                text: run.text.clone(),
                                part_name: info.name.clone(),
                                node_path: run.path.clone(),
                                stable_id: None,
                                element_type: "shape-run".to_string(),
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
                            let _ = span_index;
                        }
                    }
                } else if local == "p" {
                    if let Some(frame) = stack.last().cloned() {
                        append_break(info, &format!("{}/break", frame.path), sources, owners);
                    }
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(PartModel {
        name: info.name.clone(),
        xml: xml.to_string(),
        runs,
    })
}

fn append_break(
    info: &PartInfo,
    path: &str,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) {
    sources.push(TextSegmentSource {
        text: "\n".to_string(),
        part_name: info.name.clone(),
        node_path: path.to_string(),
        stable_id: None,
        element_type: "paragraph-break".to_string(),
        node_text_start: 0,
        node_text_end: 1,
    });
    owners.push(SpanOwner::Break);
}

fn rewrite_part(part: &PartModel, edits_by_run: BTreeMap<usize, Vec<RunEdit>>) -> Result<String> {
    let mut raw_edits: Vec<(Range<usize>, String)> = Vec::new();

    for (run_index, mut edits) in edits_by_run {
        let run = part
            .runs
            .get(run_index)
            .ok_or(PptxError::MissingExtraction)?;
        edits.sort_by_key(|edit| (edit.range.start, edit.range.end));

        for edit in &edits {
            if run
                .controls
                .iter()
                .any(|control| ranges_intersect(&edit.range, control.run_start..control.run_end))
            {
                return Err(PptxError::UnsupportedCarrier(format!(
                    "replacement intersects break/tab control in `{}`",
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
                return Err(PptxError::UnsupportedCarrier(format!(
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

    raw_edits.sort_by_key(|(range, _)| range.start);
    for pair in raw_edits.windows(2) {
        if pair[0].0.end > pair[1].0.start {
            return Err(PptxError::Xml {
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

fn normalize_xml_declaration(xml: &str, part_name: &str) -> Result<String> {
    let Some(start) = xml.find("<?xml") else {
        return Ok(xml.to_string());
    };
    let Some(end) = xml[start..].find("?>").map(|offset| start + offset) else {
        return Ok(xml.to_string());
    };
    let decl = &xml[start..end + 2];
    let mut reader = Reader::from_str(decl);
    let event = reader.read_event().map_err(|error| PptxError::Xml {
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
        .map_err(|error| PptxError::Xml {
            part: part_name.to_string(),
            message: error.to_string(),
        })?;
    let new_decl = String::from_utf8(writer.into_inner()).map_err(|error| PptxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(format!("{}{}{}", &xml[..start], new_decl, &xml[end + 2..]))
}

fn decode_text(event: &quick_xml::events::BytesText<'_>, part_name: &str) -> Result<String> {
    let decoded = event.decode().map_err(|error| PptxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    let unescaped = unescape(&decoded).map_err(|error| PptxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(unescaped.into_owned())
}

fn local_name(qname: &[u8]) -> String {
    let raw = String::from_utf8_lossy(qname);
    raw.rsplit(':').next().unwrap_or(raw.as_ref()).to_string()
}

fn path_component(local: &str) -> Option<String> {
    match local {
        "sp" | "graphicFrame" => Some("shape".to_string()),
        "grpSp" => Some("group".to_string()),
        "tbl" => Some("table".to_string()),
        "tr" => Some("row".to_string()),
        "tc" => Some("cell".to_string()),
        "p" => Some("paragraph".to_string()),
        "r" => Some("run".to_string()),
        _ => None,
    }
}

fn control_kind(local: &str) -> Option<&'static str> {
    match local {
        "br" => Some("break"),
        "tab" => Some("tab"),
        _ => None,
    }
}

fn control_text(kind: &str) -> &'static str {
    match kind {
        "tab" => "\t",
        _ => "\n",
    }
}

fn ranges_intersect(left: &Range<usize>, right: Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

fn intersect_range(left: &Range<usize>, right: Range<usize>) -> Option<Range<usize>> {
    let start = left.start.max(right.start);
    let end = left.end.min(right.end);
    (start < end).then_some(start..end)
}
