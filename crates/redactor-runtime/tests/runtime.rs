use std::path::PathBuf;

use redactor_config::load_default_config;
use redactor_runtime::{
    cli_exit_ok, collect_inputs, load_settings, run_batch, FileStatus, RunSettings,
};

#[test]
fn default_settings_use_embedded_config_and_no_model() {
    let settings = load_settings(None, None).unwrap();
    assert_eq!(settings.config.version, 1);
    assert!(settings.model_dir.is_none());
    assert!(!settings.config.consistent_batch);
}

#[test]
fn relative_model_dir_is_resolved_against_config_file() {
    let mut config = load_default_config().unwrap();
    config.model_dir = Some("models/ner".to_string());
    let settings = RunSettings::from_config(config, Some(std::path::Path::new("/opt/config.json")));
    assert_eq!(settings.model_dir, Some(PathBuf::from("/opt/models/ner")));
    let overridden = settings.with_model_override(Some(std::path::Path::new("/models/local")));
    assert_eq!(overridden.model_dir, Some(PathBuf::from("/models/local")));
}

#[test]
fn collect_inputs_recurses_and_filters_supported_formats() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/office");
    let inputs = collect_inputs(&root.join("docx/01_cross_run.docx"));
    assert_eq!(inputs.len(), 1);
    let dir_inputs = collect_inputs(&root);
    assert!(dir_inputs.len() >= 3);
    assert!(dir_inputs.iter().all(|path| {
        matches!(
            path.extension().and_then(|value| value.to_str()),
            Some("docx" | "xlsx" | "pptx" | "doc" | "xls")
        )
    }));
}

#[test]
fn batch_reports_incomplete_without_local_ner_model() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/office");
    let temp = tempfile::tempdir().unwrap();
    let config_path = temp.path().join("rules.json");
    std::fs::write(
        &config_path,
        r#"{
            "version": 1,
            "policies": {},
            "dictionary": {
                "version": 1,
                "entries": [{ "text": "SECRETDATA", "entity_type": "organization" }]
            },
            "consistent_batch": true,
            "model_dir": null
        }"#,
    )
    .unwrap();
    let settings = load_settings(Some(&config_path), None).unwrap();
    let report = run_batch(&root.join("docx/01_cross_run.docx"), temp.path(), &settings).unwrap();
    assert_eq!(report.files.len(), 1);
    assert_eq!(report.status(), FileStatus::Incomplete);
    assert!(report.files[0].replacement_count > 0);
    assert!(report.files[0]
        .incomplete
        .iter()
        .any(|item| item.contains("no local NER provider")));
    assert!(!cli_exit_ok(report.status(), false));
    assert!(cli_exit_ok(report.status(), true));
}

#[test]
fn empty_input_directory_is_rejected() {
    let temp = tempfile::tempdir().unwrap();
    let settings = load_settings(None, None).unwrap();
    let error = run_batch(temp.path(), temp.path(), &settings).unwrap_err();
    assert!(error.contains("no supported input files"));
}
