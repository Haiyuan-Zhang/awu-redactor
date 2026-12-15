//! Mapping errors.

use std::ops::Range;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MapError {
    #[error("span partition violated at byte {0}: spans must be contiguous, ordered and non-overlapping")]
    BrokenPartition(usize),
    #[error("span text mismatch at byte {0}: segment text does not equal full_text slice")]
    SpanTextMismatch(usize),
    #[error("replacement range out of bounds: {0:?}")]
    RangeOutOfBounds(Range<usize>),
    #[error("overlapping replacements at byte {0}")]
    OverlappingReplacements(usize),
    #[error("unsorted replacements at byte {0}")]
    UnsortedReplacements(usize),
    #[error("invalid node path: {0}")]
    InvalidPath(String),
    #[error("invalid segment at index {index}: {message}")]
    InvalidSegment { index: usize, message: String },
    #[error("byte offset {0} is outside full_text")]
    ByteOffsetOutOfBounds(usize),
    #[error("byte offset {0} is not on a UTF-8 character boundary")]
    OffsetNotOnCharBoundary(usize),
    #[error("character offset {0} is outside full_text")]
    CharOffsetOutOfBounds(usize),
    #[error("empty replacement range at byte {0}")]
    EmptyReplacementRange(usize),
    #[error("span index {0} out of bounds")]
    SpanIndexOutOfBounds(usize),
}
