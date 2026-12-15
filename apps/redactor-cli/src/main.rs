use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use redactor_config::{load_dictionary, load_policy, DictionaryConfig, PolicyConfig};
use redactor_pipeline::{process_batch, FileStatus, RedactionEngine};
use redactor_recognition::{DictionaryRecognizer, RegexRecognizer};

#[derive(Debug, Parser)]
#[command(
    name = "redactor",
    version,
    about = "Offline Office document redaction"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Redact one file or a directory of supported Office files.
    Process {
        input: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        policy: Option<PathBuf>,
        #[arg(long)]
        dictionary: Option<PathBuf>,
        #[arg(long)]
        consistent_batch: bool,
        #[arg(long)]
        allow_incomplete: bool,
    },
    /// Check local-only runtime prerequisites.
    Doctor,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Doctor => {
            println!("offline=true");
            println!("onnx_ner=unavailable_until_local_model_and_runtime_are_bundled");
            println!("legacy_engine=minimal-cfb-text-v1");
            ExitCode::SUCCESS
        }
        Command::Process {
            input,
            output,
            policy,
            dictionary,
            consistent_batch,
            allow_incomplete,
        } => {
            let policies = policy
                .map(|path| load_policy(&path))
                .unwrap_or_else(|| Ok(PolicyConfig::default()))
                .unwrap_or_else(|error| {
                    eprintln!("policy error: {error}");
                    PolicyConfig::default()
                });
            let dictionary = dictionary
                .map(|path| load_dictionary(&path))
                .unwrap_or_else(|| {
                    Ok(DictionaryConfig {
                        version: 1,
                        entries: Vec::new(),
                    })
                })
                .unwrap_or_else(|error| {
                    eprintln!("dictionary error: {error}");
                    DictionaryConfig {
                        version: 1,
                        entries: Vec::new(),
                    }
                });
            let inputs = collect_inputs(&input);
            if inputs.is_empty() {
                eprintln!("no supported input files found");
                return ExitCode::FAILURE;
            }
            if let Err(error) = std::fs::create_dir_all(&output) {
                eprintln!("output error: {error}");
                return ExitCode::FAILURE;
            }
            let engine = RedactionEngine::new(
                RegexRecognizer::default_rules().unwrap(),
                DictionaryRecognizer::new(dictionary.typed_entries()),
                None,
                policies.policies,
                consistent_batch,
            );
            let report = process_batch(&inputs, &output, engine);
            for file in &report.files {
                println!(
                    "{} -> {} [{:?}] replacements={}",
                    file.input, file.output, file.status, file.replacement_count
                );
                for error in &file.errors {
                    eprintln!("  error: {error}");
                }
                for issue in &file.incomplete {
                    eprintln!("  incomplete: {issue}");
                }
            }
            match report.status() {
                FileStatus::Pass | FileStatus::Warning => ExitCode::SUCCESS,
                FileStatus::Incomplete | FileStatus::Error => {
                    if allow_incomplete {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
            }
        }
    }
}

fn collect_inputs(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return if supported(path) {
            vec![path.to_path_buf()]
        } else {
            Vec::new()
        };
    }
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let child = entry.path();
            if child.is_dir() {
                out.extend(collect_inputs(&child));
            } else if supported(&child) {
                out.push(child);
            }
        }
    }
    out.sort();
    out
}

fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "docx" | "xlsx" | "pptx" | "doc" | "xls"
    )
}
