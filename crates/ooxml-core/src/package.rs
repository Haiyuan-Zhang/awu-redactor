//! Read-only OOXML package access: ZIP entries, part bytes, hashes and limits.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path};

use sha2::{Digest, Sha256};
use zip::read::ZipArchive;

use crate::error::{OoxmlError, Result};

/// Maximum number of ZIP entries accepted in one package (zip bomb guard).
pub const MAX_ZIP_ENTRIES: usize = 50_000;
/// Maximum total uncompressed bytes accepted (zip bomb guard).
pub const MAX_UNCOMPRESSED_BYTES: u64 = 2_000_000_000;
/// Maximum tolerated uncompressed/compressed ratio for large archives.
pub const MAX_COMPRESSION_RATIO: u64 = 200;
/// Archives below this compressed size are exempt from the ratio check.
pub const RATIO_MIN_COMPRESSED_BYTES: u64 = 10_000;

/// Metadata of one ZIP entry inside an OOXML package.
#[derive(Debug, Clone)]
pub struct EntryInfo {
    pub name: String,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub is_dir: bool,
}

/// A read-only OOXML package (`.docx` / `.xlsx` / `.pptx`).
#[derive(Debug)]
pub struct OoxmlPackage {
    path: std::path::PathBuf,
    entries: Vec<EntryInfo>,
}

impl OoxmlPackage {
    /// Open a package read-only and inspect every entry with resource limits.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(file)?;
        let entries = inspect_entries(&mut archive)?;
        Ok(Self {
            path: path.to_path_buf(),
            entries,
        })
    }

    /// Entry names in ZIP order.
    pub fn entry_names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.name.as_str())
    }

    /// All inspected entries.
    pub fn entries(&self) -> &[EntryInfo] {
        &self.entries
    }

    pub fn contains_part(&self, name: &str) -> bool {
        self.entries.iter().any(|e| e.name == name)
    }

    /// Read one part's uncompressed bytes.
    pub fn read_part(&self, name: &str) -> Result<Vec<u8>> {
        let file = File::open(&self.path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut part = archive
            .by_name(name)
            .map_err(|_| OoxmlError::PartNotFound(name.to_string()))?;
        let mut bytes = Vec::with_capacity(part.size() as usize);
        part.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    /// SHA-256 of every file part's uncompressed bytes (byte-preservation baseline).
    pub fn part_hashes(&self) -> Result<HashMap<String, [u8; 32]>> {
        let file = File::open(&self.path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut hashes = HashMap::new();
        for index in 0..archive.len() {
            let mut part = archive.by_index(index)?;
            if part.is_dir() {
                continue;
            }
            let name = part.name().to_string();
            let mut hasher = Sha256::new();
            let mut buf = [0u8; 64 * 1024];
            loop {
                let n = part.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
            }
            let digest = hasher.finalize();
            let mut hash = [0u8; 32];
            hash.copy_from_slice(&digest);
            hashes.insert(name, hash);
        }
        Ok(hashes)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Inspect all entries while enforcing name and size limits.
pub(crate) fn inspect_entries<R: std::io::Read + std::io::Seek>(
    archive: &mut ZipArchive<R>,
) -> Result<Vec<EntryInfo>> {
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(OoxmlError::ResourceLimit(format!(
            "{} entries exceeds {}",
            archive.len(),
            MAX_ZIP_ENTRIES
        )));
    }
    let mut uncompressed = 0u64;
    let mut compressed = 0u64;
    let mut entries = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        validate_entry_name(entry.name())?;
        uncompressed = uncompressed.saturating_add(entry.size());
        compressed = compressed.saturating_add(entry.compressed_size());
        entries.push(EntryInfo {
            name: entry.name().to_string(),
            compressed_size: entry.compressed_size(),
            uncompressed_size: entry.size(),
            is_dir: entry.is_dir(),
        });
    }
    if uncompressed > MAX_UNCOMPRESSED_BYTES {
        return Err(OoxmlError::ResourceLimit(format!(
            "{uncompressed} uncompressed bytes exceeds {MAX_UNCOMPRESSED_BYTES}"
        )));
    }
    if compressed > RATIO_MIN_COMPRESSED_BYTES
        && uncompressed / compressed.max(1) > MAX_COMPRESSION_RATIO
    {
        return Err(OoxmlError::ResourceLimit(format!(
            "compression ratio {}x exceeds {}x",
            uncompressed / compressed.max(1),
            MAX_COMPRESSION_RATIO
        )));
    }
    Ok(entries)
}

/// Reject absolute paths, `..` traversal and non-normal components.
pub(crate) fn validate_entry_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(OoxmlError::InvalidEntryName(name.to_string()));
    }
    let path = Path::new(name);
    if path.is_absolute()
        || name.contains('\\')
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(OoxmlError::InvalidEntryName(name.to_string()));
    }
    Ok(())
}
