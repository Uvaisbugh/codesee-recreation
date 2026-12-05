use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::process::Command;

use crate::db::Database;
use crate::error::CoreError;
use crate::jobs::CancellationToken;
use crate::models::{
    ChangedFileItem, DiagnosticLevel, FileChangeKind, FileDiffPreview, GitChangeComparison,
    GitRefItem, GitRepoStatus, ModuleChangeSummary,
};
use crate::path_guard::validate_repo_root;

pub const WORKING_TREE_REF: &str = "WORKING_TREE";

fn run_git(repo_root: &Path, args: &[&str]) -> Result<std::process::Output, CoreError> {
    #[cfg(target_os = "windows")]
    let null_hooks = "NUL";
    #[cfg(not(target_os = "windows"))]
    let null_hooks = "/dev/null";

    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(repo_root)
        .arg("-c")
        .arg(format!("core.hooksPath={null_hooks}"))
        .args(args);
    Ok(cmd.output()?)
}

pub fn validate_git_ref(raw: &str) -> Result<&str, CoreError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.contains("..")
        || trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(CoreError::GitRefNotFound(raw.to_string()));
    }
    Ok(trimmed)
}

fn verify_ref_exists(repo_root: &Path, ref_name: &str) -> Result<String, CoreError> {
    if ref_name == WORKING_TREE_REF {
        return Ok(WORKING_TREE_REF.to_string());
    }
    let validated = validate_git_ref(ref_name)?;
    let spec = format!("{validated}^{{commit}}");
    let out = run_git(repo_root, &["rev-parse", "--verify", "--quiet", &spec])?;
    if !out.status.success() {
        return Err(CoreError::GitRefNotFound(validated.to_string()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn is_git_repo(repo_root: &Path) -> bool {
    run_git(repo_root, &["rev-parse", "--is-inside-work-tree"])
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true")
        .unwrap_or(false)
}

fn is_shallow_repo(repo_root: &Path) -> bool {
    run_git(repo_root, &["rev-parse", "--is-shallow-repository"])
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true")
        .unwrap_or(false)
}

pub fn get_git_repo_status(db: &Database, repository_id: &str) -> Result<GitRepoStatus, CoreError> {
    let repo = db.open_repository(repository_id)?;
    let root = validate_repo_root(&repo.canonical_path)?;

    if !is_git_repo(&root) {
        return Ok(GitRepoStatus {
            is_git_repo: false,
            head_ref: None,
            head_oid: None,
            is_shallow: false,
            dirty_count: 0,
            refs: Vec::new(),
        });
    }

    let head_ref = run_git(&root, &["symbolic-ref", "--short", "-q", "HEAD"])
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

    let head_oid = run_git(&root, &["rev-parse", "--verify", "-q", "HEAD"])
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

    let is_shallow = is_shallow_repo(&root);

    let status_out = run_git(&root, &["status", "--porcelain=v1", "-z"])?;
    let dirty_count = status_out
        .stdout
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .count();

    let mut refs = Vec::new();
    let refs_out = run_git(
        &root,
        &[
            "for-each-ref",
            "--sort=-committerdate",
            "--format=%(refname:short)\t%(objectname:short)\t%(refname)\t%(subject)",
            "refs/heads",
            "refs/remotes",
            "refs/tags",
        ],
    )?;
    if refs_out.status.success() {
        for line in String::from_utf8_lossy(&refs_out.stdout).lines().take(50) {
            let mut parts = line.splitn(4, '\t');
            let Some(name) = parts.next() else { continue };
            let Some(oid) = parts.next() else { continue };
            let full = parts.next().unwrap_or("");
            let summary = parts.next().map(|s| s.to_string());
            let ref_kind = if full.starts_with("refs/heads/") {
                "branch"
            } else if full.starts_with("refs/remotes/") {
                "remote"
            } else if full.starts_with("refs/tags/") {
                "tag"
            } else {
                "ref"
            };
            refs.push(GitRefItem {
                name: name.to_string(),
                ref_kind: ref_kind.to_string(),
                commit_oid: oid.to_string(),
                summary,
            });
        }
    }

    // Recent commits
    let log_out = run_git(&root, &["log", "-n", "15", "--format=%h\t%s"])?;
    if log_out.status.success() {
        for line in String::from_utf8_lossy(&log_out.stdout).lines() {
            if let Some((oid, subj)) = line.split_once('\t') {
                refs.push(GitRefItem {
                    name: oid.to_string(),
                    ref_kind: "commit".to_string(),
                    commit_oid: oid.to_string(),
                    summary: Some(subj.to_string()),
                });
            }
        }
    }

    Ok(GitRepoStatus {
        is_git_repo: true,
        head_ref,
        head_oid,
        is_shallow,
        dirty_count,
        refs,
    })
}

pub fn compare_git_refs(
    db: &Database,
    repository_id: &str,
    snapshot_id: Option<&str>,
    base_ref: &str,
    target_ref: &str,
    token: Option<&CancellationToken>,
) -> Result<GitChangeComparison, CoreError> {
    if token.map(|t| t.is_cancelled()).unwrap_or(false) {
        return Err(CoreError::Cancelled);
    }

    let repo = db.open_repository(repository_id)?;
    let root = validate_repo_root(&repo.canonical_path)?;
    if !is_git_repo(&root) {
        return Err(CoreError::NotAGitRepository(repo.canonical_path));
    }

    let is_shallow = is_shallow_repo(&root);
    let base_valid = validate_git_ref(base_ref)?.to_string();
    verify_ref_exists(&root, &base_valid)?;

    let target_valid = if target_ref.trim() == WORKING_TREE_REF {
        WORKING_TREE_REF.to_string()
    } else {
        let v = validate_git_ref(target_ref)?.to_string();
        verify_ref_exists(&root, &v)?;
        v
    };

    if token.map(|t| t.is_cancelled()).unwrap_or(false) {
        return Err(CoreError::Cancelled);
    }

    // Run git diff --name-status -M -z
    let name_status_out = if target_valid == WORKING_TREE_REF {
        run_git(&root, &["diff", "--name-status", "-M", "-z", &base_valid])?
    } else {
        run_git(
            &root,
            &["diff", "--name-status", "-M", "-z", &base_valid, &target_valid],
        )?
    };
    if !name_status_out.status.success() {
        return Err(CoreError::GitRefNotFound(format!(
            "{base_valid}..{target_valid}"
        )));
    }

    // Run git diff --numstat -z for binary & line count detection
    let numstat_out = if target_valid == WORKING_TREE_REF {
        run_git(&root, &["diff", "--numstat", "-z", &base_valid])?
    } else {
        run_git(
            &root,
            &["diff", "--numstat", "-z", &base_valid, &target_valid],
        )?
    };
    let numstats = parse_numstat_z(&numstat_out.stdout);

    let mut raw_changes = parse_name_status_z(&name_status_out.stdout, &numstats);

    // Include untracked files when comparing against WORKING_TREE
    if target_valid == WORKING_TREE_REF {
        let status_out = run_git(&root, &["status", "--porcelain=v1", "-z", "-uall"])?;
        if status_out.status.success() {
            let existing: std::collections::HashSet<String> =
                raw_changes.iter().map(|c| c.relative_path.clone()).collect();
            for entry in status_out.stdout.split(|b| *b == 0) {
                if entry.len() > 3 && &entry[0..2] == b"??" {
                    let path = String::from_utf8_lossy(&entry[3..]).replace('\\', "/");
                    if !existing.contains(&path) {
                        raw_changes.push(RawChange {
                            relative_path: path,
                            old_path: None,
                            change_kind: FileChangeKind::Added,
                            is_binary: false,
                            additions: None,
                            deletions: None,
                        });
                    }
                }
            }
        }
    }

    // Map to canonical snapshot entities if snapshot_id provided
    let mut file_by_path: HashMap<String, (String, Option<String>)> = HashMap::new();
    let mut module_by_dir: HashMap<String, (String, String, String)> = HashMap::new();

    if let Some(sid) = snapshot_id {
        if let Ok(graph) = db.get_snapshot_graph(sid) {
            let node_by_entity: HashMap<&str, &str> = graph
                .nodes
                .iter()
                .map(|n| (n.entity_id.as_str(), n.id.as_str()))
                .collect();
            for m in &graph.modules {
                if let Some(&m_node) = node_by_entity.get(m.id.as_str()) {
                    let key = if m.root_path == "." {
                        String::new()
                    } else {
                        m.root_path.clone()
                    };
                    module_by_dir.insert(
                        key,
                        (m.id.clone(), m_node.to_string(), m.root_path.clone()),
                    );
                }
            }
            for f in &graph.files {
                let f_node = node_by_entity.get(f.id.as_str()).map(|s| s.to_string());
                file_by_path.insert(f.relative_path.clone(), (f.id.clone(), f_node));
            }
        }
    }

    let mut module_summaries: BTreeMap<String, ModuleChangeSummary> = BTreeMap::new();
    let mut files = Vec::with_capacity(raw_changes.len());

    for rc in raw_changes {
        let dir = rc
            .relative_path
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_default();
        let (canonical_file_id, canonical_node_id) = match file_by_path.get(&rc.relative_path) {
            Some((fid, nid)) => (Some(fid.clone()), nid.clone()),
            None => (None, None),
        };
        let (module_id, module_node_id) = match module_by_dir.get(&dir) {
            Some((mid, mnid, root_path)) => {
                let entry = module_summaries
                    .entry(mid.clone())
                    .or_insert_with(|| ModuleChangeSummary {
                        module_id: mid.clone(),
                        module_node_id: mnid.clone(),
                        root_path: root_path.clone(),
                        added: 0,
                        modified: 0,
                        deleted: 0,
                        renamed: 0,
                    });
                match rc.change_kind {
                    FileChangeKind::Added => entry.added += 1,
                    FileChangeKind::Modified => entry.modified += 1,
                    FileChangeKind::Deleted => entry.deleted += 1,
                    FileChangeKind::Renamed => entry.renamed += 1,
                }
                (Some(mid.clone()), Some(mnid.clone()))
            }
            None => (None, None),
        };

        files.push(ChangedFileItem {
            relative_path: rc.relative_path,
            old_path: rc.old_path,
            change_kind: rc.change_kind,
            is_binary: rc.is_binary,
            additions: rc.additions,
            deletions: rc.deletions,
            canonical_file_id,
            canonical_node_id,
            module_id,
            module_node_id,
        });
    }

    let _ = db.record_diagnostic(
        DiagnosticLevel::Info,
        "git",
        "GIT_COMPARE_COMPLETE",
        &format!(
            "Compared {}..{} ({} changed files, {} modules)",
            base_valid,
            target_valid,
            files.len(),
            module_summaries.len()
        ),
        None,
    );

    Ok(GitChangeComparison {
        base_ref: base_valid,
        target_ref: target_valid,
        is_shallow,
        files,
        modules: module_summaries.into_values().collect(),
    })
}

pub fn get_file_diff(
    db: &Database,
    repository_id: &str,
    base_ref: &str,
    target_ref: &str,
    relative_path: &str,
) -> Result<FileDiffPreview, CoreError> {
    let repo = db.open_repository(repository_id)?;
    let root = validate_repo_root(&repo.canonical_path)?;
    if !is_git_repo(&root) {
        return Err(CoreError::NotAGitRepository(repo.canonical_path));
    }

    // Reject path traversal
    if relative_path.starts_with('/') || relative_path.contains("..") {
        return Err(CoreError::PathOutsideScope(relative_path.to_string()));
    }

    let base_valid = validate_git_ref(base_ref)?.to_string();
    verify_ref_exists(&root, &base_valid)?;
    let target_valid = if target_ref.trim() == WORKING_TREE_REF {
        WORKING_TREE_REF.to_string()
    } else {
        let v = validate_git_ref(target_ref)?.to_string();
        verify_ref_exists(&root, &v)?;
        v
    };

    let out = if target_valid == WORKING_TREE_REF {
        run_git(&root, &["diff", "-U3", &base_valid, "--", relative_path])?
    } else {
        run_git(
            &root,
            &["diff", "-U3", &base_valid, &target_valid, "--", relative_path],
        )?
    };
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let is_binary = text.contains("Binary files ") && text.contains(" differ");

    Ok(FileDiffPreview {
        relative_path: relative_path.to_string(),
        base_ref: base_valid,
        target_ref: target_valid,
        is_binary,
        diff_text: text,
    })
}

struct RawChange {
    relative_path: String,
    old_path: Option<String>,
    change_kind: FileChangeKind,
    is_binary: bool,
    additions: Option<u64>,
    deletions: Option<u64>,
}

fn parse_numstat_z(stdout: &[u8]) -> HashMap<String, (bool, Option<u64>, Option<u64>)> {
    let mut map = HashMap::new();
    let tokens: Vec<&[u8]> = stdout.split(|b| *b == 0).collect();
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i];
        if tok.is_empty() {
            i += 1;
            continue;
        }
        let line = String::from_utf8_lossy(tok);
        let mut parts = line.splitn(3, '\t');
        let add_s = parts.next().unwrap_or("");
        let del_s = parts.next().unwrap_or("");
        let path_s = parts.next().unwrap_or("");

        let is_binary = add_s == "-" && del_s == "-";
        let additions = add_s.parse::<u64>().ok();
        let deletions = del_s.parse::<u64>().ok();

        if path_s.is_empty() && i + 2 < tokens.len() {
            // Rename format in numstat -z: "<add>\t<del>\t\0<old>\0<new>\0"
            let new_path = String::from_utf8_lossy(tokens[i + 2]).replace('\\', "/");
            map.insert(new_path, (is_binary, additions, deletions));
            i += 3;
        } else {
            map.insert(path_s.replace('\\', "/"), (is_binary, additions, deletions));
            i += 1;
        }
    }
    map
}

fn parse_name_status_z(
    stdout: &[u8],
    numstats: &HashMap<String, (bool, Option<u64>, Option<u64>)>,
) -> Vec<RawChange> {
    let mut items = Vec::new();
    let tokens: Vec<&[u8]> = stdout.split(|b| *b == 0).collect();
    let mut i = 0;
    while i < tokens.len() {
        let status_tok = tokens[i];
        if status_tok.is_empty() {
            i += 1;
            continue;
        }
        let status_str = String::from_utf8_lossy(status_tok);
        let code = status_str.chars().next().unwrap_or('M');
        if (code == 'R' || code == 'C') && i + 2 < tokens.len() {
            let old_p = String::from_utf8_lossy(tokens[i + 1]).replace('\\', "/");
            let new_p = String::from_utf8_lossy(tokens[i + 2]).replace('\\', "/");
            let (is_binary, additions, deletions) =
                numstats.get(&new_p).copied().unwrap_or((false, None, None));
            items.push(RawChange {
                relative_path: new_p,
                old_path: Some(old_p),
                change_kind: if code == 'R' {
                    FileChangeKind::Renamed
                } else {
                    FileChangeKind::Added
                },
                is_binary,
                additions,
                deletions,
            });
            i += 3;
        } else if i + 1 < tokens.len() {
            let path = String::from_utf8_lossy(tokens[i + 1]).replace('\\', "/");
            let change_kind = match code {
                'A' => FileChangeKind::Added,
                'D' => FileChangeKind::Deleted,
                _ => FileChangeKind::Modified,
            };
            let (is_binary, additions, deletions) =
                numstats.get(&path).copied().unwrap_or((false, None, None));
            items.push(RawChange {
                relative_path: path,
                old_path: None,
                change_kind,
                is_binary,
                additions,
                deletions,
            });
            i += 2;
        } else {
            break;
        }
    }
    items
}
