use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileOperationKind {
    CreateDir,
    CreateFile,
    UpdateFile,
    CopyFile,
    MergeJson,
    MergeToml,
    DeleteManagedFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOperation {
    pub path: Utf8PathBuf,
    pub kind: FileOperationKind,
    pub destructive: bool,
    pub backup_required: bool,
    pub content: Option<String>,
    pub reason: String,
}

impl FileOperation {
    pub fn create_dir(path: impl Into<Utf8PathBuf>, reason: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            kind: FileOperationKind::CreateDir,
            destructive: false,
            backup_required: false,
            content: None,
            reason: reason.into(),
        }
    }

    pub fn create_file(
        path: impl Into<Utf8PathBuf>,
        content: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            kind: FileOperationKind::CreateFile,
            destructive: false,
            backup_required: false,
            content: Some(content.into()),
            reason: reason.into(),
        }
    }

    pub fn update_file(
        path: impl Into<Utf8PathBuf>,
        content: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            kind: FileOperationKind::UpdateFile,
            destructive: true,
            backup_required: true,
            content: Some(content.into()),
            reason: reason.into(),
        }
    }

    pub fn merge_json(
        path: impl Into<Utf8PathBuf>,
        content: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            kind: FileOperationKind::MergeJson,
            destructive: false,
            backup_required: true,
            content: Some(content.into()),
            reason: reason.into(),
        }
    }
}
