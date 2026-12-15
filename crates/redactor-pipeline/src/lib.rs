//! Shared M3 redaction pipeline used by future CLI and GUI frontends.

mod engine;
mod process;
mod report;

pub use engine::{RedactionEngine, ScanResult};
pub use process::{process_batch, process_docx, process_path, process_pptx, process_xlsx};
pub use report::{BatchReport, FileReport, FileStatus};
