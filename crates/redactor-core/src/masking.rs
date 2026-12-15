use serde::{Deserialize, Serialize};

use crate::entity::EntityType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskStrategy {
    PreserveEnds,
    Initials,
    InitialsAndSuffix,
    Wildcard,
    HierarchicalAddress,
    DictionaryMapping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaskPolicy {
    pub enabled: bool,
    pub strategy: MaskStrategy,
    pub keep_prefix: usize,
    pub keep_suffix: usize,
    #[serde(default)]
    pub preserve_suffix: Vec<String>,
}

impl Default for MaskPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            strategy: MaskStrategy::PreserveEnds,
            keep_prefix: 1,
            keep_suffix: 0,
            preserve_suffix: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskedEntity {
    pub entity_type: EntityType,
    pub original: String,
    pub masked: String,
}

pub fn mask_entity(original: &str, _entity_type: EntityType, policy: &MaskPolicy) -> String {
    if !policy.enabled {
        return original.to_string();
    }
    match policy.strategy {
        MaskStrategy::Wildcard => "*".repeat(original.chars().count()),
        MaskStrategy::PreserveEnds => {
            preserve_ends(original, policy.keep_prefix, policy.keep_suffix)
        }
        MaskStrategy::Initials => initials_mask(original, ""),
        MaskStrategy::InitialsAndSuffix => {
            let suffix =
                longest_preserved_suffix(original, &policy.preserve_suffix).unwrap_or_default();
            initials_mask(original, suffix)
        }
        MaskStrategy::HierarchicalAddress => hierarchical_address(original),
        MaskStrategy::DictionaryMapping => original.to_string(),
    }
}

fn preserve_ends(original: &str, prefix: usize, suffix: usize) -> String {
    let chars: Vec<char> = original.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let prefix = prefix.min(chars.len());
    let suffix = suffix.min(chars.len().saturating_sub(prefix));
    let masked_len = chars.len().saturating_sub(prefix + suffix);
    let mut out: String = chars[..prefix].iter().collect();
    out.push_str(&"*".repeat(masked_len));
    out.extend(chars[chars.len() - suffix..].iter());
    out
}

fn initials_mask(original: &str, suffix: &str) -> String {
    let chars: Vec<char> = original.chars().collect();
    let suffix_chars: Vec<char> = suffix.chars().collect();
    let body_len = chars.len().saturating_sub(suffix_chars.len());
    if body_len == 0 {
        return "*".repeat(chars.len());
    }
    let first = chars[0];
    let initial = pinyin_initial(first);
    let masked_body = "*".repeat(body_len.saturating_sub(1));
    format!("{initial}{masked_body}{suffix}")
}

fn longest_preserved_suffix<'a>(original: &str, suffixes: &'a [String]) -> Option<&'a str> {
    suffixes
        .iter()
        .filter(|suffix| original.ends_with(suffix.as_str()))
        .max_by_key(|suffix| suffix.chars().count())
        .map(String::as_str)
}

fn hierarchical_address(original: &str) -> String {
    let chars: Vec<char> = original.chars().collect();
    let admin_markers = chars
        .iter()
        .filter(|ch| matches!(**ch, '省' | '市' | '区' | '县'))
        .count();
    let target_markers = if admin_markers >= 2 { 2 } else { 1 };
    let mut preserve = 0;
    let mut seen_markers = 0;
    for ch in &chars {
        preserve += 1;
        if matches!(*ch, '省' | '市' | '区' | '县') {
            seen_markers += 1;
            if seen_markers >= target_markers {
                break;
            }
        }
    }
    let preserve = if preserve == 0 {
        chars.len().min(2)
    } else {
        preserve
    };
    preserve_ends(original, preserve.min(chars.len()), 0)
}

fn pinyin_initial(ch: char) -> char {
    match ch {
        '张' | '赵' | '周' | '郑' | '中' | '重' => 'Z',
        '成' | '陈' | '常' | '昌' => 'C',
        '李' | '刘' | '罗' | '吕' => 'L',
        '王' | '吴' | '魏' | '文' => 'W',
        '黄' | '胡' | '何' | '韩' => 'H',
        '国' | '高' | '郭' | '龚' => 'G',
        _ if ch.is_ascii_alphabetic() => ch.to_ascii_uppercase(),
        _ => 'X',
    }
}
