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
                if *entity_type == EntityType::IdCard && !valid_cn_id(found.as_str()) {
                    continue;
                }
                if *entity_type == EntityType::BankCard && !luhn_valid(found.as_str()) {
                    continue;
                }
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

fn valid_cn_id(value: &str) -> bool {
    if value.len() != 18 {
        return false;
    }
    let weights = [7, 9, 10, 5, 8, 4, 2, 1, 6, 3, 7, 9, 10, 5, 8, 4, 2];
    let checks = ['1', '0', 'X', '9', '8', '7', '6', '5', '4', '3', '2'];
    let mut sum = 0usize;
    for (index, weight) in weights.iter().enumerate() {
        let digit = value.as_bytes()[index]
            .checked_sub(b'0')
            .filter(|digit| *digit <= 9)
            .map(|digit| digit as usize);
        let Some(digit) = digit else {
            return false;
        };
        sum += digit * weight;
    }
    value
        .chars()
        .nth(17)
        .map(|check| check.to_ascii_uppercase() == checks[sum % 11])
        .unwrap_or(false)
}

fn luhn_valid(value: &str) -> bool {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let mut sum = 0usize;
    let mut double = false;
    for byte in value.bytes().rev() {
        let mut digit = (byte - b'0') as usize;
        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum += digit;
        double = !double;
    }
    sum.is_multiple_of(10)
}
