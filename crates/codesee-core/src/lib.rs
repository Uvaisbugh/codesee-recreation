pub mod db;
pub mod error;
pub mod git_diff;
pub mod graph_query;
pub mod indexer;
pub mod jobs;
pub mod models;
pub mod parser_ts;
pub mod path_guard;
pub mod scanner;

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use crate::db::Database;
    use crate::error::CoreError;
    use crate::jobs::JobRegistry;
    use crate::models::{AppSettings, DiagnosticLevel, JobStatus, RepositoryStatus};
    use crate::path_guard::{resolve_scoped_path, validate_repo_root};

    #[test]
    fn fresh_database_migrates_to_current_version() {
        let db = Database::open_in_memory().expect("open in memory");
        assert_eq!(db.schema_version().expect("version"), 4);
    }

    #[test]
    fn repository_add_deduplicates_open_and_remove() {
        let tmp = TempDir::new().expect("tempdir");
        let db_path = tmp.path().join("state.db");
        let repo_dir = tmp.path().join("sample-repo");
        std::fs::create_dir_all(&repo_dir).expect("create repo dir");

        let db = Database::open(&db_path).expect("open db");
        let first = db
            .add_repository(repo_dir.to_str().unwrap(), Some("Sample Repo"))
            .expect("add repo");
        let second = db
            .add_repository(repo_dir.to_str().unwrap(), None)
            .expect("dedup repo");

        assert_eq!(first.id, second.id);
        assert_eq!(db.list_repositories().expect("list").len(), 1);

        let opened = db.open_repository(&first.id).expect("open");
        assert_eq!(opened.status, RepositoryStatus::Ready);

        db.remove_repository(&first.id).expect("remove");
        assert!(db.list_repositories().expect("list").is_empty());
    }

    #[test]
    fn missing_repository_on_disk_is_detected() {
        let tmp = TempDir::new().expect("tempdir");
        let repo_dir = tmp.path().join("ephemeral-repo");
        std::fs::create_dir_all(&repo_dir).expect("create repo dir");

        let db = Database::open_in_memory().expect("open db");
        let repo = db
            .add_repository(repo_dir.to_str().unwrap(), None)
            .expect("add repo");

        std::fs::remove_dir_all(&repo_dir).expect("remove dir");
        let listed = db.list_repositories().expect("list");
        assert_eq!(listed[0].status, RepositoryStatus::Missing);

        let err = db.open_repository(&repo.id).unwrap_err();
        assert!(matches!(err, CoreError::PathNotFound(_)));
    }

    #[test]
    fn path_guard_rejects_traversal_and_non_directories() {
        let tmp = TempDir::new().expect("tempdir");
        let file_path = tmp.path().join("file.txt");
        std::fs::write(&file_path, "hello").expect("write file");

        assert!(matches!(
            validate_repo_root(file_path.to_str().unwrap()),
            Err(CoreError::NotADirectory(_))
        ));

        assert!(matches!(
            resolve_scoped_path(tmp.path(), "../outside"),
            Err(CoreError::PathOutsideScope(_))
        ));
    }

    #[test]
    fn settings_and_diagnostics_persist_across_reopen() {
        let tmp = TempDir::new().expect("tempdir");
        let db_path = tmp.path().join("app.db");

        {
            let db = Database::open(&db_path).expect("open db");
            let mut settings = AppSettings::default();
            settings.theme = "dark".into();
            db.save_app_settings(&settings).expect("save settings");
            db.record_diagnostic(
                DiagnosticLevel::Info,
                "lifecycle",
                "APP_STARTED",
                "Initialized workspace",
                None,
            )
            .expect("record diagnostic");
        }

        let reopened = Database::open(&db_path).expect("reopen db");
        assert_eq!(reopened.get_app_settings().expect("get").theme, "dark");
        assert_eq!(reopened.list_diagnostics(10).expect("list").len(), 1);
    }

    #[test]
    fn job_registry_supports_progress_and_cancellation() {
        let registry = JobRegistry::default();
        let (job, token) = registry.create_job("repo_check", 10, "Starting");
        assert!(!token.is_cancelled());

        let updated = registry
            .update_progress(&job.id, JobStatus::Running, 5, 10, "Halfway")
            .expect("update");
        assert_eq!(updated.current, 5);

        let cancelled = registry.cancel_job(&job.id).expect("cancel");
        assert_eq!(cancelled.status, JobStatus::Cancelled);
        assert!(token.is_cancelled());
    }

    #[test]
    fn indexer_extracts_ts_js_graph_evidence_and_supports_incremental_and_cancellation() {
        use crate::indexer::index_repository;
        use crate::jobs::CancellationToken;
        use crate::models::{RelationshipType, SnapshotStatus, SupportLevel};

        let tmp = TempDir::new().expect("tempdir");
        let repo_dir = tmp.path().join("ts-fixture");
        std::fs::create_dir_all(repo_dir.join("src/core")).expect("mkdir src/core");
        std::fs::create_dir_all(repo_dir.join("node_modules/ignored-pkg")).expect("mkdir node_modules");

        // .gitignore & ignored file
        std::fs::write(repo_dir.join(".gitignore"), "dist/\nignored.ts\n").expect("write gitignore");
        std::fs::write(repo_dir.join("ignored.ts"), "export const secret = 1;").expect("write ignored");
        std::fs::write(
            repo_dir.join("node_modules/ignored-pkg/index.js"),
            "export const x = 1;",
        )
        .expect("write node_modules");

        // Source files with imports, re-exports, circular imports, heritage, dynamic import, and malformed file
        std::fs::write(
            repo_dir.join("src/core/base.ts"),
            "export interface Runner { run(): void; }\nexport class BaseService {}\n",
        )
        .expect("write base.ts");

        std::fs::write(
            repo_dir.join("src/core/service.ts"),
            "import { BaseService, Runner } from './base';\n\
             import { helper } from '../index';\n\
             export class AppService extends BaseService implements Runner {\n\
               run() { return helper(); }\n\
             }\n",
        )
        .expect("write service.ts");

        std::fs::write(
            repo_dir.join("src/index.ts"),
            "import React from 'react';\n\
             export { AppService } from './core/service';\n\
             export function helper() { return React; }\n\
             export async function loadPlugin(name: string) { return import(name); }\n",
        )
        .expect("write index.ts");

        std::fs::write(
            repo_dir.join("src/broken.ts"),
            "export function oops( { return 1; ",
        )
        .expect("write broken.ts");

        let db = Database::open_in_memory().expect("open db");
        let jobs = JobRegistry::default();
        let repo = db
            .add_repository(repo_dir.to_str().unwrap(), Some("TS Fixture"))
            .expect("add repo");

        // 1. Initial index
        let snap1 = index_repository(&db, &jobs, &repo.id, None).expect("index 1");
        assert_eq!(snap1.status, SnapshotStatus::Partial); // broken.ts has syntax error
        assert_eq!(snap1.file_count, 5); // .gitignore + 4 ts files (ignored.ts & node_modules excluded)
        assert_eq!(snap1.reused_files, 0);
        assert_eq!(snap1.reparsed_files, 4);

        let graph1 = db.get_snapshot_graph(&snap1.id).expect("get graph 1");
        assert!(graph1.files.iter().all(|f| !f.relative_path.contains("node_modules")));
        assert!(graph1.files.iter().all(|f| f.relative_path != "ignored.ts"));

        // Verify relationship types and support levels
        assert!(graph1.edges.iter().any(|e| {
            e.relationship_type == RelationshipType::Imports
                && e.support_level == SupportLevel::ResolvedStatic
        }));
        assert!(graph1.edges.iter().any(|e| {
            e.relationship_type == RelationshipType::Exports
                && e.support_level == SupportLevel::ResolvedStatic
        }));
        assert!(graph1.edges.iter().any(|e| {
            e.relationship_type == RelationshipType::Extends
                && e.support_level == SupportLevel::ResolvedStatic
        }));
        assert!(graph1.edges.iter().any(|e| {
            e.relationship_type == RelationshipType::Implements
                && e.support_level == SupportLevel::ResolvedStatic
        }));
        assert!(graph1.edges.iter().any(|e| {
            e.relationship_type == RelationshipType::DependsOn
                && e.support_level == SupportLevel::Heuristic
        }));
        assert!(!graph1.evidence.is_empty());

        // 2. Repeat indexing deterministically
        let snap2 = index_repository(&db, &jobs, &repo.id, None).expect("index 2");
        assert_eq!(snap2.content_fingerprint, snap1.content_fingerprint);
        assert_eq!(snap2.file_count, snap1.file_count);
        assert_eq!(snap2.symbol_count, snap1.symbol_count);
        assert_eq!(snap2.edge_count, snap1.edge_count);
        assert_eq!(snap2.reused_files, 4);
        assert_eq!(snap2.reparsed_files, 0);

        // 3. Modify one file -> incremental update reuses 3, reparses 1
        std::fs::write(
            repo_dir.join("src/core/base.ts"),
            "export interface Runner { run(): void; }\nexport class BaseService { id = 1; }\n",
        )
        .expect("modify base.ts");
        let snap3 = index_repository(&db, &jobs, &repo.id, None).expect("index 3");
        assert_ne!(snap3.content_fingerprint, snap2.content_fingerprint);
        assert_eq!(snap3.reused_files, 3);
        assert_eq!(snap3.reparsed_files, 1);

        // 4. Cancel indexing safely -> prior snapshot remains latest good
        let cancel_token = CancellationToken::default();
        cancel_token.cancel();
        let cancelled = index_repository(&db, &jobs, &repo.id, Some(cancel_token));
        assert!(matches!(cancelled, Err(CoreError::Cancelled)));
        let latest = db.get_latest_good_snapshot(&repo.id).expect("latest").unwrap();
        assert_eq!(latest.id, snap3.id);

        // 5. Simulate failure (missing repo dir) -> prior snapshot still valid
        std::fs::remove_dir_all(&repo_dir).expect("remove repo dir");
        let failed = index_repository(&db, &jobs, &repo.id, None);
        assert!(matches!(failed, Err(CoreError::PathNotFound(_))));
        let still_latest = db.get_latest_good_snapshot(&repo.id).expect("latest").unwrap();
        assert_eq!(still_latest.id, snap3.id);
    }

    #[test]
    fn map_projection_search_source_and_saved_map_staleness_work() {
        use crate::graph_query::{
            get_node_neighbors, project_repository_map, read_scoped_source, search_entities,
        };
        use crate::indexer::index_repository;
        use crate::models::{MapItemPosition, MapLayoutConfig, MapProjectionRequest};

        let tmp = TempDir::new().expect("tempdir");
        let repo_dir = tmp.path().join("map-fixture");
        std::fs::create_dir_all(repo_dir.join("src/a")).expect("mkdir a");
        std::fs::create_dir_all(repo_dir.join("src/b")).expect("mkdir b");

        std::fs::write(
            repo_dir.join("src/a/alpha.ts"),
            "export function alphaFn() { return 42; }\n",
        )
        .expect("write alpha");
        std::fs::write(
            repo_dir.join("src/b/beta.ts"),
            "import { alphaFn } from '../a/alpha';\nexport function betaFn() { return alphaFn(); }\n",
        )
        .expect("write beta");

        let db = Database::open_in_memory().expect("open db");
        let jobs = JobRegistry::default();
        let repo = db
            .add_repository(repo_dir.to_str().unwrap(), Some("Map Fixture"))
            .expect("add repo");

        let snap1 = index_repository(&db, &jobs, &repo.id, None).expect("index 1");

        // 1. Default projection shows modules without expanding every file/symbol
        let proj1 = project_repository_map(
            &db,
            &MapProjectionRequest {
                snapshot_id: snap1.id.clone(),
                expanded_module_ids: vec![],
                expanded_file_ids: vec![],
                relationship_types: None,
                support_levels: None,
                max_nodes: Some(50),
            },
        )
        .expect("project 1");
        assert!(proj1.nodes.iter().all(|n| n.entity_type == "module"));
        assert!(!proj1.edges.is_empty());

        // 2. Expanding a module reveals its files
        let mod_a = proj1.nodes.iter().find(|n| n.label == "a").expect("module a");
        let proj2 = project_repository_map(
            &db,
            &MapProjectionRequest {
                snapshot_id: snap1.id.clone(),
                expanded_module_ids: vec![mod_a.entity_id.clone()],
                expanded_file_ids: vec![],
                relationship_types: None,
                support_levels: None,
                max_nodes: Some(50),
            },
        )
        .expect("project 2");
        assert!(proj2.nodes.iter().any(|n| n.entity_type == "file" && n.label == "alpha.ts"));

        // 3. Search finds symbol and neighbor lookup works
        let hits = search_entities(&db, &snap1.id, "alphaFn", 10).expect("search");
        assert!(!hits.is_empty());
        assert_eq!(hits[0].file_path.as_deref(), Some("src/a/alpha.ts"));

        let file_beta_hits = search_entities(&db, &snap1.id, "beta.ts", 10).expect("search beta");
        let nbrs = get_node_neighbors(&db, &snap1.id, &file_beta_hits[0].node_id).expect("nbrs");
        assert!(!nbrs.is_empty());

        // 4. Scoped source reader returns line slice and blocks traversal
        let slice = read_scoped_source(&db, &repo.id, "src/b/beta.ts", Some(2), 5).expect("slice");
        assert_eq!(slice.lines.len(), 2);
        assert!(matches!(
            read_scoped_source(&db, &repo.id, "../outside.ts", Some(1), 5),
            Err(CoreError::PathOutsideScope(_))
        ));

        // 5. Save map layout, reload, then re-index to verify stale detection
        let saved = db
            .save_code_map(
                &repo.id,
                &snap1.id,
                "Architecture Overview",
                None,
                &MapLayoutConfig {
                    expanded_module_ids: vec![mod_a.entity_id.clone()],
                    expanded_file_ids: vec![],
                    viewport_x: 10.0,
                    viewport_y: 20.0,
                    viewport_zoom: 1.2,
                    relationship_types: None,
                    support_levels: None,
                },
                &[MapItemPosition {
                    entity_type: "module".to_string(),
                    entity_id: mod_a.entity_id.clone(),
                    stable_key: None,
                    position_x: 250.0,
                    position_y: 120.0,
                    collapsed: false,
                    pinned: true,
                }],
            )
            .expect("save map");
        assert!(!saved.is_stale);

        let loaded = db.load_code_map(&saved.id).expect("load map");
        assert_eq!(loaded.items.len(), 1);
        assert!(!loaded.is_stale);

        // Re-index -> new snapshot makes old map stale
        std::fs::write(
            repo_dir.join("src/a/alpha.ts"),
            "export function alphaFn() { return 99; }\n",
        )
        .expect("modify alpha");
        let _snap2 = index_repository(&db, &jobs, &repo.id, None).expect("index 2");
        let reloaded = db.load_code_map(&saved.id).expect("reload map");
        assert!(reloaded.is_stale);
    }

    #[test]
    fn custom_maps_and_tours_survive_restart_and_repair_stale_steps() {
        use crate::indexer::index_repository;
        use crate::models::{MapItemPosition, MapLayoutConfig, RelationshipType};

        let tmp = TempDir::new().expect("tempdir");
        let db_path = tmp.path().join("phase4.db");
        let repo_dir = tmp.path().join("tour-fixture");
        std::fs::create_dir_all(repo_dir.join("src")).expect("mkdir src");
        std::fs::write(repo_dir.join("src/entry.ts"), "export function main() {}\n").expect("write entry");
        std::fs::write(repo_dir.join("src/legacy.ts"), "export function oldFn() {}\n").expect("write legacy");

        let (repo_id, map_id, tour_id, step_legacy_id) = {
            let db = Database::open(&db_path).expect("open db");
            let jobs = JobRegistry::default();
            let repo = db
                .add_repository(repo_dir.to_str().unwrap(), Some("Tour Fixture"))
                .expect("add repo");
            let snap1 = index_repository(&db, &jobs, &repo.id, None).expect("index 1");

            // Custom map CRUD: save, rename, duplicate, update layout
            let saved = db
                .save_code_map(
                    &repo.id,
                    &snap1.id,
                    "Initial Map",
                    None,
                    &MapLayoutConfig {
                        expanded_module_ids: vec![],
                        expanded_file_ids: vec![],
                        viewport_x: 5.0,
                        viewport_y: 10.0,
                        viewport_zoom: 1.5,
                        relationship_types: Some(vec![RelationshipType::Imports]),
                        support_levels: None,
                    },
                    &[MapItemPosition {
                        entity_type: "file".to_string(),
                        entity_id: "f1".to_string(),
                        stable_key: Some("src/entry.ts".to_string()),
                        position_x: 100.0,
                        position_y: 200.0,
                        collapsed: false,
                        pinned: true,
                    }],
                )
                .expect("save map");
            let renamed = db.rename_code_map(&saved.id, "Core Map", Some("Updated")).expect("rename");
            assert_eq!(renamed.name, "Core Map");
            let dup = db.duplicate_code_map(&renamed.id, "Core Map Copy").expect("dup");
            assert_eq!(dup.items.len(), 1);

            // Tour CRUD: create, add 2 steps, reorder, save progress
            let tour = db.create_tour(&repo.id, "Onboarding", Some("Start here")).expect("create tour");
            let tour = db
                .add_tour_step(
                    &tour.id,
                    "file",
                    "src/legacy.ts",
                    "Legacy Step",
                    "Old entry",
                    Some("src/legacy.ts"),
                    Some(1),
                    Some(1),
                )
                .expect("add step 1");
            let tour = db
                .add_tour_step(
                    &tour.id,
                    "file",
                    "src/entry.ts",
                    "Entry Step",
                    "Main entry",
                    Some("src/entry.ts"),
                    Some(1),
                    Some(1),
                )
                .expect("add step 2");

            let legacy_id = tour.steps[0].id.clone();
            let entry_id = tour.steps[1].id.clone();
            let reordered = db
                .reorder_tour_steps(&tour.id, &[entry_id.clone(), legacy_id.clone()])
                .expect("reorder");
            assert_eq!(reordered.steps[0].id, entry_id);

            db.save_tour_progress(&tour.id, Some(&entry_id), &[entry_id.clone()])
                .expect("save progress");

            (repo.id, renamed.id, tour.id, legacy_id)
        };

        // Reopen DB from disk (simulating restart) and delete legacy.ts + re-index
        std::fs::remove_file(repo_dir.join("src/legacy.ts")).expect("delete legacy.ts");
        let reopened = Database::open(&db_path).expect("reopen db");
        let jobs = JobRegistry::default();
        let _snap2 = index_repository(&reopened, &jobs, &repo_id, None).expect("index 2");

        let loaded_map = reopened.load_code_map(&map_id).expect("load map");
        assert_eq!(loaded_map.config.relationship_types, Some(vec![RelationshipType::Imports]));

        let loaded_tour = reopened.get_tour(&tour_id).expect("get tour");
        assert!(loaded_tour.progress.is_some());
        let stale_step = loaded_tour
            .steps
            .iter()
            .find(|s| s.id == step_legacy_id)
            .expect("find legacy step");
        assert!(stale_step.is_stale);

        // Repair stale step to point to src/entry.ts
        let repaired = reopened
            .repair_tour_step(
                &tour_id,
                &step_legacy_id,
                "file",
                "src/entry.ts",
                Some("src/entry.ts"),
                Some(1),
                Some(1),
            )
            .expect("repair");
        let fixed_step = repaired
            .steps
            .iter()
            .find(|s| s.id == step_legacy_id)
            .expect("find repaired step");
        assert!(!fixed_step.is_stale);
    }

    #[test]
    fn git_change_maps_handle_branches_renames_deletes_binary_dirty_missing_ref_and_shallow() {
        use std::process::Command;

        use crate::git_diff::{compare_git_refs, get_file_diff, get_git_repo_status, WORKING_TREE_REF};
        use crate::indexer::index_repository;
        use crate::models::FileChangeKind;

        fn git(dir: &std::path::Path, args: &[&str]) {
            let out = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args)
                .output()
                .expect("run git");
            assert!(
                out.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        }

        let tmp = TempDir::new().expect("tempdir");
        let repo_dir = tmp.path().join("git-fixture");
        std::fs::create_dir_all(repo_dir.join("src")).expect("mkdir src");

        git(&tmp.path(), &["init", "git-fixture"]);
        git(&repo_dir, &["config", "user.name", "Test User"]);
        git(&repo_dir, &["config", "user.email", "test@example.com"]);
        git(&repo_dir, &["checkout", "-b", "main"]);

        std::fs::write(repo_dir.join("src/keep.ts"), "export const a = 1;\n").expect("write keep");
        std::fs::write(repo_dir.join("src/rename_me.ts"), "export const r = 1;\n\n\n").expect("write rename");
        std::fs::write(repo_dir.join("src/delete_me.ts"), "export const d = 1;\n").expect("write delete");
        git(&repo_dir, &["add", "."]);
        git(&repo_dir, &["commit", "-m", "initial"]);

        // Feature branch with modify, rename, delete, add, and binary file
        git(&repo_dir, &["checkout", "-b", "feat/changes"]);
        std::fs::write(repo_dir.join("src/keep.ts"), "export const a = 2;\n").expect("modify keep");
        std::fs::rename(
            repo_dir.join("src/rename_me.ts"),
            repo_dir.join("src/renamed.ts"),
        )
        .expect("rename");
        std::fs::remove_file(repo_dir.join("src/delete_me.ts")).expect("delete");
        std::fs::write(repo_dir.join("src/added.ts"), "export const n = 3;\n").expect("add");
        std::fs::write(repo_dir.join("asset.bin"), &[0u8, 159, 146, 150, 0, 1, 2]).expect("binary");
        git(&repo_dir, &["add", "."]);
        git(&repo_dir, &["commit", "-m", "feature changes"]);

        // Dirty working tree file
        std::fs::write(repo_dir.join("src/dirty.ts"), "export const dirty = true;\n").expect("dirty");

        let db = Database::open_in_memory().expect("open db");
        let jobs = JobRegistry::default();
        let repo = db
            .add_repository(repo_dir.to_str().unwrap(), Some("Git Fixture"))
            .expect("add repo");
        let snap = index_repository(&db, &jobs, &repo.id, None).expect("index");

        let status = get_git_repo_status(&db, &repo.id).expect("status");
        assert!(status.is_git_repo);
        assert_eq!(status.head_ref.as_deref(), Some("feat/changes"));
        assert!(!status.is_shallow);
        assert!(status.dirty_count >= 1);

        // Compare main -> feat/changes
        let cmp = compare_git_refs(&db, &repo.id, Some(&snap.id), "main", "feat/changes", None)
            .expect("compare branches");
        assert!(cmp.files.iter().any(|f| f.relative_path == "src/keep.ts" && f.change_kind == FileChangeKind::Modified && f.canonical_file_id.is_some()));
        assert!(cmp.files.iter().any(|f| f.relative_path == "src/renamed.ts" && f.change_kind == FileChangeKind::Renamed));
        assert!(cmp.files.iter().any(|f| f.relative_path == "src/delete_me.ts" && f.change_kind == FileChangeKind::Deleted));
        assert!(cmp.files.iter().any(|f| f.relative_path == "src/added.ts" && f.change_kind == FileChangeKind::Added));
        assert!(cmp.files.iter().any(|f| f.relative_path == "asset.bin" && f.is_binary));
        assert!(!cmp.modules.is_empty());

        let diff = get_file_diff(&db, &repo.id, "main", "feat/changes", "src/keep.ts").expect("diff");
        assert!(diff.diff_text.contains("+export const a = 2;"));

        let bin_diff = get_file_diff(&db, &repo.id, "main", "feat/changes", "asset.bin").expect("bin diff");
        assert!(bin_diff.is_binary);

        // Compare HEAD -> WORKING_TREE includes untracked dirty.ts
        let wt_cmp = compare_git_refs(&db, &repo.id, Some(&snap.id), "HEAD", WORKING_TREE_REF, None)
            .expect("compare working tree");
        assert!(wt_cmp.files.iter().any(|f| f.relative_path == "src/dirty.ts" && f.change_kind == FileChangeKind::Added));

        // Missing ref returns GitRefNotFound
        let missing = compare_git_refs(&db, &repo.id, None, "nonexistent-ref", "HEAD", None);
        assert!(matches!(missing, Err(CoreError::GitRefNotFound(_))));

        // Shallow clone detection (file:// clone with --depth 1)
        let shallow_dir = tmp.path().join("shallow-clone");
        let url = format!("file:///{}", repo_dir.to_string_lossy().replace('\\', "/"));
        git(&tmp.path(), &["clone", "--depth", "1", &url, shallow_dir.to_str().unwrap()]);
        let shallow_repo = db
            .add_repository(shallow_dir.to_str().unwrap(), Some("Shallow"))
            .expect("add shallow");
        let shallow_status = get_git_repo_status(&db, &shallow_repo.id).expect("shallow status");
        assert!(shallow_status.is_shallow);
    }
}
