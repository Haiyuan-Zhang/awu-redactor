//! Local-only configuration files. No remote model or dictionary loading.

use std::collections::BTreeMap;
use std::path::Path;

use redactor_core::{EntityType, MaskPolicy};
use serde::{Deserialize, Serialize};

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

impl DictionaryConfig {
    pub fn typed_entries(&self) -> Vec<(String, EntityType)> {
        self.entries
            .iter()
            .map(|entry| (entry.text.clone(), parse_entity_type(&entry.entity_type)))
            .collect()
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
