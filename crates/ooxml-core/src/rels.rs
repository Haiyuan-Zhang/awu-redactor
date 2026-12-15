//! OPC relationship (`.rels`) parsing and target resolution.

use std::collections::HashMap;

use crate::error::{OoxmlError, Result};

pub const PACKAGE_RELS_PART: &str = "_rels/.rels";

/// One relationship entry from a `.rels` part.
#[derive(Debug, Clone)]
pub struct Relationship {
    pub id: String,
    pub rel_type: String,
    pub target: String,
    pub external: bool,
}

/// All relationships declared by one `.rels` part.
#[derive(Debug, Default, Clone)]
pub struct Relationships {
    pub rels: Vec<Relationship>,
}

impl Relationships {
    pub fn parse(part_name: &str, xml: &[u8]) -> Result<Self> {
        let text = crate::xml_text::decode_xml_text(part_name, xml)?;
        let doc = roxmltree::Document::parse(&text).map_err(|e| OoxmlError::Xml {
            part: part_name.to_string(),
            message: e.to_string(),
        })?;
        let mut rels = Vec::new();
        for node in doc
            .descendants()
            .filter(|n| n.tag_name().name() == "Relationship")
        {
            let id = node.attribute("Id").unwrap_or_default().to_string();
            let rel_type = node.attribute("Type").unwrap_or_default().to_string();
            let target = node.attribute("Target").unwrap_or_default().to_string();
            let external = node.attribute("TargetMode") == Some("External");
            rels.push(Relationship {
                id,
                rel_type,
                target,
                external,
            });
        }
        Ok(Self { rels })
    }

    /// Resolve internal targets relative to the owning part (RFC 3986 style).
    pub fn resolved_targets(&self, owning_part: &str) -> Vec<String> {
        self.rels
            .iter()
            .filter(|r| !r.external)
            .map(|r| resolve_target(owning_part, &r.target))
            .collect()
    }
}

/// Resolve `target` relative to `owning_part`, normalizing `.` and `..`.
pub fn resolve_target(owning_part: &str, target: &str) -> String {
    let base_dir = match owning_part.rsplit_once('/') {
        Some((dir, _)) => dir,
        None => "",
    };
    // A `_rels` part owns the rels of its source part: strip the `_rels` folder.
    let base_dir = if base_dir == "_rels" {
        ""
    } else if let Some(parent) = base_dir.strip_suffix("/_rels") {
        parent
    } else {
        base_dir
    };
    let mut segments: Vec<&str> = if base_dir.is_empty() {
        Vec::new()
    } else {
        base_dir.split('/').collect()
    };
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    segments.join("/")
}

/// Convenience: `part_name` -> its relationships part name.
pub fn rels_part_for(part_name: &str) -> String {
    match part_name.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part_name}.rels"),
    }
}

/// Parse every `.rels` part present in the package into one map.
pub fn collect_rels<F>(part_names: &[String], mut read: F) -> Result<HashMap<String, Relationships>>
where
    F: FnMut(&str) -> Result<Vec<u8>>,
{
    let mut out = HashMap::new();
    for name in part_names {
        if name.ends_with(".rels") {
            let bytes = read(name)?;
            out.insert(name.clone(), Relationships::parse(name, &bytes)?);
        }
    }
    Ok(out)
}
