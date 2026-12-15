//! Workbook sheet discovery through workbook relationships.

use std::collections::HashMap;

use ooxml_core::rels::{rels_part_for, resolve_target, Relationships};
use ooxml_core::OoxmlPackage;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::error::{Result, XlsxError};

#[derive(Debug, Clone)]
pub struct SheetInfo {
    pub name: String,
    pub part_name: String,
}

pub fn parse_sheets(package: &OoxmlPackage) -> Result<Vec<SheetInfo>> {
    let workbook_xml = read_xml(package, crate::parts::MAIN_PART)?;
    let rels_part = rels_part_for(crate::parts::MAIN_PART);
    let rels = if package.contains_part(&rels_part) {
        Relationships::parse(&rels_part, &package.read_part(&rels_part)?)?
    } else {
        return Err(XlsxError::Xml {
            part: rels_part,
            message: "missing workbook relationships".to_string(),
        });
    };
    let targets: HashMap<String, String> = rels
        .rels
        .iter()
        .map(|rel| {
            (
                rel.id.clone(),
                resolve_target(crate::parts::MAIN_PART, &rel.target),
            )
        })
        .collect();

    let mut sheets = Vec::new();
    let mut reader = Reader::from_str(&workbook_xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if local_name(event.name().as_ref()) != "sheet" {
                    continue;
                }
                let name = find_attribute(&event, "name").unwrap_or_default();
                let rel_id = find_attribute(&event, "id").unwrap_or_default();
                let part_name = targets
                    .get(&rel_id)
                    .cloned()
                    .ok_or_else(|| XlsxError::Xml {
                        part: crate::parts::MAIN_PART.to_string(),
                        message: format!(
                            "sheet `{name}` references missing relationship `{rel_id}`"
                        ),
                    })?;
                sheets.push(SheetInfo { name, part_name });
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => {
                return Err(XlsxError::Xml {
                    part: crate::parts::MAIN_PART.to_string(),
                    message: error.to_string(),
                })
            }
        }
    }
    if sheets.is_empty() {
        return Err(XlsxError::Xml {
            part: crate::parts::MAIN_PART.to_string(),
            message: "workbook contains no sheets".to_string(),
        });
    }
    Ok(sheets)
}

pub fn read_xml(package: &OoxmlPackage, part_name: &str) -> Result<String> {
    let bytes = package.read_part(part_name)?;
    ooxml_core::xml_text::decode_xml_text(part_name, &bytes).map_err(|error| XlsxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })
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
