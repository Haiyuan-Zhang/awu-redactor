use std::collections::BTreeMap;

use redactor_core::{
    mask_entity, normalize_entity, ConsistencyMap, EntityKey, EntityMatch, MaskPolicy, MaskedEntity,
};
use redactor_recognition::{
    merge_entities, DictionaryRecognizer, NerProvider, RecognitionError, RegexRecognizer,
};
use text_mapping_engine::TextReplacement;

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub entities: Vec<EntityMatch>,
    pub masked_entities: Vec<MaskedEntity>,
    pub replacements: Vec<TextReplacement>,
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
}

pub struct RedactionEngine<'a> {
    regex: RegexRecognizer,
    dictionary: DictionaryRecognizer,
    ner: Option<&'a dyn NerProvider>,
    policies: BTreeMap<String, MaskPolicy>,
    consistency: ConsistencyMap,
    consistent_batch: bool,
}

impl<'a> RedactionEngine<'a> {
    pub fn new(
        regex: RegexRecognizer,
        dictionary: DictionaryRecognizer,
        ner: Option<&'a dyn NerProvider>,
        policies: BTreeMap<String, MaskPolicy>,
        consistent_batch: bool,
    ) -> Self {
        Self {
            regex,
            dictionary,
            ner,
            policies,
            consistency: ConsistencyMap::new(),
            consistent_batch,
        }
    }

    pub fn scan_text(&mut self, text: &str) -> Result<ScanResult, RecognitionError> {
        let mut candidates = self.regex.recognize(text);
        candidates.extend(self.dictionary.recognize(text));
        let mut warnings = Vec::new();
        let mut incomplete = Vec::new();
        if let Some(ner) = self.ner {
            if ner.is_available() {
                candidates.extend(ner.recognize(text)?);
            } else {
                incomplete.push(format!(
                    "NER provider `{}` is unavailable; NER coverage is incomplete",
                    ner.name()
                ));
            }
        } else {
            incomplete.push("no local NER provider is configured".to_string());
        }

        let entities = merge_entities(candidates);
        let recognized_entities = entities.clone();
        let mut local_consistency = ConsistencyMap::new();
        let consistency = if self.consistent_batch {
            &mut self.consistency
        } else {
            &mut local_consistency
        };
        let mut masked_entities = Vec::new();
        let mut replacements = Vec::new();
        for entity in entities {
            if consistency.is_masked_value(&entity.text) {
                continue;
            }
            let policy = self
                .policies
                .get(entity.entity_type.as_str())
                .cloned()
                .unwrap_or_default();
            let key = EntityKey {
                entity_type: entity.entity_type,
                normalized: normalize_entity(&entity.text),
            };
            let masked = if policy.strategy == redactor_core::MaskStrategy::DictionaryMapping {
                consistency
                    .get(&key)
                    .map(str::to_string)
                    .unwrap_or_else(|| mask_entity(&entity.text, entity.entity_type, &policy))
            } else if let Some(existing) = consistency.get(&key) {
                existing.to_string()
            } else {
                mask_entity(&entity.text, entity.entity_type, &policy)
            };
            consistency.insert(key, masked.clone());
            masked_entities.push(MaskedEntity {
                entity_type: entity.entity_type,
                original: entity.text.clone(),
                masked,
            });
            replacements.push(TextReplacement {
                range: entity.range.clone(),
                entity_type: entity.entity_type.as_str().to_string(),
                replacement: masked_entities
                    .last()
                    .expect("masked entity was just pushed")
                    .masked
                    .clone(),
            });
        }
        replacements.sort_by_key(|replacement| replacement.range.start);
        if replacements.is_empty() {
            warnings.push("no deterministic entities were found".to_string());
        }
        Ok(ScanResult {
            entities: recognized_entities,
            masked_entities,
            replacements,
            warnings,
            incomplete,
        })
    }
}
