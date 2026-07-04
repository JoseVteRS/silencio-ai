use camino::{Utf8Path, Utf8PathBuf};
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SilencioError {
    #[error("unsupported agent: {0}")]
    UnsupportedAgent(String),

    #[error("unsupported component: {0}")]
    UnsupportedComponent(String),

    #[error("invalid skill frontmatter in {path}")]
    InvalidSkillFrontmatter { path: Utf8PathBuf },

    #[error("refusing to overwrite unmanaged file: {path}")]
    RefusingToOverwrite { path: Utf8PathBuf },

    #[error("io error at {path}")]
    Io {
        path: Utf8PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("parse error at {path}: {message}")]
    Parse { path: Utf8PathBuf, message: String },

    #[error("state error: {0}")]
    State(String),

    #[error("doctor found errors")]
    DoctorFailed,
}

pub type Result<T> = std::result::Result<T, SilencioError>;

pub fn io_err(path: impl AsRef<Utf8Path>, source: io::Error) -> SilencioError {
    SilencioError::Io {
        path: path.as_ref().to_path_buf(),
        source,
    }
}
