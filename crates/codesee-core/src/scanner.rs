use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use ignore::WalkBuilder;
use sha2::{Digest, Sha256};

use crate::error::CoreError;
use crate::jobs::CancellationToken;
use crate::models::RepositorySettings;

pub const DEFAULT_MAX_FILES: usize = 20_000;

#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub relative_path: String,
    pub abs_path: PathBuf,
    pub language: String,
    pub file_kind: String,
    pub content_hash: String,
    pub size_bytes: u64,
    pub mtime: Option<i64>,
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub files: Vec<ScannedFile>,
    pub skipped_large_files: Vec<String>,
    pub truncated_by_limit: bool,
}

pub fn detect_language_and_kind(relative_path: &str) -> (&'static str, &'static str) {
    let lower = relative_path.to_ascii_lowercase();
    let is_test = lower.contains(".test.")
        || lower.contains(".spec.")
        || lower.starts_with("tests/")
        || lower.contains("/tests/")
        || lower.contains("/__tests__/");

    let lang = if lower.ends_with(".tsx") {
        "tsx"
    } else if lower.ends_with(".ts") || lower.ends_with(".mts") || lower.ends_with(".cts") {
        "typescript"
    } else if lower.ends_with(".jsx") {
        "jsx"
    } else if lower.ends_with(".js") || lower.ends_with(".mjs") || lower.ends_with(".cjs") {
        "javascript"
    } else if lower.ends_with(".json") {
        "json"
    } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
        "markdown"
    } else {
        "unknown"
    };

    let kind = if is_test {
        "test"
    } else if matches!(lang, "typescript" | "tsx" | "javascript" | "jsx") {
        "source"
    } else if lang == "json" {
        "config"
    } else if lang == "markdown" {
        "docs"
    } else {
        "other"
    };

    (lang, kind)
}

fn is_excluded(rel_path: &str, exclude_patterns: &[String]) -> bool {
    let parts: Vec<&str> = rel_path.split('/').collect();
    for pat in exclude_patterns {
        let trimmed = pat.trim().trim_matches('/');
        if trimmed.is_empty() {
            continue;
        }
        if parts.iter().any(|p| *p == trimmed) || rel_path == trimmed {
            return true;
        }
    }
    false
}

pub fn scan_repository(
    canonical_root: &Path,
    settings: &RepositorySettings,
    max_files: usize,
    token: &CancellationToken,
) -> Result<ScanResult, CoreError> {
    let mut result = ScanResult::default();

    let walker = WalkBuilder::new(canonical_root)
        .hidden(false)
        .require_git(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .follow_links(settings.follow_symlinks)
        .build();

    for entry_res in walker {
        if token.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        // Enforce symlink containment if follow_symlinks is enabled.
        if settings.follow_symlinks {
            if let Ok(resolved) = std::fs::canonicalize(path) {
                if !resolved.starts_with(canonical_root) {
                    continue;
                }
            } else {
                continue;
            }
        }

        let rel = match path.strip_prefix(canonical_root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };
        if rel.is_empty() || is_excluded(&rel, &settings.exclude_patterns) {
            continue;
        }

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let size_bytes = meta.len();
        if size_bytes > settings.max_file_size_bytes {
            result.skipped_large_files.push(rel);
            continue;
        }

        if result.files.len() >= max_files {
            result.truncated_by_limit = true;
            break;
        }

        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let content_hash = format!("{:x}", hasher.finalize());

        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);

        let (language, file_kind) = detect_language_and_kind(&rel);

        result.files.push(ScannedFile {
            relative_path: rel,
            abs_path: path.to_path_buf(),
            language: language.to_string(),
            file_kind: file_kind.to_string(),
            content_hash,
            size_bytes,
            mtime,
        });
    }

    result
        .files
        .sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    Ok(result)
}
