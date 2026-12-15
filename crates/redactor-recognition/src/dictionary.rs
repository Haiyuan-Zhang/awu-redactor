use std::collections::BTreeMap;

use redactor_core::{EntityMatch, EntityType, RecognitionSource};

pub struct DictionaryRecognizer {
    entries: Vec<(String, EntityType)>,
}

impl DictionaryRecognizer {
    pub fn new(entries: impl IntoIterator<Item = (String, EntityType)>) -> Self {
        let mut sorted: BTreeMap<String, EntityType> = BTreeMap::new();
        for (term, entity_type) in entries {
            sorted.insert(term.trim().to_lowercase(), entity_type);
        }
        Self {
            entries: sorted.into_iter().collect(),
        }
    }

    pub fn recognize(&self, text: &str) -> Vec<EntityMatch> {
        let mut out = Vec::new();
        for (term, entity_type) in &self.entries {
            let mut offset = 0;
            while let Some(relative) = text[offset..].to_lowercase().find(term) {
                let start = offset + relative;
                let end = start + term.len();
                out.push(EntityMatch::new(
                    start..end,
                    &text[start..end],
                    *entity_type,
                    RecognitionSource::Dictionary,
                    1.0,
                ));
                offset = end.max(start + 1);
            }
        }
        out
    }
}
