//! SharedStrings parsing and per-cell item splitting.

use quick_xml::escape::{resolve_predefined_entity, unescape};
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::error::{Result, XlsxError};

#[derive(Debug, Clone)]
pub struct SharedStrings {
    pub xml: String,
    pub items: Vec<String>,
}

impl SharedStrings {
    pub fn parse(part_name: &str, xml: &str) -> Result<Self> {
        let mut reader = Reader::from_str(xml);
        let mut items = Vec::new();
        let mut current: Option<String> = None;
        let mut in_text = false;
        let mut in_phonetic = false;

        loop {
            match reader.read_event() {
                Ok(Event::Start(event)) => {
                    let local = local_name(event.name().as_ref());
                    match local.as_str() {
                        "si" => current = Some(String::new()),
                        "t" => in_text = current.is_some() && !in_phonetic,
                        "rPh" => in_phonetic = true,
                        _ => {}
                    }
                }
                Ok(Event::Empty(event)) => {
                    let local = local_name(event.name().as_ref());
                    if local == "si" {
                        items.push(String::new());
                    }
                }
                Ok(Event::Text(event)) if in_text => {
                    if let Some(text) = current.as_mut() {
                        text.push_str(&decode_text(&event, part_name)?);
                    }
                }
                Ok(Event::GeneralRef(event)) if in_text => {
                    if let Some(text) = current.as_mut() {
                        let name = String::from_utf8_lossy(event.as_ref()).to_string();
                        let value =
                            resolve_predefined_entity(&name).ok_or_else(|| XlsxError::Xml {
                                part: part_name.to_string(),
                                message: format!("unsupported XML entity reference `&{name};`"),
                            })?;
                        text.push_str(value);
                    }
                }
                Ok(Event::End(event)) => {
                    let local = local_name(event.name().as_ref());
                    match local.as_str() {
                        "t" => in_text = false,
                        "rPh" => in_phonetic = false,
                        "si" => items.push(current.take().unwrap_or_default()),
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                Ok(_) => {}
                Err(error) => {
                    return Err(XlsxError::Xml {
                        part: part_name.to_string(),
                        message: error.to_string(),
                    })
                }
            }
        }

        Ok(Self {
            xml: xml.to_string(),
            items,
        })
    }

    /// Append independent items and return their new zero-based indexes.
    pub fn append_items(&self, new_items: &[String]) -> Result<(String, Vec<usize>)> {
        let root_start = self.xml.find("<sst").ok_or_else(|| XlsxError::Xml {
            part: crate::parts::SHARED_STRINGS_PART.to_string(),
            message: "missing sst root".to_string(),
        })?;
        let root_end = self.xml[root_start..]
            .find('>')
            .map(|offset| root_start + offset)
            .ok_or_else(|| XlsxError::Xml {
                part: crate::parts::SHARED_STRINGS_PART.to_string(),
                message: "unterminated sst root".to_string(),
            })?;
        let closing = self.xml.rfind("</sst>").ok_or_else(|| XlsxError::Xml {
            part: crate::parts::SHARED_STRINGS_PART.to_string(),
            message: "missing sst closing tag".to_string(),
        })?;
        if closing < root_end {
            return Err(XlsxError::Xml {
                part: crate::parts::SHARED_STRINGS_PART.to_string(),
                message: "invalid sst root/closing order".to_string(),
            });
        }

        let mut root_tag = self.xml[root_start..=root_end].to_string();
        let unique_count = self.items.len() + new_items.len();
        root_tag = upsert_attribute(&root_tag, "uniqueCount", &unique_count.to_string());

        let mut inserted = String::new();
        let mut indexes = Vec::with_capacity(new_items.len());
        for (offset, text) in new_items.iter().enumerate() {
            indexes.push(self.items.len() + offset);
            inserted.push_str(&render_si(text));
        }

        Ok((
            format!(
                "{}{}{}{}{}",
                &self.xml[..root_start],
                root_tag,
                &self.xml[root_end + 1..closing],
                inserted,
                &self.xml[closing..]
            ),
            indexes,
        ))
    }
}

pub fn render_si(text: &str) -> String {
    let escaped = quick_xml::escape::escape(text).into_owned();
    let preserve = text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace);
    if preserve {
        format!("<si><t xml:space=\"preserve\">{escaped}</t></si>")
    } else {
        format!("<si><t>{escaped}</t></si>")
    }
}

fn upsert_attribute(start_tag: &str, name: &str, value: &str) -> String {
    if let Some(pos) = find_attribute_value_range(start_tag, name) {
        let mut out = start_tag.to_string();
        out.replace_range(pos, &quick_xml::escape::escape(value));
        return out;
    }

    let close = start_tag
        .rfind('/')
        .filter(|p| *p > start_tag.rfind('>').unwrap_or(0));
    let insert_at = close.unwrap_or_else(|| start_tag.rfind('>').unwrap_or(start_tag.len()));
    let mut out = start_tag.to_string();
    out.insert_str(insert_at, &format!(" {name}=\"{value}\""));
    out
}

fn find_attribute_value_range(start_tag: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let bytes = start_tag.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let Some(eq) = start_tag[index..].find('=').map(|p| index + p) else {
            break;
        };
        let key_start = start_tag[..eq]
            .rfind(|c: char| c.is_whitespace() || c == '<')
            .map(|p| p + 1)
            .unwrap_or(0);
        let key = &start_tag[key_start..eq];
        let value_start = start_tag[eq + 1..].find(['"', '\'']).map(|p| eq + 1 + p)?;
        let quote = start_tag.as_bytes()[value_start];
        let value_end = start_tag[value_start + 1..]
            .find(quote as char)
            .map(|p| value_start + 1 + p)?;
        if key == name || key.ends_with(&format!(":{name}")) {
            return Some(value_start + 1..value_end);
        }
        index = value_end + 1;
    }
    None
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
