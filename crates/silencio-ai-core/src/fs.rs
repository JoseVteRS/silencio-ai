use crate::error::{Result, SilencioError};
use camino::Utf8PathBuf;

pub fn path_to_utf8(path: &std::path::Path) -> Result<Utf8PathBuf> {
    Utf8PathBuf::from_path_buf(path.to_path_buf())
        .map_err(|_| SilencioError::State(format!("path is not valid UTF-8: {}", path.display())))
}
