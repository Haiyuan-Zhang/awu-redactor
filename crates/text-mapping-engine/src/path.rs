//! Node paths such as `/body/p[3]/r[1]`, `/Sheet1!A1`, `/slide[2]/shape[1]/paragraph[3]/run[2]`.
//!
//! Positional indexes are **1-based** (OfficeCLI convention,
//! `ref/OfficeCLI/src/officecli/Core/PathIndex.cs:21-27`).

use crate::error::MapError;

/// One path component: `name[index]` or a plain name (e.g. `A1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathSegment {
    pub name: String,
    /// 1-based index inside the parent; `None` for address-like segments.
    pub index: Option<usize>,
}

/// Parsed node path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodePath {
    pub segments: Vec<PathSegment>,
}

impl NodePath {
    /// Parse `/a/b[3]/c` style paths. Empty leading slash is optional.
    pub fn parse(path: &str) -> Result<Self, MapError> {
        let trimmed = path.strip_prefix('/').unwrap_or(path);
        if trimmed.is_empty() {
            return Err(MapError::InvalidPath(path.to_string()));
        }
        let mut segments = Vec::new();
        for raw in trimmed.split('/') {
            if raw.is_empty() {
                return Err(MapError::InvalidPath(path.to_string()));
            }
            segments.push(parse_segment(raw, path)?);
        }
        Ok(Self { segments })
    }

    /// Render back to canonical `/name[index]/...` form.
    pub fn to_path_string(&self) -> String {
        let mut out = String::new();
        for seg in &self.segments {
            out.push('/');
            out.push_str(&seg.name);
            if let Some(index) = seg.index {
                out.push_str(&format!("[{index}]"));
            }
        }
        out
    }

    /// 1-based array position of one segment (`None` when address-like).
    pub fn index_at(&self, depth: usize) -> Option<usize> {
        self.segments.get(depth).and_then(|s| s.index)
    }
}

fn parse_segment(raw: &str, full: &str) -> Result<PathSegment, MapError> {
    if let Some(open) = raw.find('[') {
        if !raw.ends_with(']') {
            return Err(MapError::InvalidPath(full.to_string()));
        }
        let name = &raw[..open];
        let digits = &raw[open + 1..raw.len() - 1];
        let index: usize = digits
            .parse()
            .map_err(|_| MapError::InvalidPath(full.to_string()))?;
        if name.is_empty() || index == 0 {
            return Err(MapError::InvalidPath(full.to_string()));
        }
        Ok(PathSegment {
            name: name.to_string(),
            index: Some(index),
        })
    } else {
        Ok(PathSegment {
            name: raw.to_string(),
            index: None,
        })
    }
}
