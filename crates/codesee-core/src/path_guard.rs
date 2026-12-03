use std::path::{Component, Path, PathBuf};

use crate::error::CoreError;

/// Validates that `raw_path` exists and is a directory, returning its canonicalized path.
pub fn validate_repo_root(raw_path: &str) -> Result<PathBuf, CoreError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(CoreError::PathNotFound(raw_path.to_string()));
    }
    let path = Path::new(trimmed);
    if !path.exists() {
        return Err(CoreError::PathNotFound(trimmed.to_string()));
    }
    if !path.is_dir() {
        return Err(CoreError::NotADirectory(trimmed.to_string()));
    }
    let canonical = std::fs::canonicalize(path)?;
    Ok(canonical)
}

/// Resolves a relative path inside `repo_root`, rejecting traversal or symlink escapes.
pub fn resolve_scoped_path(repo_root: &Path, relative_path: &str) -> Result<PathBuf, CoreError> {
    let rel = Path::new(relative_path);
    if rel.is_absolute() {
        return Err(CoreError::PathOutsideScope(relative_path.to_string()));
    }
    for component in rel.components() {
        if matches!(component, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(CoreError::PathOutsideScope(relative_path.to_string()));
        }
    }

    let canonical_root = std::fs::canonicalize(repo_root)?;
    let candidate = canonical_root.join(rel);
    if candidate.exists() {
        let canonical_candidate = std::fs::canonicalize(&candidate)?;
        if !canonical_candidate.starts_with(&canonical_root) {
            return Err(CoreError::PathOutsideScope(relative_path.to_string()));
        }
        return Ok(canonical_candidate);
    }

    Ok(candidate)
}
