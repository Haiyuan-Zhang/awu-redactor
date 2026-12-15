//! ONNX NER adapter boundary.
//!
//! The runtime is intentionally pluggable. A production build must supply a
//! local model, tokenizer and CPU runtime; no download path exists here.

mod bio;
mod provider;

pub use bio::{bio_decode, BioToken};
pub use provider::{NerRuntime, OnnxNerProvider, OnnxProviderError};
