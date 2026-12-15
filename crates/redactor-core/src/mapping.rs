use std::collections::HashMap;

use crate::entity::EntityType;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntityKey {
    pub entity_type: EntityType,
    pub normalized: String,
}

#[derive(Debug, Default, Clone)]
pub struct ConsistencyMap {
    mappings: HashMap<EntityKey, String>,
}

impl ConsistencyMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: EntityKey, masked: String) {
        self.mappings.insert(key, masked);
    }

    pub fn get(&self, key: &EntityKey) -> Option<&str> {
        self.mappings.get(key).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.mappings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.mappings.is_empty()
    }
}

pub fn normalize_entity(text: &str) -> String {
    text.trim().to_lowercase()
}
