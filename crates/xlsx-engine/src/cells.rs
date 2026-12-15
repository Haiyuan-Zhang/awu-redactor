//! Spreadsheet cell extraction and per-cell SharedStrings replacement.

use std::collections::BTreeMap;
use std::ops::Range;

use quick_xml::escape::{escape, resolve_predefined_entity, unescape};
use quick_xml::events::{BytesDecl, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use text_mapping_engine::{TextMapFormat, TextOffsetMap, TextReplacement, TextSegmentSource};

use crate::error::{Result, XlsxError};
use crate::shared_strings::SharedStrings;
use crate::workbook::SheetInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellKey {
    pub sheet_index: usize,
    pub cell_index: usize,
}

#[derive(Debug, Clone)]
pub enum SpanOwner {
    Cell(CellKey),
    FormulaLiteral,
}

#[derive(Debug, Clone)]
pub struct RawElement {
    pub raw_start: usize,
    pub raw_end: usize,
    pub raw_start_tag: String,
    pub tag_name: String,
    pub self_closing: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum CellContent {
    Shared {
        value: RawElement,
        shared_index: usize,
    },
    Text {
        value: RawElement,
    },
}

#[derive(Debug, Clone)]
pub struct CellModel {
    pub path: String,
    pub text: String,
    pub content: CellContent,
}

#[derive(Debug, Clone)]
pub struct WorksheetModel {
    pub name: String,
    pub xml: String,
    pub cells: Vec<CellModel>,
    pub formulas: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ExtractedXlsx {
    pub map: TextOffsetMap,
    pub shared_strings: Option<SharedStrings>,
    pub sheets: Vec<WorksheetModel>,
    pub span_owners: Vec<SpanOwner>,
}

#[derive(Debug, Clone)]
struct CellEdit {
    range: Range<usize>,
    replacement: Option<String>,
}

#[derive(Debug, Clone)]
struct CellBuilder {
    cell_ref: String,
    cell_type: String,
    formula: bool,
    formula_text: String,
    value: Option<RawCapture>,
    inline_text: Option<RawCapture>,
}

#[derive(Debug, Clone)]
struct RawCapture {
    raw_start: usize,
    raw_end: usize,
    raw_start_tag: String,
    tag_name: String,
    self_closing: bool,
    text: String,
}

pub fn extract(
    sheets: &[SheetInfo],
    sheet_xmls: &[String],
    shared_strings: Option<SharedStrings>,
) -> Result<ExtractedXlsx> {
    let mut sources: Vec<TextSegmentSource> = Vec::new();
    let mut owners: Vec<SpanOwner> = Vec::new();
    let mut models = Vec::with_capacity(sheets.len());

    for (sheet_index, (sheet, xml)) in sheets.iter().zip(sheet_xmls).enumerate() {
        let model = extract_sheet(
            sheet_index,
            &sheet.name,
            &sheet.part_name,
            xml,
            shared_strings.as_ref(),
            &mut sources,
            &mut owners,
        )?;
        models.push(model);
    }

    let map = TextOffsetMap::from_segment_sources(TextMapFormat::Xlsx, sources)?;
    Ok(ExtractedXlsx {
        map,
        shared_strings,
        sheets: models,
        span_owners: owners,
    })
}

pub fn rewrite_replacements(
    extracted: &ExtractedXlsx,
    replacements: &[TextReplacement],
) -> Result<std::collections::HashMap<String, Vec<u8>>> {
    let plans = extracted.map.plan_replacements(replacements)?;
    let mut edits_by_cell: BTreeMap<CellKey, Vec<CellEdit>> = BTreeMap::new();

    for plan in &plans {
        for span_replacement in &plan.span_replacements {
            match extracted.span_owners.get(span_replacement.span_index) {
                Some(SpanOwner::Cell(key)) => {
                    edits_by_cell.entry(*key).or_default().push(CellEdit {
                        range: span_replacement.node_text_range.clone(),
                        replacement: span_replacement.replacement.clone(),
                    });
                }
                Some(SpanOwner::FormulaLiteral) => {}
                None => return Err(XlsxError::MissingExtraction),
            }
        }
    }

    let mut shared_new_items = Vec::new();
    let mut shared_cells = Vec::new();
    let mut sheet_edits: BTreeMap<usize, Vec<(Range<usize>, String)>> = BTreeMap::new();

    for (key, edits) in edits_by_cell {
        let sheet = extracted
            .sheets
            .get(key.sheet_index)
            .ok_or(XlsxError::MissingExtraction)?;
        let cell = sheet
            .cells
            .get(key.cell_index)
            .ok_or(XlsxError::MissingExtraction)?;
        let new_text = apply_cell_edits(cell, edits)?;
        if new_text == cell.text {
            continue;
        }

        match &cell.content {
            CellContent::Shared { value, .. } => {
                shared_new_items.push(new_text);
                shared_cells.push((key, value.clone()));
            }
            CellContent::Text { value } => {
                sheet_edits.entry(key.sheet_index).or_default().push((
                    value.raw_start..value.raw_end,
                    render_text_element(value, &new_text),
                ));
            }
        }
    }

    let mut output = std::collections::HashMap::new();
    if !shared_new_items.is_empty() {
        let shared = extracted.shared_strings.as_ref().ok_or_else(|| {
            XlsxError::UnsupportedCarrier("cell references missing SharedStrings".to_string())
        })?;
        let (new_xml, indexes) = shared.append_items(&shared_new_items)?;
        output.insert(
            crate::parts::SHARED_STRINGS_PART.to_string(),
            new_xml.into_bytes(),
        );
        for ((key, value), new_index) in shared_cells.into_iter().zip(indexes) {
            sheet_edits.entry(key.sheet_index).or_default().push((
                value.raw_start..value.raw_end,
                render_text_element(&value, &new_index.to_string()),
            ));
        }
    }

    for (sheet_index, mut raw_edits) in sheet_edits {
        let sheet = extracted
            .sheets
            .get(sheet_index)
            .ok_or(XlsxError::MissingExtraction)?;
        raw_edits.sort_by_key(|(range, _)| range.start);
        for pair in raw_edits.windows(2) {
            if pair[0].0.end > pair[1].0.start {
                return Err(XlsxError::Xml {
                    part: sheet.name.clone(),
                    message: "overlapping raw XML edits".to_string(),
                });
            }
        }
        let mut xml = sheet.xml.clone();
        for (range, replacement) in raw_edits.into_iter().rev() {
            xml.replace_range(range, &replacement);
        }
        output.insert(
            sheet.name.clone(),
            normalize_xml_declaration(&xml, &sheet.name)?.into_bytes(),
        );
    }

    Ok(output)
}

fn extract_sheet(
    sheet_index: usize,
    sheet_name: &str,
    part_name: &str,
    xml: &str,
    shared_strings: Option<&SharedStrings>,
    sources: &mut Vec<TextSegmentSource>,
    owners: &mut Vec<SpanOwner>,
) -> Result<WorksheetModel> {
    let mut reader = Reader::from_str(xml);
    let mut cells = Vec::new();
    let mut formulas = Vec::new();
    let mut current: Option<CellBuilder> = None;
    let mut capture_value = false;
    let mut capture_inline_text = false;
    let mut capture_formula = false;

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
                    "c" => {
                        current = Some(CellBuilder {
                            cell_ref: find_attribute(&event, "r").unwrap_or_default(),
                            cell_type: find_attribute(&event, "t").unwrap_or_default(),
                            formula: false,
                            formula_text: String::new(),
                            value: None,
                            inline_text: None,
                        });
                    }
                    "f" => {
                        if let Some(cell) = current.as_mut() {
                            cell.formula = true;
                            capture_formula = true;
                        }
                    }
                    "v" => {
                        capture_value = true;
                        if let Some(cell) = current.as_mut() {
                            cell.value = Some(RawCapture {
                                raw_start: event_start,
                                raw_end: event_end,
                                raw_start_tag: xml[event_start..event_end].to_string(),
                                tag_name: String::from_utf8_lossy(&qname).to_string(),
                                self_closing: false,
                                text: String::new(),
                            });
                        }
                    }
                    "t" if current.as_ref().is_some_and(|c| c.cell_type == "inlineStr") => {
                        capture_inline_text = true;
                        if let Some(cell) = current.as_mut() {
                            cell.inline_text = Some(RawCapture {
                                raw_start: event_start,
                                raw_end: event_end,
                                raw_start_tag: xml[event_start..event_end].to_string(),
                                tag_name: String::from_utf8_lossy(&qname).to_string(),
                                self_closing: false,
                                text: String::new(),
                            });
                        }
                    }
                    _ => {}
                }
            }
            Event::Empty(event) => {
                let qname = event.name().as_ref().to_vec();
                let local = local_name(&qname);
                match local.as_str() {
                    "c" => {
                        current = Some(CellBuilder {
                            cell_ref: find_attribute(&event, "r").unwrap_or_default(),
                            cell_type: find_attribute(&event, "t").unwrap_or_default(),
                            formula: false,
                            formula_text: String::new(),
                            value: None,
                            inline_text: None,
                        });
                    }
                    "v" => {
                        if let Some(cell) = current.as_mut() {
                            cell.value = Some(RawCapture {
                                raw_start: event_start,
                                raw_end: event_end,
                                raw_start_tag: xml[event_start..event_end].to_string(),
                                tag_name: String::from_utf8_lossy(&qname).to_string(),
                                self_closing: true,
                                text: String::new(),
                            });
                        }
                    }
                    "t" if current.as_ref().is_some_and(|c| c.cell_type == "inlineStr") => {
                        if let Some(cell) = current.as_mut() {
                            cell.inline_text = Some(RawCapture {
                                raw_start: event_start,
                                raw_end: event_end,
                                raw_start_tag: xml[event_start..event_end].to_string(),
                                tag_name: String::from_utf8_lossy(&qname).to_string(),
                                self_closing: true,
                                text: String::new(),
                            });
                        }
                    }
                    "f" => {
                        if let Some(cell) = current.as_mut() {
                            cell.formula = true;
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(event) => {
                let text = decode_text(&event, part_name)?;
                if capture_formula {
                    if let Some(cell) = current.as_mut() {
                        cell.formula_text.push_str(&text);
                    }
                } else if capture_value {
                    if let Some(cell) = current.as_mut() {
                        if let Some(value) = cell.value.as_mut() {
                            value.text.push_str(&text);
                        }
                    }
                } else if capture_inline_text {
                    if let Some(cell) = current.as_mut() {
                        if let Some(value) = cell.inline_text.as_mut() {
                            value.text.push_str(&text);
                        }
                    }
                }
            }
            Event::GeneralRef(event) => {
                let name = String::from_utf8_lossy(event.as_ref()).to_string();
                let text_value =
                    resolve_predefined_entity(&name).ok_or_else(|| XlsxError::Xml {
                        part: part_name.to_string(),
                        message: format!("unsupported XML entity reference `&{name};`"),
                    })?;
                if capture_formula {
                    if let Some(cell) = current.as_mut() {
                        cell.formula_text.push_str(text_value);
                    }
                } else if capture_value {
                    if let Some(cell) = current.as_mut() {
                        if let Some(value) = cell.value.as_mut() {
                            value.text.push_str(text_value);
                        }
                    }
                } else if capture_inline_text {
                    if let Some(cell) = current.as_mut() {
                        if let Some(value) = cell.inline_text.as_mut() {
                            value.text.push_str(text_value);
                        }
                    }
                }
            }
            Event::End(event) => {
                let local = local_name(event.name().as_ref());
                match local.as_str() {
                    "f" => capture_formula = false,
                    "v" => {
                        capture_value = false;
                        if let Some(cell) = current.as_mut() {
                            if let Some(value) = cell.value.as_mut() {
                                value.raw_end = event_end;
                            }
                        }
                    }
                    "t" => {
                        capture_inline_text = false;
                        if let Some(cell) = current.as_mut() {
                            if let Some(value) = cell.inline_text.as_mut() {
                                value.raw_end = event_end;
                            }
                        }
                    }
                    "c" => {
                        if let Some(builder) = current.take() {
                            if builder.formula {
                                formulas.push(format!(
                                    "{sheet_name}!{}: {}",
                                    builder.cell_ref, builder.formula_text
                                ));
                                for (literal_index, literal) in
                                    formula_string_literals(&builder.formula_text)
                                        .into_iter()
                                        .enumerate()
                                {
                                    let path = format!(
                                        "/{sheet_name}!{}:formula-literal[{}]",
                                        builder.cell_ref,
                                        literal_index + 1
                                    );
                                    sources.push(TextSegmentSource {
                                        text: literal.clone(),
                                        part_name: part_name.to_string(),
                                        node_path: path.clone(),
                                        stable_id: Some(format!(
                                            "{}:formula-literal[{}]",
                                            builder.cell_ref,
                                            literal_index + 1
                                        )),
                                        element_type: "formula-literal".to_string(),
                                        node_text_start: 0,
                                        node_text_end: literal.len(),
                                    });
                                    owners.push(SpanOwner::FormulaLiteral);
                                }
                                continue;
                            }
                            let cell_ref = builder.cell_ref.clone();
                            let Some(content) = build_content(builder, shared_strings)? else {
                                continue;
                            };
                            let text = match &content {
                                CellContent::Shared { shared_index, .. } => shared_strings
                                    .ok_or_else(|| {
                                        XlsxError::UnsupportedCarrier(
                                            "shared string cell without SharedStrings part"
                                                .to_string(),
                                        )
                                    })?
                                    .items
                                    .get(*shared_index)
                                    .cloned()
                                    .ok_or_else(|| XlsxError::Xml {
                                        part: part_name.to_string(),
                                        message: format!(
                                            "shared string index {shared_index} out of range"
                                        ),
                                    })?,
                                CellContent::Text { value } => value.text.clone(),
                            };
                            if text.is_empty() {
                                continue;
                            }
                            let path = format!("/{sheet_name}!{cell_ref}");
                            sources.push(TextSegmentSource {
                                text: text.clone(),
                                part_name: match &content {
                                    CellContent::Shared { .. } => {
                                        crate::parts::SHARED_STRINGS_PART.to_string()
                                    }
                                    CellContent::Text { .. } => part_name.to_string(),
                                },
                                node_path: path.clone(),
                                stable_id: Some(
                                    path.rsplit('!').next().unwrap_or_default().to_string(),
                                ),
                                element_type: "cell".to_string(),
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
                                content,
                            });
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(WorksheetModel {
        name: part_name.to_string(),
        xml: xml.to_string(),
        cells,
        formulas,
    })
}

/// Extract double-quoted text constants from an Excel formula without
/// interpreting or changing the formula itself.
fn formula_string_literals(formula: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = formula.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut literal = String::new();
        loop {
            match chars.next() {
                Some('"') => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        literal.push('"');
                    } else {
                        break;
                    }
                }
                Some(ch) => literal.push(ch),
                None => break,
            }
        }
        if !literal.is_empty() {
            out.push(literal);
        }
    }
    out
}

fn build_content(
    builder: CellBuilder,
    shared_strings: Option<&SharedStrings>,
) -> Result<Option<CellContent>> {
    if builder.cell_type == "s" {
        let value = builder.value.ok_or_else(|| XlsxError::Xml {
            part: String::new(),
            message: "shared string cell has no value".to_string(),
        })?;
        let shared_index = value
            .text
            .trim()
            .parse::<usize>()
            .map_err(|_| XlsxError::Xml {
                part: String::new(),
                message: format!("invalid shared string index `{}`", value.text),
            })?;
        let _ = shared_strings;
        Ok(Some(CellContent::Shared {
            value: RawElement::from_capture(value),
            shared_index,
        }))
    } else if builder.cell_type == "inlineStr" {
        let value = builder.inline_text.ok_or_else(|| XlsxError::Xml {
            part: String::new(),
            message: "inline string cell has no text".to_string(),
        })?;
        Ok(Some(CellContent::Text {
            value: RawElement::from_capture(value),
        }))
    } else if builder.cell_type == "str" || builder.cell_type.is_empty() {
        let Some(value) = builder.value else {
            return Ok(None);
        };
        if value.text.is_empty() {
            return Ok(None);
        }
        Ok(Some(CellContent::Text {
            value: RawElement::from_capture(value),
        }))
    } else {
        Ok(None)
    }
}

impl RawElement {
    fn from_capture(capture: RawCapture) -> Self {
        Self {
            raw_start: capture.raw_start,
            raw_end: capture.raw_end,
            raw_start_tag: capture.raw_start_tag,
            tag_name: capture.tag_name,
            self_closing: capture.self_closing,
            text: capture.text,
        }
    }
}

fn apply_cell_edits(cell: &CellModel, mut edits: Vec<CellEdit>) -> Result<String> {
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
    let mut text = cell.text.clone();
    for edit in edits.iter().rev() {
        if edit.range.end > text.len() {
            return Err(XlsxError::UnsupportedCarrier(format!(
                "replacement range outside cell {}",
                cell.path
            )));
        }
        text.replace_range(
            edit.range.clone(),
            edit.replacement.as_deref().unwrap_or(""),
        );
    }
    Ok(text)
}

fn render_text_element(element: &RawElement, text: &str) -> String {
    let escaped = escape(text).into_owned();
    let mut start_tag = element.raw_start_tag.clone();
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

    if element.self_closing {
        if text.is_empty() {
            start_tag
        } else if let Some(stripped) = start_tag.trim_end().strip_suffix("/>") {
            format!("{stripped}>{escaped}</{}>", element.tag_name)
        } else {
            format!("{start_tag}{escaped}</{}>", element.tag_name)
        }
    } else {
        format!("{start_tag}{escaped}</{}>", element.tag_name)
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
    let event = reader.read_event().map_err(|error| XlsxError::Xml {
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
        .map_err(|error| XlsxError::Xml {
            part: part_name.to_string(),
            message: error.to_string(),
        })?;
    let new_decl = String::from_utf8(writer.into_inner()).map_err(|error| XlsxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })?;
    Ok(format!("{}{}{}", &xml[..start], new_decl, &xml[end + 2..]))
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
