use redactor_config::{DictionaryConfig, PolicyConfig};

#[test]
fn json_policy_and_dictionary_are_local_and_parseable() {
    let policy_json = serde_json::to_string(&PolicyConfig::default()).unwrap();
    let policy: PolicyConfig = serde_json::from_str(&policy_json).unwrap();
    assert_eq!(policy.version, 1);
    assert!(policy.policies.contains_key("person"));

    let dictionary_json =
        r#"{"version":1,"entries":[{"text":"中国人民银行","entity_type":"organization"}]}"#;
    let dictionary: DictionaryConfig = serde_json::from_str(dictionary_json).unwrap();
    assert_eq!(dictionary.typed_entries().len(), 1);
}
