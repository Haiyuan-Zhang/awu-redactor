use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use redactor_config::{load_dictionary, load_policy, DictionaryConfig, PolicyConfig};
use redactor_onnx::EspejoNerProvider;
use redactor_runtime::{cli_exit_ok, load_settings, run_batch, RunSettings};

#[derive(Debug, Parser)]
#[command(
    name = "awu-redactor",
    version,
    about = "阿悟文件脱敏工具 — 完全离线的 Office 文档批量脱敏工具（CLI 与 GUI 共用同一配置文件）"
)]
struct Cli {
    /// Single JSON config file shared with the GUI (defaults to embedded config).
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    /// Local NER model directory (overrides config model_dir).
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
        /// Optional legacy policy-only JSON override.
        #[arg(long)]
        policy: Option<PathBuf>,
        /// Optional legacy dictionary-only JSON override.
        #[arg(long)]
        dictionary: Option<PathBuf>,
        /// Override config consistent_batch to true.
        #[arg(long)]
        consistent_batch: bool,
        /// Treat INCOMPLETE results as exit code 0.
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
    /// Check local-only runtime prerequisites and config.
    Doctor,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match &cli.command {
        Command::Doctor => run_doctor(&cli),
        Command::Process {
            input,
            output,
            policy,
            dictionary,
            consistent_batch,
            allow_incomplete,
        } => match build_settings(
            &cli,
            policy.as_deref(),
            dictionary.as_deref(),
            *consistent_batch,
        ) {
            Ok(settings) => run_process(input, output, &settings, *allow_incomplete),
            Err(error) => fail(&error),
        },
        Command::Scan {
            input,
            policy,
            dictionary,
            consistent_batch,
            allow_incomplete,
        } => {
            let settings = match build_settings(
                &cli,
                policy.as_deref(),
                dictionary.as_deref(),
                *consistent_batch,
            ) {
                Ok(settings) => settings,
                Err(error) => return fail(&error),
            };
            let temp = match tempfile::tempdir() {
                Ok(temp) => temp,
                Err(error) => return fail(&format!("temporary output error: {error}")),
            };
            run_process(input, temp.path(), &settings, *allow_incomplete)
        }
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::FAILURE
}

fn build_settings(
    cli: &Cli,
    policy: Option<&Path>,
    dictionary: Option<&Path>,
    consistent_batch: bool,
) -> Result<RunSettings, String> {
    let mut settings = load_settings(cli.config.as_deref(), cli.model_dir.as_deref())
        .map_err(|error| format!("config error: {error}"))?;
    if let Some(policy_path) = policy {
        let policy: PolicyConfig =
            load_policy(policy_path).map_err(|error| format!("policy error: {error}"))?;
        settings.config.policies = policy.policies;
    }
    if let Some(dictionary_path) = dictionary {
        let dictionary: DictionaryConfig = load_dictionary(dictionary_path)
            .map_err(|error| format!("dictionary error: {error}"))?;
        settings.config.dictionary = dictionary;
    }
    if consistent_batch {
        settings.config.consistent_batch = true;
    }
    Ok(settings)
}

fn run_doctor(cli: &Cli) -> ExitCode {
    println!("product=阿悟文件脱敏工具");
    println!("offline=true");
    let settings = match load_settings(cli.config.as_deref(), cli.model_dir.as_deref()) {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("config error: {error}");
            return ExitCode::FAILURE;
        }
    };
    match &settings.config_path {
        Some(path) => println!("config={}", path.display()),
        None => println!("config=embedded-default"),
    }
    println!("policies={}", settings.config.policies.len());
    println!(
        "dictionary_entries={}",
        settings.config.dictionary.entries.len()
    );
    match &settings.model_dir {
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

fn run_process(
    input: &Path,
    output: &Path,
    settings: &RunSettings,
    allow_incomplete: bool,
) -> ExitCode {
    let report = match run_batch(input, output, settings) {
        Ok(report) => report,
        Err(error) => return fail(&error),
    };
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
    if cli_exit_ok(report.status(), allow_incomplete) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
