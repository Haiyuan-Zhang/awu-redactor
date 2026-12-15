use redactor_core::EntityMatch;
use redactor_recognition::{NerProvider, RecognitionError};

use crate::bio::{bio_decode, BioToken};

#[derive(Debug, thiserror::Error)]
pub enum OnnxProviderError {
    #[error("local ONNX runtime is unavailable: {0}")]
    RuntimeUnavailable(String),
    #[error("local ONNX inference failed: {0}")]
    Inference(String),
}

pub trait NerRuntime {
    fn infer_labels(&self, tokens: &[BioToken]) -> Result<Vec<String>, OnnxProviderError>;
}

pub struct OnnxNerProvider {
    runtime: Option<Box<dyn NerRuntime>>,
    unavailable_reason: String,
}

impl OnnxNerProvider {
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            runtime: None,
            unavailable_reason: reason.into(),
        }
    }

    pub fn with_runtime(runtime: Box<dyn NerRuntime>) -> Self {
        Self {
            runtime: Some(runtime),
            unavailable_reason: String::new(),
        }
    }
}

impl NerProvider for OnnxNerProvider {
    fn name(&self) -> &'static str {
        "onnx-ner"
    }

    fn is_available(&self) -> bool {
        self.runtime.is_some()
    }

    fn recognize(&self, text: &str) -> Result<Vec<EntityMatch>, RecognitionError> {
        let Some(runtime) = self.runtime.as_deref() else {
            return Err(RecognitionError::RuntimeUnavailable(
                self.unavailable_reason.clone(),
            ));
        };
        let tokens = char_tokens(text);
        let labels = runtime
            .infer_labels(&tokens)
            .map_err(|error| RecognitionError::Inference(error.to_string()))?;
        Ok(bio_decode(&tokens, &labels))
    }
}

fn char_tokens(text: &str) -> Vec<BioToken> {
    text.char_indices()
        .map(|(start, ch)| BioToken {
            text: ch.to_string(),
            start,
            end: start + ch.len_utf8(),
        })
        .collect()
}
