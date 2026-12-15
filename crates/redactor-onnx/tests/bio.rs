use redactor_core::{EntityType, RecognitionSource};
use redactor_onnx::{bio_decode, BioToken, OnnxNerProvider};
use redactor_recognition::{NerProvider, RecognitionError};

struct EmptyRuntime;

impl redactor_onnx::NerRuntime for EmptyRuntime {
    fn infer_labels(
        &self,
        _tokens: &[BioToken],
    ) -> Result<Vec<String>, redactor_onnx::OnnxProviderError> {
        Ok(Vec::new())
    }
}

#[test]
fn bio_decoder_builds_entity_ranges() {
    let tokens = vec![
        BioToken {
            text: "张".to_string(),
            start: 0,
            end: 3,
        },
        BioToken {
            text: "三".to_string(),
            start: 3,
            end: 6,
        },
    ];
    let labels = vec!["B-PER".to_string(), "I-PER".to_string()];
    let entities = bio_decode(&tokens, &labels);
    assert_eq!(entities.len(), 1);
    assert_eq!(entities[0].entity_type, EntityType::Person);
    assert_eq!(entities[0].range, 0..6);
    assert_eq!(entities[0].source, RecognitionSource::Ner);
}

#[test]
fn onnx_provider_is_explicitly_unavailable_without_local_runtime() {
    let provider = OnnxNerProvider::unavailable("model/runtime asset not bundled");
    assert!(!provider.is_available());
    assert!(matches!(
        provider.recognize("张三"),
        Err(RecognitionError::RuntimeUnavailable(_))
    ));

    let available = OnnxNerProvider::with_runtime(Box::new(EmptyRuntime));
    assert!(available.is_available());
    assert!(available.recognize("张三").unwrap().is_empty());
}
