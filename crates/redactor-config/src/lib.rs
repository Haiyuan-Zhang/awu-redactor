//! Local-only configuration files. No remote model or dictionary loading.
//!
//! `AppConfig` is the single configuration file shared by the GUI and the CLI.
//! Both frontends load it through the same function, so the same file always
//! produces the same redaction plan and output.

use std::collections::BTreeMap;
use std::path::Path;

use redactor_core::{EntityType, MaskPolicy};
use serde::{Deserialize, Serialize};

/// Embedded default configuration, used when no `--config` file is supplied.
/// Embedding keeps packaged GUI/CLI installs independent of the source tree.
pub const EMBEDDED_DEFAULT_CONFIG: &str = include_str!("../../../assets/config/default.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    pub version: u32,
    pub policies: BTreeMap<String, MaskPolicy>,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        let mut policies = BTreeMap::new();
        policies.insert("person".to_string(), MaskPolicy::default());
        policies.insert(
            "id_card".to_string(),
            MaskPolicy {
                keep_prefix: 3,
                keep_suffix: 4,
                ..MaskPolicy::default()
            },
        );
        policies.insert(
            "phone".to_string(),
            MaskPolicy {
                keep_prefix: 3,
                keep_suffix: 4,
                ..MaskPolicy::default()
            },
        );
        policies.insert(
            "company".to_string(),
            MaskPolicy {
                strategy: redactor_core::MaskStrategy::InitialsAndSuffix,
                preserve_suffix: vec!["有限公司".to_string(), "股份有限公司".to_string()],
                ..MaskPolicy::default()
            },
        );
        Self {
            version: 1,
            policies,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictionaryEntry {
    pub text: String,
    pub entity_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictionaryConfig {
    pub version: u32,
    pub entries: Vec<DictionaryEntry>,
}

impl Default for DictionaryConfig {
    fn default() -> Self {
        Self {
            version: 1,
            entries: Vec::new(),
        }
    }
}

impl DictionaryConfig {
    pub fn typed_entries(&self) -> Vec<(String, EntityType)> {
        self.entries
            .iter()
            .map(|entry| (entry.text.clone(), parse_entity_type(&entry.entity_type)))
            .collect()
    }
}

/// Single configuration file shared by 阿悟文件脱敏工具 GUI and CLI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u32,
    #[serde(default)]
    pub policies: BTreeMap<String, MaskPolicy>,
    #[serde(default)]
    pub dictionary: DictionaryConfig,
    #[serde(default)]
    pub consistent_batch: bool,
    #[serde(default)]
    pub model_dir: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            policies: PolicyConfig::default().policies,
            dictionary: DictionaryConfig::default(),
            consistent_batch: false,
            model_dir: None,
        }
    }
}

pub fn load_policy(path: &Path) -> Result<PolicyConfig, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

pub fn load_dictionary(path: &Path) -> Result<DictionaryConfig, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

/// Parse the single-file configuration and reject unsupported versions.
pub fn parse_config(json: &str) -> Result<AppConfig, String> {
    let config: AppConfig = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if config.version != 1 {
        return Err(format!("unsupported config version: {}", config.version));
    }
    Ok(config)
}

/// Load a configuration file from disk.
pub fn load_config(path: &Path) -> Result<AppConfig, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
    parse_config(&text)
}

/// Load the embedded default configuration.
pub fn load_default_config() -> Result<AppConfig, String> {
    parse_config(EMBEDDED_DEFAULT_CONFIG)
}

/// Load `path` when given, otherwise the embedded default configuration.
pub fn load_effective_config(path: Option<&Path>) -> Result<AppConfig, String> {
    match path {
        Some(path) => load_config(path),
        None => load_default_config(),
    }
}

fn parse_entity_type(value: &str) -> EntityType {
    match value.to_ascii_lowercase().as_str() {
        "person" => EntityType::Person,
        "id_card" => EntityType::IdCard,
        "phone" => EntityType::Phone,
        "bank_card" => EntityType::BankCard,
        "credit_code" => EntityType::CreditCode,
        "address" => EntityType::Address,
        "company" => EntityType::Company,
        "organization" => EntityType::Organization,
        "email" => EntityType::Email,
        "telephone" => EntityType::Telephone,
        "date" => EntityType::Date,
        _ => EntityType::Unknown,
    }
}
