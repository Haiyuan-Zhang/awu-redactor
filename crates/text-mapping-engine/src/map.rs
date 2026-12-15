//! Logical text-to-document-span mapping and cross-run replacement planning.

use std::collections::HashMap;
use std::ops::Range;

use crate::error::MapError;
use crate::path::NodePath;

/// Office format represented by a text map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextMapFormat {
    Docx,
    Xlsx,
    Pptx,
}

impl TextMapFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
            Self::Pptx => "pptx",
        }
    }
}

/// Summary metadata for a [`TextOffsetMap`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextMapMeta {
    pub format: TextMapFormat,
    pub total_bytes: usize,
    pub total_spans: usize,
}

/// One contiguous piece of logical text mapped to one minimal document node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSegment {
    /// UTF-8 byte offset in `full_text`, inclusive.
    pub logical_start: usize,
    /// UTF-8 byte offset in `full_text`, exclusive.
    pub logical_end: usize,
    pub part_name: String,
    pub node_path: String,
    pub stable_id: Option<String>,
    pub element_type: String,
    /// UTF-8 byte offset in the node's own text, inclusive.
    pub node_text_start: usize,
    /// UTF-8 byte offset in the node's own text, exclusive.
    pub node_text_end: usize,
}

/// Input used to build a map while also proving each source slice's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSegmentSource {
    pub text: String,
    pub part_name: String,
    pub node_path: String,
    pub stable_id: Option<String>,
    pub element_type: String,
    pub node_text_start: usize,
    pub node_text_end: usize,
}

/// A range projected onto one span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanSlice {
    pub span_index: usize,
    pub logical_range: Range<usize>,
    pub node_text_range: Range<usize>,
}

/// A requested replacement in logical UTF-8 byte coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextReplacement {
    pub range: Range<usize>,
    pub entity_type: String,
    pub replacement: String,
}

/// Per-span edit produced for one logical replacement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanReplacement {
    pub span_index: usize,
    pub logical_range: Range<usize>,
    pub node_text_range: Range<usize>,
    /// The replacement text is assigned only to the first intersecting span.
    pub replacement: Option<String>,
}

/// Cross-run replacement plan for one [`TextReplacement`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplacementPlan {
    pub source_range: Range<usize>,
    pub entity_type: String,
    pub replacement: String,
    pub span_replacements: Vec<SpanReplacement>,
}

/// Logical text and its complete, partitioned document-span map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextOffsetMap {
    pub full_text: String,
    pub spans: Vec<TextSegment>,
    pub meta: TextMapMeta,
}

impl TextOffsetMap {
    /// Build a map from already positioned spans.
    ///
    /// Spans must be non-empty, ordered, contiguous and cover `full_text`
    /// exactly. Node-local ranges must likewise partition each node's text.
    pub fn try_new(
        format: TextMapFormat,
        full_text: String,
        spans: Vec<TextSegment>,
    ) -> Result<Self, MapError> {
        validate_spans(&full_text, &spans)?;
        let meta = TextMapMeta {
            format,
            total_bytes: full_text.len(),
            total_spans: spans.len(),
        };
        Ok(Self {
            full_text,
            spans,
            meta,
        })
    }

    /// Build a map from source slices and derive logical offsets from their text.
    pub fn from_segment_sources(
        format: TextMapFormat,
        sources: Vec<TextSegmentSource>,
    ) -> Result<Self, MapError> {
        let mut full_text = String::new();
        let mut spans = Vec::with_capacity(sources.len());
        for source in sources {
            let logical_start = full_text.len();
            let text_len = source.text.len();
            if source.node_text_end.saturating_sub(source.node_text_start) != text_len {
                return Err(MapError::SpanTextMismatch(logical_start));
            }
            full_text.push_str(&source.text);
            spans.push(TextSegment {
                logical_start,
                logical_end: full_text.len(),
                part_name: source.part_name,
                node_path: source.node_path,
                stable_id: source.stable_id,
                element_type: source.element_type,
                node_text_start: source.node_text_start,
                node_text_end: source.node_text_end,
            });
        }
        Self::try_new(format, full_text, spans)
    }

    /// Verify that a source text slice matches one mapped span.
    pub fn verify_span_text(&self, span_index: usize, text: &str) -> Result<(), MapError> {
        let span = self
            .spans
            .get(span_index)
            .ok_or(MapError::SpanIndexOutOfBounds(span_index))?;
        if self.full_text.get(span.logical_start..span.logical_end) != Some(text) {
            return Err(MapError::SpanTextMismatch(span.logical_start));
        }
        Ok(())
    }

    /// Convert a UTF-8 byte offset in `full_text` to a character offset.
    pub fn byte_to_char_offset(&self, byte_offset: usize) -> Result<usize, MapError> {
        if byte_offset > self.full_text.len() {
            return Err(MapError::ByteOffsetOutOfBounds(byte_offset));
        }
        if !self.full_text.is_char_boundary(byte_offset) {
            return Err(MapError::OffsetNotOnCharBoundary(byte_offset));
        }
        Ok(self.full_text[..byte_offset].chars().count())
    }

    /// Convert a character offset in `full_text` to a UTF-8 byte offset.
    ///
    /// A character offset equal to the number of characters maps to the end of
    /// `full_text`.
    pub fn char_to_byte_offset(&self, char_offset: usize) -> Result<usize, MapError> {
        if char_offset == 0 {
            return Ok(0);
        }
        self.full_text
            .char_indices()
            .nth(char_offset)
            .map(|(offset, _)| offset)
            .or_else(|| {
                let count = self.full_text.chars().count();
                (char_offset == count).then_some(self.full_text.len())
            })
            .ok_or(MapError::CharOffsetOutOfBounds(char_offset))
    }

    /// Return the span containing `byte_offset`.
    ///
    /// Boundary offsets resolve to the following span; the end of `full_text`
    /// resolves to `None`.
    pub fn span_at_byte_offset(&self, byte_offset: usize) -> Option<usize> {
        if byte_offset >= self.full_text.len() {
            return None;
        }
        self.spans
            .binary_search_by(|span| {
                if byte_offset < span.logical_start {
                    std::cmp::Ordering::Greater
                } else if byte_offset >= span.logical_end {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .ok()
    }

    /// Project a logical byte range onto every intersecting span.
    pub fn slices_for_byte_range(&self, range: Range<usize>) -> Result<Vec<SpanSlice>, MapError> {
        validate_logical_range(&self.full_text, &range)?;
        if range.is_empty() {
            return Ok(Vec::new());
        }
        let mut slices = Vec::new();
        for (span_index, span) in self.spans.iter().enumerate() {
            if span.logical_end <= range.start {
                continue;
            }
            if span.logical_start >= range.end {
                break;
            }
            let logical_start = range.start.max(span.logical_start);
            let logical_end = range.end.min(span.logical_end);
            let node_text_start =
                span.node_text_start + logical_start.saturating_sub(span.logical_start);
            let node_text_end = node_text_start + (logical_end - logical_start);
            slices.push(SpanSlice {
                span_index,
                logical_range: logical_start..logical_end,
                node_text_range: node_text_start..node_text_end,
            });
        }
        Ok(slices)
    }

    /// Plan one or more replacements in sorted, non-overlapping logical ranges.
    ///
    /// The replacement text is emitted for the first intersecting span only;
    /// later spans receive `None`, allowing an engine to clear their matched
    /// source text while preserving their node/style boundaries.
    pub fn plan_replacements(
        &self,
        replacements: &[TextReplacement],
    ) -> Result<Vec<ReplacementPlan>, MapError> {
        let mut plans = Vec::with_capacity(replacements.len());
        let mut previous: Option<Range<usize>> = None;
        for replacement in replacements {
            validate_logical_range(&self.full_text, &replacement.range)?;
            if replacement.range.is_empty() {
                return Err(MapError::EmptyReplacementRange(replacement.range.start));
            }
            if let Some(previous) = &previous {
                if replacement.range.start < previous.start {
                    return Err(MapError::UnsortedReplacements(replacement.range.start));
                }
                if replacement.range.start < previous.end {
                    return Err(MapError::OverlappingReplacements(replacement.range.start));
                }
            }
            previous = Some(replacement.range.clone());

            let span_slices = self.slices_for_byte_range(replacement.range.clone())?;
            let mut span_replacements = Vec::with_capacity(span_slices.len());
            for (index, slice) in span_slices.into_iter().enumerate() {
                span_replacements.push(SpanReplacement {
                    span_index: slice.span_index,
                    logical_range: slice.logical_range,
                    node_text_range: slice.node_text_range,
                    replacement: (index == 0).then(|| replacement.replacement.clone()),
                });
            }
            plans.push(ReplacementPlan {
                source_range: replacement.range.clone(),
                entity_type: replacement.entity_type.clone(),
                replacement: replacement.replacement.clone(),
                span_replacements,
            });
        }
        Ok(plans)
    }
}

fn validate_logical_range(full_text: &str, range: &Range<usize>) -> Result<(), MapError> {
    if range.start > range.end || range.end > full_text.len() {
        return Err(MapError::RangeOutOfBounds(range.clone()));
    }
    if !full_text.is_char_boundary(range.start) || !full_text.is_char_boundary(range.end) {
        return Err(MapError::RangeOutOfBounds(range.clone()));
    }
    Ok(())
}

fn validate_spans(full_text: &str, spans: &[TextSegment]) -> Result<(), MapError> {
    let mut logical_cursor = 0usize;
    let mut node_cursors: HashMap<(String, String), (usize, Option<String>, String)> =
        HashMap::new();

    for (index, span) in spans.iter().enumerate() {
        if span.logical_start != logical_cursor || span.logical_end <= span.logical_start {
            return Err(MapError::BrokenPartition(span.logical_start));
        }
        if span.logical_end > full_text.len()
            || !full_text.is_char_boundary(span.logical_start)
            || !full_text.is_char_boundary(span.logical_end)
        {
            return Err(MapError::BrokenPartition(span.logical_start));
        }
        if span.part_name.trim().is_empty() || span.element_type.trim().is_empty() {
            return Err(MapError::InvalidSegment {
                index,
                message: "part_name and element_type must be non-empty".to_string(),
            });
        }
        NodePath::parse(&span.node_path)
            .map_err(|_| MapError::InvalidPath(span.node_path.clone()))?;
        if span.node_text_end < span.node_text_start
            || span.node_text_end - span.node_text_start != span.logical_end - span.logical_start
        {
            return Err(MapError::SpanTextMismatch(span.logical_start));
        }

        let key = (span.part_name.clone(), span.node_path.clone());
        match node_cursors.get_mut(&key) {
            None => {
                if span.node_text_start != 0 {
                    return Err(MapError::InvalidSegment {
                        index,
                        message: "first span for a node must start at node_text_start=0"
                            .to_string(),
                    });
                }
                node_cursors.insert(
                    key,
                    (
                        span.node_text_end,
                        span.stable_id.clone(),
                        span.element_type.clone(),
                    ),
                );
            }
            Some((cursor, stable_id, element_type)) => {
                if span.node_text_start != *cursor {
                    return Err(MapError::InvalidSegment {
                        index,
                        message: "node-local spans must be contiguous".to_string(),
                    });
                }
                if stable_id != &span.stable_id || element_type != &span.element_type {
                    return Err(MapError::InvalidSegment {
                        index,
                        message: "same node path must keep stable_id and element_type".to_string(),
                    });
                }
                *cursor = span.node_text_end;
            }
        }

        logical_cursor = span.logical_end;
    }

    if logical_cursor != full_text.len() {
        return Err(MapError::BrokenPartition(logical_cursor));
    }
    Ok(())
}
