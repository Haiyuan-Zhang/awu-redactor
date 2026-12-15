use redactor_core::{EntityMatch, EntityType, RecognitionSource};
use regex::Regex;

use crate::provider::RecognitionError;

pub struct RegexRecognizer {
    rules: Vec<(Regex, EntityType, f32)>,
}

impl RegexRecognizer {
    pub fn default_rules() -> Result<Self, RecognitionError> {
        let rules = vec![
            (r"1[3-9]\d{9}", EntityType::Phone, 0.98),
            (r"\d{17}[\dXx]", EntityType::IdCard, 0.95),
            (r"\b\d{16,19}\b", EntityType::BankCard, 0.85),
            (
                r"[0-9A-HJ-NPQRTUWXY]{2}\d{6}[0-9A-HJ-NPQRTUWXY]{10}",
                EntityType::CreditCode,
                0.9,
            ),
            (
                r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
                EntityType::Email,
                0.98,
            ),
            (
                r"(?:\+?86[- ]?)?(?:0\d{2,3}[- ]?)?\d{7,8}",
                EntityType::Telephone,
                0.8,
            ),
        ];
        let mut compiled = Vec::new();
        for (pattern, entity_type, confidence) in rules {
            let regex = Regex::new(pattern)
                .map_err(|error| RecognitionError::Inference(error.to_string()))?;
            compiled.push((regex, entity_type, confidence));
        }
        Ok(Self { rules: compiled })
    }

    pub fn recognize(&self, text: &str) -> Vec<EntityMatch> {
        let mut out = Vec::new();
        for (regex, entity_type, confidence) in &self.rules {
            for found in regex.find_iter(text) {
                out.push(EntityMatch::new(
                    found.start()..found.end(),
                    found.as_str(),
                    *entity_type,
                    RecognitionSource::Regex,
                    *confidence,
                ));
            }
        }
        out
    }
}
