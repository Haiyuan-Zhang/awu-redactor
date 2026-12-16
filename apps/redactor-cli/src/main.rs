use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use redactor_config::{load_dictionary, load_policy, DictionaryConfig, PolicyConfig};
use redactor_onnx::EspejoNerProvider;
use redactor_pipeline::{process_batch, FileStatus, RedactionEngine};
use redactor_recognition::{DictionaryRecognizer, RegexRecognizer};

#[derive(Debug, Parser)]
#[command(
    name = "redactor",
    version,
    about = "Offline Office document redaction"
)]
struct Cli {
    #[arg(long, global = true)]
    model_dir: Option<PathBuf>,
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
    /// Scan and redact into a temporary output directory without touching inputs.
    Scan {
        input: PathBuf,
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
    let cli = Cli::parse();
    match cli.command {
        Command::Doctor => {
            println!("offline=true");
            match &cli.model_dir {
                Some(model_dir) => match EspejoNerProvider::from_bundle(model_dir) {
                    Ok(_) => println!("onnx_ner=available"),
                    Err(error) => {
                        eprintln!("onnx_ner=unavailable: {error}");
                        return ExitCode::FAILURE;
                    }
                },
                None => println!("onnx_ner=unavailable_until_local_model_is_selected"),
            }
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
            let policies = load_policies(policy);
            let dictionary = load_dictionaries(dictionary);
            run_process(
                &input,
                &output,
                policies,
                dictionary,
                consistent_batch,
                allow_incomplete,
                cli.model_dir.as_deref(),
            )
        }
        Command::Scan {
            input,
            policy,
            dictionary,
            consistent_batch,
            allow_incomplete,
        } => {
            let policies = load_policies(policy);
            let dictionary = load_dictionaries(dictionary);
            let temp = match tempfile::tempdir() {
                Ok(temp) => temp,
                Err(error) => {
                    eprintln!("temporary output error: {error}");
                    return ExitCode::FAILURE;
                }
            };
            run_process(
                &input,
                temp.path(),
                policies,
                dictionary,
                consistent_batch,
                allow_incomplete,
                cli.model_dir.as_deref(),
            )
        }
    }
}

fn load_policies(path: Option<PathBuf>) -> PolicyConfig {
    path.map(|path| load_policy(&path))
        .unwrap_or_else(|| {
            load_policy(
                &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../assets/policies/default.json"),
            )
        })
        .unwrap_or_else(|error| {
            eprintln!("policy error: {error}");
            PolicyConfig::default()
        })
}

fn load_dictionaries(path: Option<PathBuf>) -> DictionaryConfig {
    path.map(|path| load_dictionary(&path))
        .unwrap_or_else(|| {
            load_dictionary(
                &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../assets/dictionaries/default.json"),
            )
        })
        .unwrap_or_else(|error| {
            eprintln!("dictionary error: {error}");
            DictionaryConfig {
                version: 1,
                entries: Vec::new(),
            }
        })
}

fn run_process(
    input: &Path,
    output: &Path,
    policies: PolicyConfig,
    dictionary: DictionaryConfig,
    consistent_batch: bool,
    allow_incomplete: bool,
    model_dir: Option<&Path>,
) -> ExitCode {
    let inputs = collect_inputs(input);
    if inputs.is_empty() {
        eprintln!("no supported input files found");
        return ExitCode::FAILURE;
    }
    if let Err(error) = std::fs::create_dir_all(output) {
        eprintln!("output error: {error}");
        return ExitCode::FAILURE;
    }
    let provider = match model_dir {
        Some(model_dir) => match EspejoNerProvider::from_bundle(model_dir) {
            Ok(provider) => Some(provider),
            Err(error) => {
                eprintln!("NER model error: {error}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let ner_provider = provider
        .as_ref()
        .map(|provider| provider as &dyn redactor_recognition::NerProvider);
    let engine = RedactionEngine::new(
        RegexRecognizer::default_rules().unwrap(),
        DictionaryRecognizer::new(dictionary.typed_entries()),
        ner_provider,
        policies.policies,
        consistent_batch,
    );
    let report = process_batch(&inputs, output, engine);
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
