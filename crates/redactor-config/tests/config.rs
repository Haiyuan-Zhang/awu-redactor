use redactor_config::{
    load_default_config, load_effective_config, parse_config, DictionaryConfig, PolicyConfig,
};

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

#[test]
fn embedded_default_config_is_valid_and_stable() {
    let first = load_default_config().unwrap();
    let second = load_effective_config(None).unwrap();
    assert_eq!(first.version, 1);
    assert_eq!(first.policies.len(), 5);
    assert_eq!(first.dictionary.entries.len(), 2);
    assert!(!first.consistent_batch);
    assert!(first.model_dir.is_none());
    assert_eq!(first.policies.len(), second.policies.len());
    assert_eq!(
        first.dictionary.entries.len(),
        second.dictionary.entries.len()
    );
}

#[test]
fn single_file_config_carries_rules_and_batch_flag() {
    let json = r#"{
        "version": 1,
        "policies": {
            "person": {
                "enabled": true,
                "strategy": "wildcard",
                "keep_prefix": 0,
                "keep_suffix": 0,
                "preserve_suffix": []
            }
        },
        "dictionary": {
            "version": 1,
            "entries": [{ "text": "示例公司", "entity_type": "company" }]
        },
        "consistent_batch": true,
        "model_dir": "models/ner"
    }"#;
    let config = parse_config(json).unwrap();
    assert_eq!(config.policies.len(), 1);
    assert_eq!(config.dictionary.entries.len(), 1);
    assert!(config.consistent_batch);
    assert_eq!(config.model_dir.as_deref(), Some("models/ner"));
}

#[test]
fn unsupported_config_version_is_rejected() {
    let error = parse_config(r#"{"version": 99}"#).unwrap_err();
    assert!(error.contains("unsupported config version"));
}
