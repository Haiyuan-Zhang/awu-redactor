use office_engine::EngineStatus;
use redactor_core::MaskedEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Pass,
    Warning,
    Incomplete,
    Error,
}

impl From<EngineStatus> for FileStatus {
    fn from(value: EngineStatus) -> Self {
        match value {
            EngineStatus::Pass => Self::Pass,
            EngineStatus::Warning => Self::Warning,
            EngineStatus::Incomplete => Self::Incomplete,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileReport {
    pub input: String,
    pub output: String,
    pub status: FileStatus,
    pub entities: Vec<MaskedEntity>,
    pub replacement_count: usize,
    pub warnings: Vec<String>,
    pub incomplete: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct BatchReport {
    pub files: Vec<FileReport>,
}

impl BatchReport {
    pub fn status(&self) -> FileStatus {
        if self
            .files
            .iter()
            .any(|file| file.status == FileStatus::Error)
        {
            FileStatus::Error
        } else if self
            .files
            .iter()
            .any(|file| file.status == FileStatus::Incomplete)
        {
            FileStatus::Incomplete
        } else if self
            .files
            .iter()
            .any(|file| file.status == FileStatus::Warning)
        {
            FileStatus::Warning
        } else {
            FileStatus::Pass
        }
    }
}
