use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// File-system operations exposed to the frontend / tools.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileSystemAction {
    ListDirectory(PathBuf),
    ReadFile(PathBuf),
    GetHomeDir,
}

#[derive(Debug, thiserror::Error)]
pub enum FileSystemError {
    #[error("Path not found: {0}")]
    NotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("IO error: {0}")]
    IoError(String),
}

/// Returns the user's home directory.
pub fn home_dir() -> Result<PathBuf, FileSystemError> {
    dirs::data_dir()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(PathBuf::from)
        })
        .ok_or_else(|| FileSystemError::NotFound("HOME directory not found".into()))
}

/// TODO: Implement directory listing with filtering and pagination.
pub fn list_directory(_path: PathBuf) -> Result<Vec<String>, FileSystemError> {
    Err(FileSystemError::NotFound("Not implemented yet".into()))
}
