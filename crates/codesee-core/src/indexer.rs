use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use chrono::Utc;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::db::Database;
use crate::error::CoreError;
use crate::jobs::{CancellationToken, JobRegistry};
use crate::models::{
    DiagnosticLevel, EvidenceRecord, FileEntity, GraphEdgeRecord, GraphNodeRecord, JobStatus,
    ModuleEntity, RelationshipType, SnapshotRecord, SnapshotStatus, SupportLevel, SymbolEntity,
};
use crate::parser_ts::{
    parse_ts_js, supports_language, HeritageKind, ImportKind, ParsedFileResult, EXTRACTOR_ID,
    EXTRACTOR_VERSION,
};
use crate::path_guard::validate_repo_root;
use crate::scanner::{scan_repository, DEFAULT_MAX_FILES};

pub const ANALYSIS_VERSION: &str = "0.2.0";

pub fn index_repository(
    db: &Database,
    jobs: &JobRegistry,
    repository_id: &str,
    external_token: Option<CancellationToken>,
) -> Result<SnapshotRecord, CoreError> {
    let repo = db.open_repository(repository_id)?;
    let canonical_root = validate_repo_root(&repo.canonical_path)?;

    let (job, job_token) = jobs.create_job("index_repository", 100, "Scanning repository files");
    let token = external_token.unwrap_or(job_token);

    let result = run_index_pipeline(db, jobs, &job.id, &repo.id, &canonical_root, &repo.settings, &token);
    match &result {
        Ok(snapshot) => {
            let _ = jobs.update_progress(
                &job.id,
                JobStatus::Completed,
                100,
                100,
                &format!(
                    "Indexed {} files, {} symbols, {} edges",
                    snapshot.file_count, snapshot.symbol_count, snapshot.edge_count
                ),
            );
            let _ = db.record_diagnostic(
                DiagnosticLevel::Info,
                "indexer",
                "SNAPSHOT_PUBLISHED",
                &format!(
                    "Published snapshot {} ({} files, {} reused, {} reparsed)",
                    snapshot.id, snapshot.file_count, snapshot.reused_files, snapshot.reparsed_files
                ),
                None,
            );
        }
        Err(CoreError::Cancelled) => {
            let _ = jobs.update_progress(&job.id, JobStatus::Cancelled, 0, 100, "Indexing cancelled");
            let _ = db.record_diagnostic(
                DiagnosticLevel::Warn,
                "indexer",
                "INDEXING_CANCELLED",
                "Indexing cancelled; prior snapshot retained",
                None,
            );
        }
        Err(err) => {
            let _ = jobs.update_progress(&job.id, JobStatus::Failed, 0, 100, &err.to_string());
            let _ = db.record_diagnostic(
                DiagnosticLevel::Error,
                "indexer",
                "INDEXING_FAILED",
                &err.to_string(),
                None,
            );
        }
    }

    result
}

fn run_index_pipeline(
    db: &Database,
    jobs: &JobRegistry,
    job_id: &str,
    repository_id: &str,
    canonical_root: &Path,
    settings: &crate::models::RepositorySettings,
    token: &CancellationToken,
) -> Result<SnapshotRecord, CoreError> {
    let _ = jobs.update_progress(job_id, JobStatus::Running, 5, 100, "Scanning filesystem");
    let scan = scan_repository(canonical_root, settings, DEFAULT_MAX_FILES, token)?;

    if token.is_cancelled() {
        return Err(CoreError::Cancelled);
    }

    // Load prior snapshot parse cache for incremental invalidation.
    let prior_cache = match db.get_latest_good_snapshot(repository_id)? {
        Some(prev) => db.get_file_parse_caches(&prev.id)?,
        None => HashMap::new(),
    };

    let snapshot_id = Uuid::new_v4().to_string();
    let total_files = scan.files.len() as u64;
    let mut files = Vec::with_capacity(scan.files.len());
    let mut parsed_by_file_id: HashMap<String, ParsedFileResult> = HashMap::new();
    let mut parse_caches: HashMap<String, String> = HashMap::new();
    let mut symbols = Vec::new();
    let mut reused_files: u64 = 0;
    let mut reparsed_files: u64 = 0;
    let mut has_partial = scan.truncated_by_limit;

    // Fingerprint over sorted (relative_path, content_hash).
    let mut fp_hasher = Sha256::new();
    for (idx, sf) in scan.files.iter().enumerate() {
        if token.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        if idx % 25 == 0 {
            let pct = 10 + ((idx as u64 * 50) / total_files.max(1));
            let _ = jobs.update_progress(
                job_id,
                JobStatus::Running,
                pct,
                100,
                &format!("Parsing files ({}/{})", idx + 1, total_files),
            );
        }

        fp_hasher.update(sf.relative_path.as_bytes());
        fp_hasher.update(b":");
        fp_hasher.update(sf.content_hash.as_bytes());
        fp_hasher.update(b"\n");

        let file_id = Uuid::new_v4().to_string();

        let (parsed, was_reused) = if let Some((prev_hash, _prev_status, prev_size, prev_json)) =
            prior_cache.get(&sf.relative_path)
        {
            if prev_hash == &sf.content_hash && *prev_size == sf.size_bytes {
                if let Ok(cached) = serde_json::from_str::<ParsedFileResult>(prev_json) {
                    (cached, true)
                } else {
                    (parse_scanned_file(sf), false)
                }
            } else {
                (parse_scanned_file(sf), false)
            }
        } else {
            (parse_scanned_file(sf), false)
        };

        if was_reused {
            if supports_language(&sf.language) {
                reused_files += 1;
            }
        } else if supports_language(&sf.language) {
            reparsed_files += 1;
        }

        if parsed.parse_status == "partial" || parsed.parse_status == "error" {
            has_partial = true;
        }

        if let Ok(cache_json) = serde_json::to_string(&parsed) {
            parse_caches.insert(file_id.clone(), cache_json);
        }

        for sym in &parsed.symbols {
            symbols.push(SymbolEntity {
                id: Uuid::new_v4().to_string(),
                snapshot_id: snapshot_id.clone(),
                file_id: file_id.clone(),
                stable_key: format!("{}::{}", sf.relative_path, sym.qualified_name),
                name: sym.name.clone(),
                qualified_name: sym.qualified_name.clone(),
                kind: sym.kind.clone(),
                start_line: sym.start_line,
                start_column: sym.start_column,
                end_line: sym.end_line,
                end_column: sym.end_column,
                signature: sym.signature.clone(),
                visibility: sym.visibility.clone(),
            });
        }

        files.push(FileEntity {
            id: file_id.clone(),
            snapshot_id: snapshot_id.clone(),
            relative_path: sf.relative_path.clone(),
            language: sf.language.clone(),
            file_kind: sf.file_kind.clone(),
            content_hash: sf.content_hash.clone(),
            size_bytes: sf.size_bytes,
            mtime: sf.mtime,
            parse_status: parsed.parse_status.clone(),
        });
        parsed_by_file_id.insert(file_id, parsed);
    }

    if token.is_cancelled() {
        return Err(CoreError::Cancelled);
    }

    let _ = jobs.update_progress(job_id, JobStatus::Running, 70, 100, "Building canonical graph");

    // Build modules (by directory) and nodes.
    let mut modules_map: BTreeMap<String, ModuleEntity> = BTreeMap::new();
    let mut nodes: Vec<GraphNodeRecord> = Vec::new();
    let mut edges: Vec<GraphEdgeRecord> = Vec::new();
    let mut evidence: Vec<EvidenceRecord> = Vec::new();

    let mut module_node_by_dir: HashMap<String, String> = HashMap::new();
    let mut file_node_by_path: HashMap<String, String> = HashMap::new();
    let mut file_id_by_path: HashMap<String, String> = HashMap::new();
    let mut file_node_by_file_id: HashMap<String, String> = HashMap::new();

    for f in &files {
        let dir = parent_dir(&f.relative_path);
        modules_map.entry(dir.clone()).or_insert_with(|| {
            let name = if dir.is_empty() {
                "root".to_string()
            } else {
                dir.rsplit('/').next().unwrap_or(&dir).to_string()
            };
            ModuleEntity {
                id: Uuid::new_v4().to_string(),
                snapshot_id: snapshot_id.clone(),
                stable_key: format!("module:{}", if dir.is_empty() { "." } else { &dir }),
                name,
                module_kind: "directory".to_string(),
                root_path: if dir.is_empty() { ".".to_string() } else { dir.clone() },
                description: None,
            }
        });
    }

    let modules: Vec<ModuleEntity> = modules_map.into_values().collect();
    for m in &modules {
        let node_id = Uuid::new_v4().to_string();
        let dir_key = if m.root_path == "." { String::new() } else { m.root_path.clone() };
        module_node_by_dir.insert(dir_key, node_id.clone());
        nodes.push(GraphNodeRecord {
            id: node_id,
            snapshot_id: snapshot_id.clone(),
            entity_type: "module".to_string(),
            entity_id: m.id.clone(),
            label: m.name.clone(),
            attributes_json: Some(serde_json::json!({ "rootPath": m.root_path }).to_string()),
        });
    }

    for f in &files {
        let file_node_id = Uuid::new_v4().to_string();
        file_node_by_path.insert(f.relative_path.clone(), file_node_id.clone());
        file_id_by_path.insert(f.relative_path.clone(), f.id.clone());
        file_node_by_file_id.insert(f.id.clone(), file_node_id.clone());
        nodes.push(GraphNodeRecord {
            id: file_node_id.clone(),
            snapshot_id: snapshot_id.clone(),
            entity_type: "file".to_string(),
            entity_id: f.id.clone(),
            label: f.relative_path.clone(),
            attributes_json: Some(
                serde_json::json!({
                    "language": f.language,
                    "fileKind": f.file_kind,
                    "parseStatus": f.parse_status
                })
                .to_string(),
            ),
        });

        let dir = parent_dir(&f.relative_path);
        if let Some(mod_node_id) = module_node_by_dir.get(&dir) {
            let ev_id = Uuid::new_v4().to_string();
            evidence.push(EvidenceRecord {
                id: ev_id.clone(),
                snapshot_id: snapshot_id.clone(),
                evidence_kind: "filesystem_containment".to_string(),
                file_id: f.id.clone(),
                start_line: 1,
                end_line: 1,
                extractor_id: "scanner".to_string(),
                extractor_version: ANALYSIS_VERSION.to_string(),
                details_json: None,
            });
            edges.push(GraphEdgeRecord {
                id: Uuid::new_v4().to_string(),
                snapshot_id: snapshot_id.clone(),
                source_node_id: mod_node_id.clone(),
                target_node_id: file_node_id,
                relationship_type: RelationshipType::Contains,
                evidence_id: ev_id,
                support_level: SupportLevel::ProvenStatic,
                attributes_json: None,
            });
        }
    }

    // Symbol nodes + file->symbol contains edges + lookup maps for heritage resolution.
    let mut symbol_node_by_file_and_name: HashMap<(String, String), String> = HashMap::new();
    let mut symbol_nodes_by_name: HashMap<String, Vec<String>> = HashMap::new();

    for sym in &symbols {
        let sym_node_id = Uuid::new_v4().to_string();
        symbol_node_by_file_and_name.insert((sym.file_id.clone(), sym.name.clone()), sym_node_id.clone());
        symbol_nodes_by_name
            .entry(sym.name.clone())
            .or_default()
            .push(sym_node_id.clone());

        nodes.push(GraphNodeRecord {
            id: sym_node_id.clone(),
            snapshot_id: snapshot_id.clone(),
            entity_type: "symbol".to_string(),
            entity_id: sym.id.clone(),
            label: sym.qualified_name.clone(),
            attributes_json: Some(
                serde_json::json!({
                    "kind": sym.kind,
                    "visibility": sym.visibility
                })
                .to_string(),
            ),
        });

        if let Some(file_node_id) = file_node_by_file_id.get(&sym.file_id) {
            let ev_id = Uuid::new_v4().to_string();
            evidence.push(EvidenceRecord {
                id: ev_id.clone(),
                snapshot_id: snapshot_id.clone(),
                evidence_kind: "ast_declaration".to_string(),
                file_id: sym.file_id.clone(),
                start_line: sym.start_line,
                end_line: sym.end_line,
                extractor_id: EXTRACTOR_ID.to_string(),
                extractor_version: EXTRACTOR_VERSION.to_string(),
                details_json: None,
            });
            edges.push(GraphEdgeRecord {
                id: Uuid::new_v4().to_string(),
                snapshot_id: snapshot_id.clone(),
                source_node_id: file_node_id.clone(),
                target_node_id: sym_node_id,
                relationship_type: RelationshipType::Contains,
                evidence_id: ev_id,
                support_level: SupportLevel::ProvenStatic,
                attributes_json: None,
            });
        }
    }

    // External & unresolved target nodes (created on demand).
    let mut external_nodes: HashMap<String, String> = HashMap::new();
    let mut unresolved_nodes: HashMap<String, String> = HashMap::new();
    let known_paths: BTreeSet<String> = files.iter().map(|f| f.relative_path.clone()).collect();

    for f in &files {
        if token.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        let Some(parsed) = parsed_by_file_id.get(&f.id) else {
            continue;
        };
        let Some(src_file_node_id) = file_node_by_file_id.get(&f.id).cloned() else {
            continue;
        };

        for imp in &parsed.imports {
            if imp.is_dynamic && imp.specifier.starts_with("<dynamic:") {
                let target_id = unresolved_nodes
                    .entry(imp.specifier.clone())
                    .or_insert_with(|| {
                        let nid = Uuid::new_v4().to_string();
                        nodes.push(GraphNodeRecord {
                            id: nid.clone(),
                            snapshot_id: snapshot_id.clone(),
                            entity_type: "unresolved".to_string(),
                            entity_id: format!("unresolved:{}", imp.specifier),
                            label: imp.specifier.clone(),
                            attributes_json: None,
                        });
                        nid
                    })
                    .clone();

                let ev_id = Uuid::new_v4().to_string();
                evidence.push(EvidenceRecord {
                    id: ev_id.clone(),
                    snapshot_id: snapshot_id.clone(),
                    evidence_kind: "ast_dynamic_import".to_string(),
                    file_id: f.id.clone(),
                    start_line: imp.start_line,
                    end_line: imp.end_line,
                    extractor_id: EXTRACTOR_ID.to_string(),
                    extractor_version: EXTRACTOR_VERSION.to_string(),
                    details_json: Some(serde_json::json!({ "specifier": imp.specifier }).to_string()),
                });
                edges.push(GraphEdgeRecord {
                    id: Uuid::new_v4().to_string(),
                    snapshot_id: snapshot_id.clone(),
                    source_node_id: src_file_node_id.clone(),
                    target_node_id: target_id,
                    relationship_type: RelationshipType::DependsOn,
                    evidence_id: ev_id,
                    support_level: SupportLevel::Heuristic,
                    attributes_json: None,
                });
                continue;
            }

            if imp.specifier.starts_with("./") || imp.specifier.starts_with("../") {
                if let Some(resolved_path) = resolve_relative_ts_import(&f.relative_path, &imp.specifier, &known_paths) {
                    if let Some(target_node_id) = file_node_by_path.get(&resolved_path).cloned() {
                        let rel_type = match imp.kind {
                            ImportKind::ReExport => RelationshipType::Exports,
                            _ => RelationshipType::Imports,
                        };
                        let ev_id = Uuid::new_v4().to_string();
                        evidence.push(EvidenceRecord {
                            id: ev_id.clone(),
                            snapshot_id: snapshot_id.clone(),
                            evidence_kind: if imp.kind == ImportKind::ReExport {
                                "ast_reexport"
                            } else {
                                "ast_import"
                            }
                            .to_string(),
                            file_id: f.id.clone(),
                            start_line: imp.start_line,
                            end_line: imp.end_line,
                            extractor_id: EXTRACTOR_ID.to_string(),
                            extractor_version: EXTRACTOR_VERSION.to_string(),
                            details_json: Some(
                                serde_json::json!({
                                    "specifier": imp.specifier,
                                    "resolvedPath": resolved_path
                                })
                                .to_string(),
                            ),
                        });
                        edges.push(GraphEdgeRecord {
                            id: Uuid::new_v4().to_string(),
                            snapshot_id: snapshot_id.clone(),
                            source_node_id: src_file_node_id.clone(),
                            target_node_id,
                            relationship_type: rel_type,
                            evidence_id: ev_id,
                            support_level: SupportLevel::ResolvedStatic,
                            attributes_json: None,
                        });
                    }
                } else {
                    let target_id = unresolved_nodes
                        .entry(imp.specifier.clone())
                        .or_insert_with(|| {
                            let nid = Uuid::new_v4().to_string();
                            nodes.push(GraphNodeRecord {
                                id: nid.clone(),
                                snapshot_id: snapshot_id.clone(),
                                entity_type: "unresolved".to_string(),
                                entity_id: format!("unresolved:{}", imp.specifier),
                                label: imp.specifier.clone(),
                                attributes_json: None,
                            });
                            nid
                        })
                        .clone();
                    let ev_id = Uuid::new_v4().to_string();
                    evidence.push(EvidenceRecord {
                        id: ev_id.clone(),
                        snapshot_id: snapshot_id.clone(),
                        evidence_kind: "ast_unresolved_import".to_string(),
                        file_id: f.id.clone(),
                        start_line: imp.start_line,
                        end_line: imp.end_line,
                        extractor_id: EXTRACTOR_ID.to_string(),
                        extractor_version: EXTRACTOR_VERSION.to_string(),
                        details_json: Some(serde_json::json!({ "specifier": imp.specifier }).to_string()),
                    });
                    edges.push(GraphEdgeRecord {
                        id: Uuid::new_v4().to_string(),
                        snapshot_id: snapshot_id.clone(),
                        source_node_id: src_file_node_id.clone(),
                        target_node_id: target_id,
                        relationship_type: RelationshipType::DependsOn,
                        evidence_id: ev_id,
                        support_level: SupportLevel::Heuristic,
                        attributes_json: None,
                    });
                }
            } else {
                // External package import
                let pkg_name = normalize_package_name(&imp.specifier);
                let target_id = external_nodes
                    .entry(pkg_name.clone())
                    .or_insert_with(|| {
                        let nid = Uuid::new_v4().to_string();
                        nodes.push(GraphNodeRecord {
                            id: nid.clone(),
                            snapshot_id: snapshot_id.clone(),
                            entity_type: "external_package".to_string(),
                            entity_id: format!("pkg:{pkg_name}"),
                            label: pkg_name.clone(),
                            attributes_json: None,
                        });
                        nid
                    })
                    .clone();
                let ev_id = Uuid::new_v4().to_string();
                evidence.push(EvidenceRecord {
                    id: ev_id.clone(),
                    snapshot_id: snapshot_id.clone(),
                    evidence_kind: "ast_external_import".to_string(),
                    file_id: f.id.clone(),
                    start_line: imp.start_line,
                    end_line: imp.end_line,
                    extractor_id: EXTRACTOR_ID.to_string(),
                    extractor_version: EXTRACTOR_VERSION.to_string(),
                    details_json: Some(serde_json::json!({ "specifier": imp.specifier }).to_string()),
                });
                edges.push(GraphEdgeRecord {
                    id: Uuid::new_v4().to_string(),
                    snapshot_id: snapshot_id.clone(),
                    source_node_id: src_file_node_id.clone(),
                    target_node_id: target_id,
                    relationship_type: RelationshipType::Imports,
                    evidence_id: ev_id,
                    support_level: SupportLevel::ProvenStatic,
                    attributes_json: None,
                });
            }
        }

        // Heritage edges (extends / implements)
        for her in &parsed.heritage {
            let Some(child_node_id) = symbol_node_by_file_and_name.get(&(f.id.clone(), her.child_name.clone())).cloned() else {
                continue;
            };
            let (target_node_id, support_level) = if let Some(same_file_target) =
                symbol_node_by_file_and_name.get(&(f.id.clone(), her.parent_name.clone())).cloned()
            {
                (same_file_target, SupportLevel::ProvenStatic)
            } else if let Some(candidates) = symbol_nodes_by_name.get(&her.parent_name) {
                if candidates.len() == 1 {
                    (candidates[0].clone(), SupportLevel::ResolvedStatic)
                } else {
                    (candidates[0].clone(), SupportLevel::Heuristic)
                }
            } else {
                continue;
            };

            let ev_id = Uuid::new_v4().to_string();
            evidence.push(EvidenceRecord {
                id: ev_id.clone(),
                snapshot_id: snapshot_id.clone(),
                evidence_kind: "ast_heritage".to_string(),
                file_id: f.id.clone(),
                start_line: her.start_line,
                end_line: her.end_line,
                extractor_id: EXTRACTOR_ID.to_string(),
                extractor_version: EXTRACTOR_VERSION.to_string(),
                details_json: Some(
                    serde_json::json!({
                        "child": her.child_name,
                        "parent": her.parent_name
                    })
                    .to_string(),
                ),
            });
            edges.push(GraphEdgeRecord {
                id: Uuid::new_v4().to_string(),
                snapshot_id: snapshot_id.clone(),
                source_node_id: child_node_id,
                target_node_id,
                relationship_type: match her.kind {
                    HeritageKind::Extends => RelationshipType::Extends,
                    HeritageKind::Implements => RelationshipType::Implements,
                },
                evidence_id: ev_id,
                support_level,
                attributes_json: None,
            });
        }
    }

    validate_graph(&nodes, &edges, &evidence)?;

    let content_fingerprint = format!("{:x}", fp_hasher.finalize());
    let snapshot = SnapshotRecord {
        id: snapshot_id,
        repository_id: repository_id.to_string(),
        created_at: Utc::now().to_rfc3339(),
        analysis_version: ANALYSIS_VERSION.to_string(),
        git_ref: None,
        content_fingerprint,
        status: if has_partial {
            SnapshotStatus::Partial
        } else {
            SnapshotStatus::Complete
        },
        diagnostics_json: if scan.skipped_large_files.is_empty() && !scan.truncated_by_limit {
            None
        } else {
            Some(
                serde_json::json!({
                    "skippedLargeFiles": scan.skipped_large_files,
                    "truncatedByLimit": scan.truncated_by_limit
                })
                .to_string(),
            )
        },
        file_count: files.len() as u64,
        symbol_count: symbols.len() as u64,
        module_count: modules.len() as u64,
        node_count: nodes.len() as u64,
        edge_count: edges.len() as u64,
        reused_files,
        reparsed_files,
    };

    let _ = jobs.update_progress(job_id, JobStatus::Running, 90, 100, "Publishing snapshot");
    db.publish_snapshot(
        &snapshot,
        &modules,
        &files,
        &parse_caches,
        &symbols,
        &evidence,
        &nodes,
        &edges,
    )?;

    Ok(snapshot)
}

fn parse_scanned_file(sf: &crate::scanner::ScannedFile) -> ParsedFileResult {
    if !supports_language(&sf.language) {
        return ParsedFileResult {
            parse_status: "unsupported".to_string(),
            symbols: Vec::new(),
            imports: Vec::new(),
            heritage: Vec::new(),
        };
    }
    match std::fs::read_to_string(&sf.abs_path) {
        Ok(src) => parse_ts_js(&sf.language, &src),
        Err(_) => ParsedFileResult {
            parse_status: "error".to_string(),
            symbols: Vec::new(),
            imports: Vec::new(),
            heritage: Vec::new(),
        },
    }
}

fn parent_dir(rel_path: &str) -> String {
    match rel_path.rsplit_once('/') {
        Some((dir, _)) => dir.to_string(),
        None => String::new(),
    }
}

fn normalize_package_name(specifier: &str) -> String {
    if specifier.starts_with('@') {
        let mut parts = specifier.splitn(3, '/');
        match (parts.next(), parts.next()) {
            (Some(scope), Some(name)) => format!("{scope}/{name}"),
            _ => specifier.to_string(),
        }
    } else {
        specifier.split('/').next().unwrap_or(specifier).to_string()
    }
}

fn resolve_relative_ts_import(
    from_rel_path: &str,
    specifier: &str,
    known_paths: &BTreeSet<String>,
) -> Option<String> {
    let base_dir = parent_dir(from_rel_path);
    let mut parts: Vec<&str> = if base_dir.is_empty() {
        Vec::new()
    } else {
        base_dir.split('/').collect()
    };

    for seg in specifier.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }

    let joined = parts.join("/");
    if known_paths.contains(&joined) {
        return Some(joined);
    }

    let candidates = [
        format!("{joined}.ts"),
        format!("{joined}.tsx"),
        format!("{joined}.js"),
        format!("{joined}.jsx"),
        format!("{joined}.mts"),
        format!("{joined}.cts"),
        format!("{joined}/index.ts"),
        format!("{joined}/index.tsx"),
        format!("{joined}/index.js"),
        format!("{joined}/index.jsx"),
    ];
    for cand in candidates {
        if known_paths.contains(&cand) {
            return Some(cand);
        }
    }
    None
}

fn validate_graph(
    nodes: &[GraphNodeRecord],
    edges: &[GraphEdgeRecord],
    evidence: &[EvidenceRecord],
) -> Result<(), CoreError> {
    let node_ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let evidence_ids: HashSet<&str> = evidence.iter().map(|e| e.id.as_str()).collect();

    for edge in edges {
        if !node_ids.contains(edge.source_node_id.as_str()) {
            return Err(CoreError::IndexingFailed(format!(
                "Dangling source_node_id in edge {}",
                edge.id
            )));
        }
        if !node_ids.contains(edge.target_node_id.as_str()) {
            return Err(CoreError::IndexingFailed(format!(
                "Dangling target_node_id in edge {}",
                edge.id
            )));
        }
        if !evidence_ids.contains(edge.evidence_id.as_str()) {
            return Err(CoreError::IndexingFailed(format!(
                "Dangling evidence_id in edge {}",
                edge.id
            )));
        }
    }
    Ok(())
}
