//! Shared deterministic redaction model.

pub mod entity;
pub mod mapping;
pub mod masking;

pub use entity::{EntityMatch, EntityType, RecognitionSource};
pub use mapping::{normalize_entity, ConsistencyMap, EntityKey};
pub use masking::{mask_entity, MaskPolicy, MaskStrategy, MaskedEntity};
