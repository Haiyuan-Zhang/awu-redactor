use std::ops::Range;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Person,
    IdCard,
    Phone,
    BankCard,
    CreditCode,
    Address,
    Company,
    Organization,
    Email,
    Telephone,
    Date,
    Unknown,
}

impl EntityType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::IdCard => "id_card",
            Self::Phone => "phone",
            Self::BankCard => "bank_card",
            Self::CreditCode => "credit_code",
            Self::Address => "address",
            Self::Company => "company",
            Self::Organization => "organization",
            Self::Email => "email",
            Self::Telephone => "telephone",
            Self::Date => "date",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecognitionSource {
    Dictionary,
    Ner,
    Regex,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EntityMatch {
    pub range: Range<usize>,
    pub entity_type: EntityType,
    pub text: String,
    pub source: RecognitionSource,
    pub confidence: f32,
}

impl EntityMatch {
    pub fn new(
        range: Range<usize>,
        text: impl Into<String>,
        entity_type: EntityType,
        source: RecognitionSource,
        confidence: f32,
    ) -> Self {
        Self {
            range,
            entity_type,
            text: text.into(),
            source,
            confidence,
        }
    }
}
