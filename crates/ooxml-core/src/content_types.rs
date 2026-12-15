//! `[Content_Types].xml` parsing (defaults + overrides).

use std::collections::HashMap;

use crate::error::{OoxmlError, Result};

pub const CONTENT_TYPES_PART: &str = "[Content_Types].xml";
pub const RELS_CONTENT_TYPE: &str = "application/vnd.openxmlformats-package.relationships+xml";

/// Parsed `[Content_Types].xml` (extension defaults + part overrides).
#[derive(Debug, Default, Clone)]
pub struct ContentTypes {
    defaults: HashMap<String, String>,
    overrides: HashMap<String, String>,
}

impl ContentTypes {
    pub fn parse(xml: &[u8]) -> Result<Self> {
        let text = crate::xml_text::decode_xml_text(CONTENT_TYPES_PART, xml)?;
        let doc = roxmltree::Document::parse(&text).map_err(|e| OoxmlError::Xml {
            part: CONTENT_TYPES_PART.to_string(),
            message: e.to_string(),
        })?;
        let mut defaults = HashMap::new();
        let mut overrides = HashMap::new();
        for node in doc
            .descendants()
            .filter(|n| n.tag_name().name() == "Default")
        {
            if let (Some(ext), Some(ct)) =
                (node.attribute("Extension"), node.attribute("ContentType"))
            {
                defaults.insert(ext.to_ascii_lowercase(), ct.to_string());
            }
        }
        for node in doc
            .descendants()
            .filter(|n| n.tag_name().name() == "Override")
        {
            if let (Some(part), Some(ct)) =
                (node.attribute("PartName"), node.attribute("ContentType"))
            {
                let name = part.strip_prefix('/').unwrap_or(part).to_string();
                overrides.insert(name, ct.to_string());
            }
        }
        Ok(Self {
            defaults,
            overrides,
        })
    }

    /// Resolve the content type of a part path, overrides taking precedence.
    pub fn content_type_for(&self, part_name: &str) -> Option<&str> {
        if let Some(ct) = self.overrides.get(part_name) {
            return Some(ct);
        }
        let ext = part_name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())?;
        self.defaults.get(&ext).map(|s| s.as_str())
    }

    pub fn overrides(&self) -> &HashMap<String, String> {
        &self.overrides
    }

    pub fn defaults(&self) -> &HashMap<String, String> {
        &self.defaults
    }
}
