use redactor_core::EntityMatch;

#[derive(Debug, thiserror::Error)]
pub enum RecognitionError {
    #[error("NER runtime is unavailable: {0}")]
    RuntimeUnavailable(String),
    #[error("NER inference failed: {0}")]
    Inference(String),
}

pub trait NerProvider {
    fn name(&self) -> &'static str;
    fn is_available(&self) -> bool;
    fn recognize(&self, text: &str) -> Result<Vec<EntityMatch>, RecognitionError>;
}
