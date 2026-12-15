use redactor_core::{EntityType, RecognitionSource};
use redactor_recognition::{merge_entities, DictionaryRecognizer, RegexRecognizer};

#[test]
fn regex_and_dictionary_recognition_merge_by_priority_and_length() {
    let regex = RegexRecognizer::default_rules().unwrap();
    let dictionary =
        DictionaryRecognizer::new(vec![("中国人民银行".to_string(), EntityType::Organization)]);
    let text = "中国人民银行 13812345678";
    let mut candidates = regex.recognize(text);
    candidates.extend(dictionary.recognize(text));
    let merged = merge_entities(candidates);
    assert!(merged.iter().any(|entity| {
        entity.entity_type == EntityType::Organization
            && entity.source == RecognitionSource::Dictionary
    }));
    assert!(merged
        .iter()
        .any(|entity| entity.entity_type == EntityType::Phone));
}

#[test]
fn regex_validates_id_card_check_digits() {
    let regex = RegexRecognizer::default_rules().unwrap();
    assert!(regex
        .recognize("11010519491231002X")
        .iter()
        .any(|entity| entity.entity_type == EntityType::IdCard));
    assert!(regex
        .recognize("110105194912310021")
        .iter()
        .all(|entity| entity.entity_type != EntityType::IdCard));
}
