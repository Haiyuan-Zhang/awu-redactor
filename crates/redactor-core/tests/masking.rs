use redactor_core::{mask_entity, EntityType, MaskPolicy, MaskStrategy};

#[test]
fn every_mask_strategy_is_deterministic() {
    let preserve = MaskPolicy {
        strategy: MaskStrategy::PreserveEnds,
        keep_prefix: 3,
        keep_suffix: 4,
        ..MaskPolicy::default()
    };
    assert_eq!(
        mask_entity("13812345678", EntityType::Phone, &preserve),
        "138****5678"
    );

    let initials = MaskPolicy {
        strategy: MaskStrategy::Initials,
        ..MaskPolicy::default()
    };
    assert_eq!(mask_entity("张三", EntityType::Person, &initials), "Z*");
    assert_eq!(mask_entity("李四", EntityType::Person, &initials), "L*");

    let suffix = MaskPolicy {
        strategy: MaskStrategy::InitialsAndSuffix,
        preserve_suffix: vec!["银行".to_string()],
        ..MaskPolicy::default()
    };
    assert_eq!(
        mask_entity("中国人民银行", EntityType::Organization, &suffix),
        "Z***银行"
    );

    let wildcard = MaskPolicy {
        strategy: MaskStrategy::Wildcard,
        ..MaskPolicy::default()
    };
    assert_eq!(mask_entity("张三", EntityType::Person, &wildcard), "**");

    let address = MaskPolicy {
        strategy: MaskStrategy::HierarchicalAddress,
        ..MaskPolicy::default()
    };
    let masked_address = mask_entity("四川省成都市武侯区某街道", EntityType::Address, &address);
    assert!(masked_address.starts_with("四川省成都市"));
    assert!(masked_address.contains('*'));

    let dictionary = MaskPolicy {
        strategy: MaskStrategy::DictionaryMapping,
        ..MaskPolicy::default()
    };
    assert_eq!(
        mask_entity("固定映射", EntityType::Unknown, &dictionary),
        "固定映射"
    );
}
