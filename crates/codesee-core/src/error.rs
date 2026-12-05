use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Repository path does not exist: {0}")]
    PathNotFound(String),

    #[error("Repository path is not a directory: {0}")]
    NotADirectory(String),

    #[error("Path escapes repository boundary: {0}")]
    PathOutsideScope(String),

    #[error("Repository not found: {0}")]
    RepositoryNotFound(String),

    #[error("Job not found: {0}")]
    JobNotFound(String),

    #[error("Snapshot not found: {0}")]
    SnapshotNotFound(String),

    #[error("Operation cancelled by user")]
    Cancelled,

    #[error("Indexing failed: {0}")]
    IndexingFailed(String),

    #[error("Not a Git repository: {0}")]
    NotAGitRepository(String),

    #[error("Git reference not found or invalid: {0}")]
    GitRefNotFound(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl From<&CoreError> for ApiError {
    fn from(err: &CoreError) -> Self {
        let code = match err {
            CoreError::PathNotFound(_) => "PATH_NOT_FOUND",
            CoreError::NotADirectory(_) => "NOT_A_DIRECTORY",
            CoreError::PathOutsideScope(_) => "PATH_OUTSIDE_SCOPE",
            CoreError::RepositoryNotFound(_) => "REPOSITORY_NOT_FOUND",
            CoreError::JobNotFound(_) => "JOB_NOT_FOUND",
            CoreError::SnapshotNotFound(_) => "SNAPSHOT_NOT_FOUND",
            CoreError::Cancelled => "CANCELLED",
            CoreError::IndexingFailed(_) => "INDEXING_FAILED",
            CoreError::NotAGitRepository(_) => "NOT_A_GIT_REPOSITORY",
            CoreError::GitRefNotFound(_) => "GIT_REF_NOT_FOUND",
            CoreError::Database(_) => "DATABASE_ERROR",
            CoreError::Serialization(_) => "SERIALIZATION_ERROR",
            CoreError::Io(_) => "IO_ERROR",
        };
        Self {
            code: code.to_string(),
            message: err.to_string(),
        }
    }
}
