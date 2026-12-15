//! Offline text offset mapping for Office document engines.
//!
//! All public text ranges use UTF-8 byte offsets into [`TextOffsetMap::full_text`].
//! Character-offset conversion is provided explicitly so the two units cannot be
//! mixed accidentally.

pub mod error;
pub mod map;
pub mod path;

pub use error::MapError;
pub use map::{
    ReplacementPlan, SpanReplacement, SpanSlice, TextMapFormat, TextMapMeta, TextOffsetMap,
    TextReplacement, TextSegment, TextSegmentSource,
};
pub use path::{NodePath, PathSegment};
