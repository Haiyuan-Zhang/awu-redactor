use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::error::{LegacyError, Result};
use crate::report::LegacyFormat;

pub(crate) struct LegacyStreams {
    pub names: Vec<String>,
    pub text: String,
    pub warnings: Vec<String>,
}

pub(crate) fn inspect_streams(path: &Path, format: LegacyFormat) -> Result<LegacyStreams> {
    let mut compound = cfb::open(path).map_err(|error| LegacyError::Cfb(error.to_string()))?;
    let stream_paths: Vec<PathBuf> = compound
        .walk()
        .filter(|entry| entry.is_stream())
        .map(|entry| entry.path().to_path_buf())
        .collect();
    let mut names = Vec::new();
    let mut chunks = Vec::new();
    let mut warnings = Vec::new();
    let required = match format {
        LegacyFormat::Doc => "WordDocument",
        LegacyFormat::Xls => "Workbook",
    };
    let alternate_workbook = format == LegacyFormat::Xls;
    let mut saw_required = false;

    for stream_path in stream_paths {
        let name = stream_path
            .to_string_lossy()
            .trim_start_matches('/')
            .to_string();
        names.push(name.clone());
        let mut stream = compound
            .open_stream(&stream_path)
            .map_err(|error| LegacyError::Cfb(error.to_string()))?;
        let mut bytes = Vec::new();
        stream
            .read_to_end(&mut bytes)
            .map_err(|error| LegacyError::Cfb(error.to_string()))?;
        let is_required = name == required || (alternate_workbook && name == "Book");
        saw_required |= is_required;
        if is_required || matches!(name.as_str(), "1Table" | "0Table" | "Data") {
            let text = extract_plausible_text(&bytes);
            if !text.is_empty() {
                chunks.push(text);
            }
        }
    }

    if !saw_required {
        return Err(LegacyError::MissingStream(required.to_string()));
    }
    if chunks.is_empty() {
        warnings
            .push("no readable legacy text runs were recovered from primary streams".to_string());
    }
    let text = chunks.join("\n");
    Ok(LegacyStreams {
        names,
        text,
        warnings,
    })
}

pub(crate) fn extract_plausible_text(bytes: &[u8]) -> String {
    let mut candidates = Vec::new();
    let utf16 = extract_utf16le_runs(bytes);
    if !utf16.is_empty() {
        candidates.extend(utf16);
    } else {
        candidates.extend(extract_ascii_runs(bytes));
    }
    let mut out = Vec::new();
    for candidate in candidates {
        for line in candidate
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .split(['\n', '\u{7}', '\u{b}'])
        {
            let line = line.trim_matches(|c: char| c == '\0' || c == '\u{feff}');
            if line.chars().any(|c| !c.is_whitespace()) {
                out.push(line.to_string());
            }
        }
    }
    out.join("\n")
}

fn extract_utf16le_runs(bytes: &[u8]) -> Vec<String> {
    let mut runs = Vec::new();
    let mut current = String::new();
    for pair in bytes.chunks_exact(2) {
        let unit = u16::from_le_bytes([pair[0], pair[1]]);
        match char::from_u32(unit as u32) {
            Some(ch) if is_plausible_char(ch) => current.push(ch),
            _ => {
                if current.trim().chars().count() >= 2 {
                    runs.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
            }
        }
    }
    if current.trim().chars().count() >= 2 {
        runs.push(current);
    }
    dedupe(runs)
}

fn extract_ascii_runs(bytes: &[u8]) -> Vec<String> {
    let mut runs = Vec::new();
    let mut current = Vec::new();
    for byte in bytes {
        let ch = *byte as char;
        if is_plausible_char(ch) && ch.is_ascii() {
            current.push(ch);
        } else {
            if current.iter().filter(|c| !c.is_whitespace()).count() >= 2 {
                runs.push(current.iter().collect());
            }
            current.clear();
        }
    }
    if current.iter().filter(|c| !c.is_whitespace()).count() >= 2 {
        runs.push(current.into_iter().collect());
    }
    dedupe(runs)
}

fn dedupe(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

fn is_plausible_char(ch: char) -> bool {
    ch.is_alphanumeric()
        || ch.is_whitespace()
        || matches!(
            ch,
            '，' | '。'
                | '：'
                | '；'
                | '、'
                | '！'
                | '？'
                | '（'
                | '）'
                | '【'
                | '】'
                | '《'
                | '》'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '-'
                | '_'
                | '/'
                | '\\'
                | '.'
                | ','
                | ':'
                | ';'
                | '('
                | ')'
                | '['
                | ']'
                | '{'
                | '}'
                | '%'
                | '#'
                | '&'
                | '*'
                | '+'
                | '='
                | '?'
                | '!'
                | '\''
                | '"'
                | '@'
        )
}
