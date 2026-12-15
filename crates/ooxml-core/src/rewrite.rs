//! Byte-preserving OOXML package rewrite.
//!
//! Design reference: Foldly `StreamingOxmlRewriter` (`ref/Foldly/crates/oxml/src/archive.rs:173`),
//! re-expressed for Offline Redactor: unchanged ZIP entries are copied as raw
//! compressed bytes (`raw_copy_file`), only changed parts are re-written.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::content_types::CONTENT_TYPES_PART;
use crate::error::{OoxmlError, Result};
use crate::package::{inspect_entries, validate_entry_name, OoxmlPackage};
use crate::rels::PACKAGE_RELS_PART;
use crate::validation::ensure_valid;

/// Package rewriter. Never writes in place: the target must not exist.
pub struct OoxmlRewriter;

impl OoxmlRewriter {
    /// Rewrite `source` into `target`:
    /// * unchanged entries are copied byte-for-byte (raw compressed copy),
    /// * `replacements` (part name -> new uncompressed bytes) overwrite parts,
    /// * `additions` are appended (sorted by name),
    /// * `removals` are dropped together with their references (caller duty).
    ///
    /// Returns the names of changed parts. Fails before creating `target` on
    /// any inconsistency; validates the produced package before persisting.
    #[allow(clippy::too_many_arguments)]
    pub fn rewrite_with_changes(
        source: impl AsRef<Path>,
        target: impl AsRef<Path>,
        replacements: &HashMap<String, Vec<u8>>,
        additions: &HashMap<String, Vec<u8>>,
        removals: &HashSet<String>,
        required_main_part: &str,
    ) -> Result<Vec<String>> {
        let source = source.as_ref();
        let target = target.as_ref();
        if target.exists() {
            return Err(OoxmlError::TargetExists(target.to_path_buf()));
        }

        let file = File::open(source)?;
        let mut archive = zip::ZipArchive::new(file)?;
        let entries = inspect_entries(&mut archive)?;
        let names: HashSet<&str> = entries.iter().map(|e| e.name.as_str()).collect();

        for name in replacements.keys() {
            if !names.contains(name.as_str()) {
                return Err(OoxmlError::PartNotFound(name.clone()));
            }
        }
        for name in additions.keys() {
            validate_entry_name(name)?;
            if names.contains(name.as_str()) || replacements.contains_key(name) {
                return Err(OoxmlError::ConflictingChange(format!(
                    "added part `{name}` already exists or is replaced"
                )));
            }
        }
        for name in removals {
            validate_entry_name(name)?;
            if !names.contains(name.as_str()) {
                return Err(OoxmlError::PartNotFound(name.clone()));
            }
            if replacements.contains_key(name) || additions.contains_key(name) {
                return Err(OoxmlError::ConflictingChange(format!(
                    "removed part `{name}` is also replaced or added"
                )));
            }
            if [CONTENT_TYPES_PART, PACKAGE_RELS_PART, required_main_part].contains(&name.as_str())
            {
                return Err(OoxmlError::ConflictingChange(format!(
                    "required package part cannot be removed: `{name}`"
                )));
            }
        }

        // Added parts inherit the modification stamp of the main part.
        let stamp_time = entries
            .iter()
            .position(|e| e.name == required_main_part)
            .or_else(|| entries.iter().position(|e| !e.is_dir))
            .and_then(|index| archive.by_index(index).ok())
            .and_then(|entry| entry.last_modified())
            .unwrap_or_default();

        let parent = target
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let temp = tempfile::Builder::new()
            .prefix(".ooxml-")
            .suffix(".tmp")
            .tempfile_in(parent)?;
        let output = temp.reopen()?;
        let mut writer = ZipWriter::new(output);
        let mut changed = Vec::new();

        for (index, entry) in entries.iter().enumerate() {
            let name = entry.name.clone();
            if removals.contains(&name) {
                changed.push(name);
                continue;
            }
            if let Some(new_bytes) = replacements.get(&name) {
                let original = archive.by_index(index)?;
                let options = SimpleFileOptions::default()
                    .compression_method(original.compression())
                    .last_modified_time(original.last_modified().unwrap_or_default())
                    .unix_permissions(original.unix_mode().unwrap_or(0o644));
                drop(original);
                writer.start_file(name.clone(), options)?;
                writer.write_all(new_bytes)?;
                changed.push(name);
            } else {
                let original = archive.by_index_raw(index)?;
                writer.raw_copy_file(original)?;
            }
        }

        let mut added: Vec<&String> = additions.keys().collect();
        added.sort();
        for name in added {
            let options = SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .last_modified_time(stamp_time)
                .unix_permissions(0o644);
            writer.start_file(name.as_str(), options)?;
            writer.write_all(&additions[name])?;
            changed.push(name.clone());
        }

        writer.finish()?.sync_all()?;

        // Validate before making the result visible.
        let candidate = OoxmlPackage::open(temp.path())?;
        ensure_valid(&candidate, required_main_part)?;
        temp.persist(target).map_err(|e| OoxmlError::Io(e.error))?;
        Ok(changed)
    }

    /// Convenience wrapper: replace parts only, keep everything else.
    pub fn rewrite(
        source: impl AsRef<Path>,
        target: impl AsRef<Path>,
        replacements: &HashMap<String, Vec<u8>>,
        required_main_part: &str,
    ) -> Result<Vec<String>> {
        Self::rewrite_with_changes(
            source,
            target,
            replacements,
            &HashMap::new(),
            &HashSet::new(),
            required_main_part,
        )
    }
}

/// Read an entire part into memory (helper for callers building replacements).
pub fn read_part_bytes(path: impl AsRef<Path>, part_name: &str) -> Result<Vec<u8>> {
    let package = OoxmlPackage::open(path)?;
    package.read_part(part_name)
}

/// Small helper for streaming reads inside this module.
#[allow(dead_code)]
fn read_all<R: Read>(mut reader: R) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    reader.read_to_end(&mut out)?;
    Ok(out)
}

// Keep Seek in scope for ZipArchive bounds used above.
const _: fn() = || {
    fn assert_seek<T: Seek>() {}
    assert_seek::<File>();
};
