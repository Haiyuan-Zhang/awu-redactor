//! XML text decoding for OOXML parts (UTF-8 / UTF-16 with BOM).

use crate::error::{OoxmlError, Result};

/// Decode an XML part's bytes into text.
///
/// OOXML parts are XML 1.0 and may be UTF-8 (with or without BOM) or
/// UTF-16 (normally with BOM). Anything else is reported as an XML error.
pub fn decode_xml_text(part: &str, bytes: &[u8]) -> Result<String> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return std::str::from_utf8(&bytes[3..])
            .map(|s| s.to_string())
            .map_err(|e| xml_err(part, e.to_string()));
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return decode_utf16(part, &bytes[2..], true);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return decode_utf16(part, &bytes[2..], false);
    }
    std::str::from_utf8(bytes)
        .map(|s| s.to_string())
        .map_err(|e| xml_err(part, e.to_string()))
}

fn decode_utf16(part: &str, body: &[u8], little_endian: bool) -> Result<String> {
    let units: Vec<u16> = body
        .chunks_exact(2)
        .map(|c| {
            if little_endian {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .collect();
    String::from_utf16(&units).map_err(|e| xml_err(part, e.to_string()))
}

fn xml_err(part: &str, message: String) -> OoxmlError {
    OoxmlError::Xml {
        part: part.to_string(),
        message,
    }
}
