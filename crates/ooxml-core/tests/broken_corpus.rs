//! Rejection regression for malformed, hostile and boundary OOXML packages.

use std::path::{Path, PathBuf};

use ooxml_core::{detect_format, profile_for, validate_package, OoxmlPackage};

fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/broken")
}

#[test]
fn broken_corpus_is_rejected_without_panics() {
    let dir = corpus_dir();
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    assert_eq!(files.len(), 20, "broken corpus must contain 20 files");

    for path in files {
        let file_name = path.file_name().unwrap().to_string_lossy().into_owned();
        let must_fail_open = file_name.contains("not_zip")
            || file_name.contains("empty")
            || file_name.contains("path")
            || file_name.contains("absolute")
            || file_name.contains("backslash")
            || file_name.contains("too_many")
            || file_name.contains("zip_bomb");

        match OoxmlPackage::open(&path) {
            Err(_) if must_fail_open => {}
            Err(_) => {}
            Ok(_) if must_fail_open => {
                panic!("{file_name}: hostile/boundary package must fail during open")
            }
            Ok(package) => {
                let names: Vec<String> = package.entry_names().map(str::to_string).collect();
                let Some(format) = detect_format(&names) else {
                    continue;
                };
                let main_part = profile_for(format).main_part;
                if let Ok(report) = validate_package(&package, main_part) {
                    assert!(
                        !report.is_valid(),
                        "{file_name}: invalid package unexpectedly validated"
                    );
                }
            }
        }
    }
}
