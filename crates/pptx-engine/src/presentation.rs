//! Presentation part discovery and stable slide/notes ordering.

use std::collections::{HashMap, HashSet};

use ooxml_core::rels::{rels_part_for, resolve_target, Relationships};
use ooxml_core::OoxmlPackage;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::error::{PptxError, Result};
use crate::parts::MAIN_PART;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    Slide,
    Notes,
    Layout,
    Master,
}

#[derive(Debug, Clone)]
pub struct PartInfo {
    pub name: String,
    pub kind: PartKind,
    pub prefix: String,
}

pub fn parse_parts(package: &OoxmlPackage) -> Result<Vec<PartInfo>> {
    let presentation_xml = read_xml(package, MAIN_PART)?;
    let presentation_rels = read_rels(package, MAIN_PART)?;
    let rel_targets = rel_targets(MAIN_PART, &presentation_rels);
    let slide_targets = ordered_slide_targets(package, &presentation_xml, &rel_targets)?;

    let mut parts = Vec::new();
    let mut seen = HashSet::new();
    for (index, target) in slide_targets.into_iter().enumerate() {
        if !seen.insert(target.clone()) {
            continue;
        }
        parts.push(PartInfo {
            name: target.clone(),
            kind: PartKind::Slide,
            prefix: format!("/slide[{}]", index + 1),
        });
        for notes_target in related_parts(package, &target, "/notesSlide")? {
            if seen.insert(notes_target.clone()) {
                let notes_index = parts
                    .iter()
                    .filter(|part| part.kind == PartKind::Notes)
                    .count()
                    + 1;
                parts.push(PartInfo {
                    name: notes_target,
                    kind: PartKind::Notes,
                    prefix: format!("/notesSlide[{notes_index}]"),
                });
            }
        }
    }

    let mut layouts = related_parts_from_rels(package, MAIN_PART, "/slideLayout")?;
    layouts.sort();
    for target in layouts {
        if seen.insert(target.clone()) {
            let index = parts
                .iter()
                .filter(|part| part.kind == PartKind::Layout)
                .count()
                + 1;
            parts.push(PartInfo {
                name: target,
                kind: PartKind::Layout,
                prefix: format!("/layout[{index}]"),
            });
        }
    }

    let mut masters = related_parts_from_rels(package, MAIN_PART, "/slideMaster")?;
    masters.sort();
    for target in masters {
        if seen.insert(target.clone()) {
            let index = parts
                .iter()
                .filter(|part| part.kind == PartKind::Master)
                .count()
                + 1;
            parts.push(PartInfo {
                name: target,
                kind: PartKind::Master,
                prefix: format!("/master[{index}]"),
            });
        }
    }

    if parts.is_empty() {
        return Err(PptxError::Xml {
            part: MAIN_PART.to_string(),
            message: "presentation contains no slide parts".to_string(),
        });
    }
    Ok(parts)
}

pub fn read_xml(package: &OoxmlPackage, part_name: &str) -> Result<String> {
    let bytes = package.read_part(part_name)?;
    ooxml_core::xml_text::decode_xml_text(part_name, &bytes).map_err(|error| PptxError::Xml {
        part: part_name.to_string(),
        message: error.to_string(),
    })
}

fn read_rels(package: &OoxmlPackage, part_name: &str) -> Result<Relationships> {
    let rels_part = rels_part_for(part_name);
    let bytes = package.read_part(&rels_part)?;
    Relationships::parse(&rels_part, &bytes).map_err(PptxError::Ooxml)
}

fn rel_targets(part_name: &str, rels: &Relationships) -> HashMap<String, String> {
    rels.rels
        .iter()
        .map(|rel| (rel.id.clone(), resolve_target(part_name, &rel.target)))
        .collect()
}

fn ordered_slide_targets(
    package: &OoxmlPackage,
    presentation_xml: &str,
    rel_targets: &HashMap<String, String>,
) -> Result<Vec<String>> {
    let mut ordered = Vec::new();
    let mut reader = Reader::from_str(presentation_xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if local_name(event.name().as_ref()) != "sldId" {
                    continue;
                }
                let rel_id = find_relationship_id(&event).unwrap_or_default();
                let target = rel_targets
                    .get(&rel_id)
                    .cloned()
                    .ok_or_else(|| PptxError::Xml {
                        part: MAIN_PART.to_string(),
                        message: format!("slide references missing relationship `{rel_id}`"),
                    })?;
                if package.contains_part(&target) {
                    ordered.push(target);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => {
                return Err(PptxError::Xml {
                    part: MAIN_PART.to_string(),
                    message: error.to_string(),
                })
            }
        }
    }
    Ok(ordered)
}

fn related_parts(
    package: &OoxmlPackage,
    owner_part: &str,
    rel_suffix: &str,
) -> Result<Vec<String>> {
    if !package.contains_part(&rels_part_for(owner_part)) {
        return Ok(Vec::new());
    }
    let rels = read_rels(package, owner_part)?;
    Ok(rels
        .rels
        .iter()
        .filter(|rel| rel.rel_type.ends_with(rel_suffix))
        .map(|rel| resolve_target(owner_part, &rel.target))
        .filter(|target| package.contains_part(target))
        .collect())
}

fn related_parts_from_rels(
    package: &OoxmlPackage,
    owner_part: &str,
    rel_suffix: &str,
) -> Result<Vec<String>> {
    related_parts(package, owner_part, rel_suffix)
}

fn local_name(qname: &[u8]) -> String {
    let raw = String::from_utf8_lossy(qname);
    raw.rsplit(':').next().unwrap_or(raw.as_ref()).to_string()
}

fn find_relationship_id(event: &quick_xml::events::BytesStart<'_>) -> Option<String> {
    event
        .attributes()
        .with_checks(false)
        .flatten()
        .find(|attribute| {
            let key = String::from_utf8_lossy(attribute.key.as_ref());
            key.contains(':') && key.rsplit(':').next().unwrap_or(key.as_ref()) == "id"
        })
        .and_then(|attribute| attribute.unescape_value().ok().map(|v| v.into_owned()))
}
