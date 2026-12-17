use std::path::PathBuf;
use std::process::Command;

use redactor_runtime::{load_settings, run_batch};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/docx/01_cross_run.docx")
}

fn write_config(dir: &std::path::Path) -> PathBuf {
    let path = dir.join("rules.json");
    let json = r#"{
        "version": 1,
        "policies": {
            "person": {
                "enabled": true,
                "strategy": "initials",
                "keep_prefix": 1,
                "keep_suffix": 0,
                "preserve_suffix": []
            },
            "organization": {
                "enabled": true,
                "strategy": "wildcard",
                "keep_prefix": 0,
                "keep_suffix": 0,
                "preserve_suffix": []
            }
        },
        "dictionary": {
            "version": 1,
            "entries": [
                { "text": "SECRETDATA", "entity_type": "organization" }
            ]
        },
        "consistent_batch": true,
        "model_dir": null
    }"#;
    std::fs::write(&path, json).unwrap();
    path
}

#[test]
fn cli_and_shared_runtime_produce_byte_identical_output() {
    let temp = tempfile::tempdir().unwrap();
    let config = write_config(temp.path());
    let cli_out = temp.path().join("cli-out");
    let runtime_out = temp.path().join("runtime-out");

    let status = Command::new(env!("CARGO_BIN_EXE_awu-redactor"))
        .arg("--config")
        .arg(&config)
        .arg("process")
        .arg(fixture())
        .arg("--output")
        .arg(&cli_out)
        .arg("--allow-incomplete")
        .status()
        .unwrap();
    assert!(status.success());

    let settings = load_settings(Some(&config), None).unwrap();
    let report = run_batch(&fixture(), &runtime_out, &settings).unwrap();
    assert!(report.files[0].replacement_count > 0);

    let cli_file = cli_out.join("01_cross_run.docx");
    let runtime_file = runtime_out.join("01_cross_run.docx");
    let cli_bytes = std::fs::read(&cli_file).unwrap();
    let runtime_bytes = std::fs::read(&runtime_file).unwrap();
    assert_eq!(cli_bytes, runtime_bytes);
}

#[test]
fn help_shows_product_name_and_shared_config_option() {
    let output = Command::new(env!("CARGO_BIN_EXE_awu-redactor"))
        .arg("--help")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("阿悟文件脱敏工具"));
    assert!(stdout.contains("--config"));
}
