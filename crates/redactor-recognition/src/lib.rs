//! Recognition layer. Providers see logical text only.

mod dictionary;
mod merge;
mod provider;
mod regex_rules;

pub use dictionary::DictionaryRecognizer;
pub use merge::{merge_entities, source_priority};
pub use provider::{NerProvider, RecognitionError};
pub use regex_rules::RegexRecognizer;
