use std::collections::BTreeMap;
use std::path::PathBuf;

use redactor_core::EntityType;
use redactor_pipeline::{process_batch, FileStatus, RedactionEngine};
use redactor_recognition::{DictionaryRecognizer, NerProvider, RecognitionError, RegexRecognizer};

struct EmptyNer;

impl NerProvider for EmptyNer {
    fn name(&self) -> &'static str {
        "empty-test-ner"
    }

    fn is_available(&self) -> bool {
        true
    }

    fn recognize(&self, _text: &str) -> Result<Vec<redactor_core::EntityMatch>, RecognitionError> {
        Ok(Vec::new())
    }
}

#[test]
fn batch_pipeline_redacts_three_native_office_formats() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/office");
    let inputs = vec![
        root.join("docx/01_cross_run.docx"),
        root.join("xlsx/01_shared_inline_comments.xlsx"),
        root.join("pptx/01_shape_table_notes.pptx"),
    ];
    let temp = tempfile::tempdir().unwrap();
    let engine = RedactionEngine::new(
        RegexRecognizer::default_rules().unwrap(),
        DictionaryRecognizer::new(vec![("SECRETDATA".to_string(), EntityType::Organization)]),
        Some(&EmptyNer),
        BTreeMap::new(),
        true,
    );
    let report = process_batch(&inputs, temp.path(), engine);
    assert_eq!(report.files.len(), 3);
    assert!(report
        .files
        .iter()
        .all(|file| file.status == FileStatus::Pass));
    assert!(report.files.iter().all(|file| file.replacement_count > 0));
    let first_mask = report.files[0].entities[0].masked.clone();
    assert!(report
        .files
        .iter()
        .flat_map(|file| &file.entities)
        .all(|entity| entity.masked == first_mask));
    assert_eq!(report.status(), FileStatus::Pass);
}
