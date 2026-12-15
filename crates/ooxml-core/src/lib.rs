//! `ooxml-core` —— Offline Redactor 的 OOXML 包处理核心。
//!
//! 职责（M1）：
//! * ZIP 包读取（含 zip 炸弹/路径穿越防护）
//! * `TextOffsetMap` 所需的 part 级读写与 SHA-256 字节基线
//! * `[Content_Types].xml`、`.rels` 解析
//! * 结构完整性验证
//! * **字节保持写回**：未修改 ZIP 条目 raw copy，仅替换改动 part
//!
//! 设计依据：`docs/OOXML_MODULE_DESIGN.md`。

pub mod content_types;
pub mod error;
pub mod package;
pub mod registry;
pub mod rels;
pub mod rewrite;
pub mod validation;
pub mod xml_text;

pub use content_types::ContentTypes;
pub use error::{OoxmlError, Result};
pub use package::{EntryInfo, OoxmlPackage};
pub use registry::{
    detect_format, known_unsupported_carriers, profile_for, text_parts, FormatProfile, OfficeFormat,
};
pub use rels::{Relationship, Relationships};
pub use rewrite::{read_part_bytes, OoxmlRewriter};
pub use validation::{ensure_valid, validate_package, ValidationReport};
