//! Shared headless execution layer for 阿悟文件脱敏工具 GUI and CLI.
//!
//! Both frontends load the same single-file `AppConfig` and call
//! [`run_batch`] here, so identical configuration produces identical output.

use std::path::{Path, PathBuf};

use redactor_config::{load_effective_config, AppConfig};
use redactor_onnx::EspejoNerProvider;
use redactor_pipeline::{process_batch, RedactionEngine};
use redactor_recognition::{DictionaryRecognizer, RegexRecognizer};

pub use redactor_config;
pub use redactor_pipeline::{BatchReport, FileReport, FileStatus};

/// Fully resolved settings for one batch run.
#[derive(Debug, Clone)]
pub struct RunSettings {
    pub config: AppConfig,
    /// Resolved local NER model directory, if configured.
    pub model_dir: Option<PathBuf>,
    /// Path of the config file when one was loaded from disk.
    pub config_path: Option<PathBuf>,
}

impl RunSettings {
    pub fn from_config(config: AppConfig, config_path: Option<&Path>) -> Self {
        let model_dir = resolve_model_dir(config.model_dir.as_deref(), config_path);
        Self {
            config,
            model_dir,
            config_path: config_path.map(Path::to_path_buf),
        }
    }

    pub fn with_model_override(mut self, model_dir: Option<&Path>) -> Self {
        if let Some(model_dir) = model_dir {
            self.model_dir = Some(model_dir.to_path_buf());
        }
        self
    }
}

/// Load the config file (or embedded default) and resolve runtime paths.
pub fn load_settings(
    config_path: Option<&Path>,
    model_dir_override: Option<&Path>,
) -> Result<RunSettings, String> {
    let config = load_effective_config(config_path)?;
    Ok(RunSettings::from_config(config, config_path).with_model_override(model_dir_override))
}

fn resolve_model_dir(value: Option<&str>, config_path: Option<&Path>) -> Option<PathBuf> {
    let value = value.map(str::trim).filter(|value| !value.is_empty())?;
    let path = PathBuf::from(value);
    if path.is_relative() {
        if let Some(parent) = config_path
            .and_then(Path::parent)
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            return Some(parent.join(path));
        }
    }
    Some(path)
}

/// Recursively collect supported Office inputs, sorted for deterministic batches.
pub fn collect_inputs(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return if is_supported(path) {
            vec![path.to_path_buf()]
        } else {
            Vec::new()
        };
    }
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                out.extend(collect_inputs(&child));
            } else if is_supported(&child) {
                out.push(child);
            }
        }
    }
    out.sort();
    out
}

pub fn is_supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "docx" | "xlsx" | "pptx" | "doc" | "xls"
    )
}

/// Run one batch exactly as configured. Frontends only handle presentation.
pub fn run_batch(
    input: &Path,
    output: &Path,
    settings: &RunSettings,
) -> Result<BatchReport, String> {
    let inputs = collect_inputs(input);
    if inputs.is_empty() {
        return Err("no supported input files found".to_string());
    }
    std::fs::create_dir_all(output).map_err(|error| format!("output error: {error}"))?;
    let provider = match &settings.model_dir {
        Some(model_dir) => Some(
            EspejoNerProvider::from_bundle(model_dir)
                .map_err(|error| format!("NER model error: {error}"))?,
        ),
        None => None,
    };
    let ner_provider = provider
        .as_ref()
        .map(|provider| provider as &dyn redactor_recognition::NerProvider);
    let regex = RegexRecognizer::default_rules().map_err(|error| error.to_string())?;
    let engine = RedactionEngine::new(
        regex,
        DictionaryRecognizer::new(settings.config.dictionary.typed_entries()),
        ner_provider,
        settings.config.policies.clone(),
        settings.config.consistent_batch,
    );
    Ok(process_batch(&inputs, output, engine))
}

/// CLI exit policy: `INCOMPLETE` fails unless explicitly allowed.
pub fn cli_exit_ok(status: FileStatus, allow_incomplete: bool) -> bool {
    matches!(status, FileStatus::Pass | FileStatus::Warning) || allow_incomplete
}
