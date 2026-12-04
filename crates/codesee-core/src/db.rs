use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::error::CoreError;
use crate::models::{
    AppSettings, CodeMapRecord, DiagnosticEntry, DiagnosticLevel, EvidenceRecord, FileEntity,
    GraphEdgeRecord, GraphNodeRecord, MapItemPosition, MapLayoutConfig, ModuleEntity,
    RelationshipType, RepositoryRecord, RepositorySettings, RepositoryStatus, SnapshotGraph,
    SnapshotRecord, SnapshotStatus, SupportLevel, SymbolEntity, TourProgressRecord, TourRecord,
    TourStepRecord,
};
use crate::path_guard::validate_repo_root;

const CURRENT_SCHEMA_VERSION: i64 = 4;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.configure_and_migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn = Connection::open_in_memory()?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.configure_and_migrate()?;
        Ok(db)
    }

    fn configure_and_migrate(&self) -> Result<(), CoreError> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS schema_migrations (
                 version INTEGER PRIMARY KEY,
                 applied_at TEXT NOT NULL
             );",
        )?;

        let applied_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if applied_version < CURRENT_SCHEMA_VERSION {
            let tx = conn.transaction()?;
            if applied_version < 1 {
                tx.execute_batch(
                    "CREATE TABLE IF NOT EXISTS repositories (
                        id TEXT PRIMARY KEY,
                        canonical_path TEXT NOT NULL UNIQUE,
                        display_name TEXT NOT NULL,
                        created_at TEXT NOT NULL,
                        last_opened_at TEXT NOT NULL,
                        settings_json TEXT NOT NULL,
                        status TEXT NOT NULL DEFAULT 'ready'
                    );
                    CREATE INDEX IF NOT EXISTS idx_repositories_last_opened
                        ON repositories(last_opened_at DESC);

                    CREATE TABLE IF NOT EXISTS app_settings (
                        id INTEGER PRIMARY KEY CHECK (id = 1),
                        settings_json TEXT NOT NULL,
                        updated_at TEXT NOT NULL
                    );

                    CREATE TABLE IF NOT EXISTS diagnostics (
                        id TEXT PRIMARY KEY,
                        timestamp TEXT NOT NULL,
                        level TEXT NOT NULL,
                        subsystem TEXT NOT NULL,
                        code TEXT NOT NULL,
                        message TEXT NOT NULL,
                        context_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_diagnostics_timestamp
                        ON diagnostics(timestamp DESC);",
                )?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![1, Utc::now().to_rfc3339()],
                )?;
            }
            if applied_version < 2 {
                tx.execute_batch(
                    "CREATE TABLE IF NOT EXISTS snapshots (
                        id TEXT PRIMARY KEY,
                        repository_id TEXT NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
                        created_at TEXT NOT NULL,
                        analysis_version TEXT NOT NULL,
                        git_ref TEXT,
                        content_fingerprint TEXT NOT NULL,
                        status TEXT NOT NULL,
                        diagnostics_json TEXT,
                        file_count INTEGER NOT NULL DEFAULT 0,
                        symbol_count INTEGER NOT NULL DEFAULT 0,
                        module_count INTEGER NOT NULL DEFAULT 0,
                        node_count INTEGER NOT NULL DEFAULT 0,
                        edge_count INTEGER NOT NULL DEFAULT 0,
                        reused_files INTEGER NOT NULL DEFAULT 0,
                        reparsed_files INTEGER NOT NULL DEFAULT 0
                    );
                    CREATE INDEX IF NOT EXISTS idx_snapshots_repo_created
                        ON snapshots(repository_id, created_at DESC);

                    CREATE TABLE IF NOT EXISTS files (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        relative_path TEXT NOT NULL,
                        language TEXT NOT NULL,
                        file_kind TEXT NOT NULL,
                        content_hash TEXT NOT NULL,
                        size_bytes INTEGER NOT NULL,
                        mtime INTEGER,
                        parse_status TEXT NOT NULL,
                        parse_cache_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_files_snapshot_path
                        ON files(snapshot_id, relative_path);

                    CREATE TABLE IF NOT EXISTS symbols (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
                        stable_key TEXT NOT NULL,
                        name TEXT NOT NULL,
                        qualified_name TEXT NOT NULL,
                        kind TEXT NOT NULL,
                        start_line INTEGER NOT NULL,
                        start_column INTEGER NOT NULL,
                        end_line INTEGER NOT NULL,
                        end_column INTEGER NOT NULL,
                        signature TEXT,
                        visibility TEXT NOT NULL
                    );
                    CREATE INDEX IF NOT EXISTS idx_symbols_snapshot_file
                        ON symbols(snapshot_id, file_id);
                    CREATE INDEX IF NOT EXISTS idx_symbols_stable_key
                        ON symbols(snapshot_id, stable_key);

                    CREATE TABLE IF NOT EXISTS modules (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        stable_key TEXT NOT NULL,
                        name TEXT NOT NULL,
                        module_kind TEXT NOT NULL,
                        root_path TEXT NOT NULL,
                        description TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_modules_snapshot
                        ON modules(snapshot_id);

                    CREATE TABLE IF NOT EXISTS evidence (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        evidence_kind TEXT NOT NULL,
                        file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
                        start_line INTEGER NOT NULL,
                        end_line INTEGER NOT NULL,
                        extractor_id TEXT NOT NULL,
                        extractor_version TEXT NOT NULL,
                        details_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_evidence_snapshot
                        ON evidence(snapshot_id);

                    CREATE TABLE IF NOT EXISTS graph_nodes (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        entity_type TEXT NOT NULL,
                        entity_id TEXT NOT NULL,
                        label TEXT NOT NULL,
                        attributes_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_graph_nodes_snapshot
                        ON graph_nodes(snapshot_id);

                    CREATE TABLE IF NOT EXISTS graph_edges (
                        id TEXT PRIMARY KEY,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        source_node_id TEXT NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
                        target_node_id TEXT NOT NULL REFERENCES graph_nodes(id) ON DELETE CASCADE,
                        relationship_type TEXT NOT NULL,
                        evidence_id TEXT NOT NULL REFERENCES evidence(id) ON DELETE CASCADE,
                        support_level TEXT NOT NULL,
                        attributes_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_graph_edges_snapshot_src
                        ON graph_edges(snapshot_id, source_node_id);
                    CREATE INDEX IF NOT EXISTS idx_graph_edges_snapshot_tgt
                        ON graph_edges(snapshot_id, target_node_id);",
                )?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![2, Utc::now().to_rfc3339()],
                )?;
            }
            if applied_version < 3 {
                tx.execute_batch(
                    "CREATE TABLE IF NOT EXISTS code_maps (
                        id TEXT PRIMARY KEY,
                        repository_id TEXT NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
                        name TEXT NOT NULL,
                        description TEXT,
                        created_at TEXT NOT NULL,
                        updated_at TEXT NOT NULL,
                        snapshot_id TEXT NOT NULL REFERENCES snapshots(id) ON DELETE CASCADE,
                        map_config_json TEXT NOT NULL
                    );
                    CREATE INDEX IF NOT EXISTS idx_code_maps_repo
                        ON code_maps(repository_id, updated_at DESC);

                    CREATE TABLE IF NOT EXISTS map_items (
                        id TEXT PRIMARY KEY,
                        map_id TEXT NOT NULL REFERENCES code_maps(id) ON DELETE CASCADE,
                        entity_type TEXT NOT NULL,
                        entity_id TEXT NOT NULL,
                        position_x REAL NOT NULL,
                        position_y REAL NOT NULL,
                        collapsed INTEGER NOT NULL DEFAULT 0,
                        pinned INTEGER NOT NULL DEFAULT 0
                    );
                    CREATE INDEX IF NOT EXISTS idx_map_items_map
                        ON map_items(map_id);",
                )?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![3, Utc::now().to_rfc3339()],
                )?;
            }
            if applied_version < 4 {
                tx.execute_batch(
                    "ALTER TABLE map_items ADD COLUMN stable_key TEXT;

                    CREATE TABLE IF NOT EXISTS tours (
                        id TEXT PRIMARY KEY,
                        repository_id TEXT NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
                        name TEXT NOT NULL,
                        description TEXT,
                        created_at TEXT NOT NULL,
                        updated_at TEXT NOT NULL
                    );
                    CREATE INDEX IF NOT EXISTS idx_tours_repo
                        ON tours(repository_id, updated_at DESC);

                    CREATE TABLE IF NOT EXISTS tour_steps (
                        id TEXT PRIMARY KEY,
                        tour_id TEXT NOT NULL REFERENCES tours(id) ON DELETE CASCADE,
                        position INTEGER NOT NULL,
                        entity_type TEXT NOT NULL,
                        entity_stable_key TEXT NOT NULL,
                        title TEXT NOT NULL,
                        content_markdown TEXT NOT NULL,
                        source_reference_json TEXT
                    );
                    CREATE INDEX IF NOT EXISTS idx_tour_steps_tour
                        ON tour_steps(tour_id, position ASC);

                    CREATE TABLE IF NOT EXISTS tour_progress (
                        tour_id TEXT PRIMARY KEY REFERENCES tours(id) ON DELETE CASCADE,
                        last_step_id TEXT,
                        completed_steps_json TEXT NOT NULL,
                        updated_at TEXT NOT NULL
                    );",
                )?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![4, Utc::now().to_rfc3339()],
                )?;
            }
            tx.commit()?;
        }

        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let version = conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )?;
        Ok(version)
    }

    pub fn add_repository(
        &self,
        raw_path: &str,
        display_name: Option<&str>,
    ) -> Result<RepositoryRecord, CoreError> {
        let canonical = validate_repo_root(raw_path)?;
        let canonical_str = canonical.to_string_lossy().to_string();
        let now = Utc::now().to_rfc3339();

        let conn = self.conn.lock().expect("db mutex poisoned");
        if let Some(existing) = conn
            .query_row(
                "SELECT id, canonical_path, display_name, created_at, last_opened_at, settings_json, status
                 FROM repositories WHERE canonical_path = ?1",
                params![canonical_str],
                row_to_repository,
            )
            .optional()?
        {
            conn.execute(
                "UPDATE repositories SET last_opened_at = ?1, status = 'ready' WHERE id = ?2",
                params![now, existing.id],
            )?;
            let mut updated = existing;
            updated.last_opened_at = now;
            updated.status = RepositoryStatus::Ready;
            return Ok(updated);
        }

        let fallback_name = canonical
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| canonical_str.clone());
        let name = display_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or(fallback_name);

        let settings = RepositorySettings::default();
        let settings_json = serde_json::to_string(&settings)?;
        let id = Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO repositories (id, canonical_path, display_name, created_at, last_opened_at, settings_json, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                canonical_str,
                name,
                now,
                now,
                settings_json,
                RepositoryStatus::Ready.as_str()
            ],
        )?;

        Ok(RepositoryRecord {
            id,
            canonical_path: canonical_str,
            display_name: name,
            created_at: now.clone(),
            last_opened_at: now,
            settings,
            status: RepositoryStatus::Ready,
        })
    }

    pub fn list_repositories(&self) -> Result<Vec<RepositoryRecord>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, canonical_path, display_name, created_at, last_opened_at, settings_json, status
             FROM repositories ORDER BY last_opened_at DESC",
        )?;
        let rows = stmt.query_map([], row_to_repository)?;
        let mut items = Vec::new();
        for row in rows {
            let mut repo = row?;
            if !Path::new(&repo.canonical_path).is_dir() {
                repo.status = RepositoryStatus::Missing;
            }
            items.push(repo);
        }
        Ok(items)
    }

    pub fn open_repository(&self, id: &str) -> Result<RepositoryRecord, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut repo = conn
            .query_row(
                "SELECT id, canonical_path, display_name, created_at, last_opened_at, settings_json, status
                 FROM repositories WHERE id = ?1",
                params![id],
                row_to_repository,
            )
            .optional()?
            .ok_or_else(|| CoreError::RepositoryNotFound(id.to_string()))?;

        if validate_repo_root(&repo.canonical_path).is_err() {
            conn.execute(
                "UPDATE repositories SET status = 'missing' WHERE id = ?1",
                params![id],
            )?;
            return Err(CoreError::PathNotFound(repo.canonical_path));
        }

        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE repositories SET last_opened_at = ?1, status = 'ready' WHERE id = ?2",
            params![now, id],
        )?;
        repo.last_opened_at = now;
        repo.status = RepositoryStatus::Ready;
        Ok(repo)
    }

    pub fn remove_repository(&self, id: &str) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let affected = conn.execute("DELETE FROM repositories WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(CoreError::RepositoryNotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn get_app_settings(&self) -> Result<AppSettings, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let raw: Option<String> = conn
            .query_row(
                "SELECT settings_json FROM app_settings WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_app_settings(&self, settings: &AppSettings) -> Result<AppSettings, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let json = serde_json::to_string(settings)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO app_settings (id, settings_json, updated_at)
             VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET settings_json = excluded.settings_json, updated_at = excluded.updated_at",
            params![json, now],
        )?;
        Ok(settings.clone())
    }

    pub fn record_diagnostic(
        &self,
        level: DiagnosticLevel,
        subsystem: &str,
        code: &str,
        message: &str,
        context_json: Option<String>,
    ) -> Result<DiagnosticEntry, CoreError> {
        let entry = DiagnosticEntry {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            level,
            subsystem: subsystem.to_string(),
            code: code.to_string(),
            message: message.to_string(),
            context_json,
        };
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO diagnostics (id, timestamp, level, subsystem, code, message, context_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                entry.id,
                entry.timestamp,
                entry.level.as_str(),
                entry.subsystem,
                entry.code,
                entry.message,
                entry.context_json
            ],
        )?;
        Ok(entry)
    }

    pub fn list_diagnostics(&self, limit: usize) -> Result<Vec<DiagnosticEntry>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, level, subsystem, code, message, context_json
             FROM diagnostics ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let level_str: String = row.get(2)?;
            Ok(DiagnosticEntry {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                level: DiagnosticLevel::from_db(&level_str),
                subsystem: row.get(3)?,
                code: row.get(4)?,
                message: row.get(5)?,
                context_json: row.get(6)?,
            })
        })?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    /// Publishes a complete/partial snapshot and its graph entities in a single transaction.
    pub fn publish_snapshot(
        &self,
        snapshot: &SnapshotRecord,
        modules: &[ModuleEntity],
        files: &[FileEntity],
        parse_caches: &std::collections::HashMap<String, String>,
        symbols: &[SymbolEntity],
        evidence: &[EvidenceRecord],
        nodes: &[GraphNodeRecord],
        edges: &[GraphEdgeRecord],
    ) -> Result<(), CoreError> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT INTO snapshots (
                id, repository_id, created_at, analysis_version, git_ref,
                content_fingerprint, status, diagnostics_json,
                file_count, symbol_count, module_count, node_count, edge_count,
                reused_files, reparsed_files
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                snapshot.id,
                snapshot.repository_id,
                snapshot.created_at,
                snapshot.analysis_version,
                snapshot.git_ref,
                snapshot.content_fingerprint,
                snapshot.status.as_str(),
                snapshot.diagnostics_json,
                snapshot.file_count as i64,
                snapshot.symbol_count as i64,
                snapshot.module_count as i64,
                snapshot.node_count as i64,
                snapshot.edge_count as i64,
                snapshot.reused_files as i64,
                snapshot.reparsed_files as i64,
            ],
        )?;

        {
            let mut stmt = tx.prepare(
                "INSERT INTO modules (id, snapshot_id, stable_key, name, module_kind, root_path, description)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for m in modules {
                stmt.execute(params![
                    m.id,
                    m.snapshot_id,
                    m.stable_key,
                    m.name,
                    m.module_kind,
                    m.root_path,
                    m.description
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO files (id, snapshot_id, relative_path, language, file_kind, content_hash, size_bytes, mtime, parse_status, parse_cache_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for f in files {
                let cache = parse_caches.get(&f.id).map(String::as_str);
                stmt.execute(params![
                    f.id,
                    f.snapshot_id,
                    f.relative_path,
                    f.language,
                    f.file_kind,
                    f.content_hash,
                    f.size_bytes as i64,
                    f.mtime,
                    f.parse_status,
                    cache
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO symbols (id, snapshot_id, file_id, stable_key, name, qualified_name, kind, start_line, start_column, end_line, end_column, signature, visibility)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            )?;
            for s in symbols {
                stmt.execute(params![
                    s.id,
                    s.snapshot_id,
                    s.file_id,
                    s.stable_key,
                    s.name,
                    s.qualified_name,
                    s.kind,
                    s.start_line as i64,
                    s.start_column as i64,
                    s.end_line as i64,
                    s.end_column as i64,
                    s.signature,
                    s.visibility
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO evidence (id, snapshot_id, evidence_kind, file_id, start_line, end_line, extractor_id, extractor_version, details_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for e in evidence {
                stmt.execute(params![
                    e.id,
                    e.snapshot_id,
                    e.evidence_kind,
                    e.file_id,
                    e.start_line as i64,
                    e.end_line as i64,
                    e.extractor_id,
                    e.extractor_version,
                    e.details_json
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO graph_nodes (id, snapshot_id, entity_type, entity_id, label, attributes_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for n in nodes {
                stmt.execute(params![
                    n.id,
                    n.snapshot_id,
                    n.entity_type,
                    n.entity_id,
                    n.label,
                    n.attributes_json
                ])?;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT INTO graph_edges (id, snapshot_id, source_node_id, target_node_id, relationship_type, evidence_id, support_level, attributes_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for edge in edges {
                stmt.execute(params![
                    edge.id,
                    edge.snapshot_id,
                    edge.source_node_id,
                    edge.target_node_id,
                    edge.relationship_type.as_str(),
                    edge.evidence_id,
                    edge.support_level.as_str(),
                    edge.attributes_json
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub fn get_latest_good_snapshot(&self, repository_id: &str) -> Result<Option<SnapshotRecord>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let snap = conn
            .query_row(
                "SELECT id, repository_id, created_at, analysis_version, git_ref, content_fingerprint,
                        status, diagnostics_json, file_count, symbol_count, module_count, node_count, edge_count,
                        reused_files, reparsed_files
                 FROM snapshots
                 WHERE repository_id = ?1 AND status IN ('complete', 'partial')
                 ORDER BY created_at DESC LIMIT 1",
                params![repository_id],
                row_to_snapshot,
            )
            .optional()?;
        Ok(snap)
    }

    pub fn list_snapshots(&self, repository_id: &str, limit: usize) -> Result<Vec<SnapshotRecord>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, repository_id, created_at, analysis_version, git_ref, content_fingerprint,
                    status, diagnostics_json, file_count, symbol_count, module_count, node_count, edge_count,
                    reused_files, reparsed_files
             FROM snapshots WHERE repository_id = ?1 ORDER BY created_at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![repository_id, limit as i64], row_to_snapshot)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn get_snapshot_graph(&self, snapshot_id: &str) -> Result<SnapshotGraph, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let snapshot = conn
            .query_row(
                "SELECT id, repository_id, created_at, analysis_version, git_ref, content_fingerprint,
                        status, diagnostics_json, file_count, symbol_count, module_count, node_count, edge_count,
                        reused_files, reparsed_files
                 FROM snapshots WHERE id = ?1",
                params![snapshot_id],
                row_to_snapshot,
            )
            .optional()?
            .ok_or_else(|| CoreError::SnapshotNotFound(snapshot_id.to_string()))?;

        let mut modules = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, snapshot_id, stable_key, name, module_kind, root_path, description
                 FROM modules WHERE snapshot_id = ?1 ORDER BY root_path ASC",
            )?;
            let rows = stmt.query_map(params![snapshot_id], |row| {
                Ok(ModuleEntity {
                    id: row.get(0)?,
                    snapshot_id: row.get(1)?,
                    stable_key: row.get(2)?,
                    name: row.get(3)?,
                    module_kind: row.get(4)?,
                    root_path: row.get(5)?,
                    description: row.get(6)?,
                })
            })?;
            for r in rows {
                modules.push(r?);
            }
        }

        let mut files = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, snapshot_id, relative_path, language, file_kind, content_hash, size_bytes, mtime, parse_status
                 FROM files WHERE snapshot_id = ?1 ORDER BY relative_path ASC",
            )?;
            let rows = stmt.query_map(params![snapshot_id], |row| {
                Ok(FileEntity {
                    id: row.get(0)?,
                    snapshot_id: row.get(1)?,
                    relative_path: row.get(2)?,
                    language: row.get(3)?,
                    file_kind: row.get(4)?,
                    content_hash: row.get(5)?,
                    size_bytes: row.get::<_, i64>(6)? as u64,
                    mtime: row.get(7)?,
                    parse_status: row.get(8)?,
                })
            })?;
            for r in rows {
                files.push(r?);
            }
        }

        let mut nodes = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, snapshot_id, entity_type, entity_id, label, attributes_json
                 FROM graph_nodes WHERE snapshot_id = ?1 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map(params![snapshot_id], |row| {
                Ok(GraphNodeRecord {
                    id: row.get(0)?,
                    snapshot_id: row.get(1)?,
                    entity_type: row.get(2)?,
                    entity_id: row.get(3)?,
                    label: row.get(4)?,
                    attributes_json: row.get(5)?,
                })
            })?;
            for r in rows {
                nodes.push(r?);
            }
        }

        let mut evidence = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, snapshot_id, evidence_kind, file_id, start_line, end_line, extractor_id, extractor_version, details_json
                 FROM evidence WHERE snapshot_id = ?1",
            )?;
            let rows = stmt.query_map(params![snapshot_id], |row| {
                Ok(EvidenceRecord {
                    id: row.get(0)?,
                    snapshot_id: row.get(1)?,
                    evidence_kind: row.get(2)?,
                    file_id: row.get(3)?,
                    start_line: row.get::<_, i64>(4)? as u32,
                    end_line: row.get::<_, i64>(5)? as u32,
                    extractor_id: row.get(6)?,
                    extractor_version: row.get(7)?,
                    details_json: row.get(8)?,
                })
            })?;
            for r in rows {
                evidence.push(r?);
            }
        }

        let mut edges = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT id, snapshot_id, source_node_id, target_node_id, relationship_type, evidence_id, support_level, attributes_json
                 FROM graph_edges WHERE snapshot_id = ?1 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map(params![snapshot_id], |row| {
                let rel_str: String = row.get(4)?;
                let sup_str: String = row.get(6)?;
                Ok(GraphEdgeRecord {
                    id: row.get(0)?,
                    snapshot_id: row.get(1)?,
                    source_node_id: row.get(2)?,
                    target_node_id: row.get(3)?,
                    relationship_type: RelationshipType::from_db(&rel_str),
                    evidence_id: row.get(5)?,
                    support_level: SupportLevel::from_db(&sup_str),
                    attributes_json: row.get(7)?,
                })
            })?;
            for r in rows {
                edges.push(r?);
            }
        }

        Ok(SnapshotGraph {
            snapshot,
            modules,
            files,
            nodes,
            edges,
            evidence,
        })
    }

    pub fn get_file_symbols(&self, snapshot_id: &str, file_id: &str) -> Result<Vec<SymbolEntity>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, snapshot_id, file_id, stable_key, name, qualified_name, kind,
                    start_line, start_column, end_line, end_column, signature, visibility
             FROM symbols WHERE snapshot_id = ?1 AND file_id = ?2 ORDER BY start_line ASC, start_column ASC",
        )?;
        let rows = stmt.query_map(params![snapshot_id, file_id], |row| {
            Ok(SymbolEntity {
                id: row.get(0)?,
                snapshot_id: row.get(1)?,
                file_id: row.get(2)?,
                stable_key: row.get(3)?,
                name: row.get(4)?,
                qualified_name: row.get(5)?,
                kind: row.get(6)?,
                start_line: row.get::<_, i64>(7)? as u32,
                start_column: row.get::<_, i64>(8)? as u32,
                end_line: row.get::<_, i64>(9)? as u32,
                end_column: row.get::<_, i64>(10)? as u32,
                signature: row.get(11)?,
                visibility: row.get(12)?,
            })
        })?;
        let mut items = Vec::new();
        for r in rows {
            items.push(r?);
        }
        Ok(items)
    }

    pub fn get_file_parse_caches(
        &self,
        snapshot_id: &str,
    ) -> Result<std::collections::HashMap<String, (String, String, u64, String)>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT relative_path, content_hash, size_bytes, parse_status, parse_cache_json
             FROM files WHERE snapshot_id = ?1 AND parse_cache_json IS NOT NULL",
        )?;
        let rows = stmt.query_map(params![snapshot_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)? as u64,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        let mut map = std::collections::HashMap::new();
        for r in rows {
            let (path, hash, size, status, cache) = r?;
            map.insert(path, (hash, status, size, cache));
        }
        Ok(map)
    }

    pub fn retain_recent_snapshots(&self, repository_id: &str, keep_count: usize) -> Result<usize, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let affected = conn.execute(
            "DELETE FROM snapshots
             WHERE repository_id = ?1
               AND id NOT IN (
                   SELECT id FROM snapshots
                   WHERE repository_id = ?1 AND status IN ('complete', 'partial')
                   ORDER BY created_at DESC LIMIT ?2
               )",
            params![repository_id, keep_count as i64],
        )?;
        Ok(affected)
    }

    pub fn get_snapshot_symbols(&self, snapshot_id: &str) -> Result<Vec<SymbolEntity>, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, snapshot_id, file_id, stable_key, name, qualified_name, kind,
                    start_line, start_column, end_line, end_column, signature, visibility
             FROM symbols WHERE snapshot_id = ?1 ORDER BY start_line ASC, start_column ASC",
        )?;
        let rows = stmt.query_map(params![snapshot_id], |row| {
            Ok(SymbolEntity {
                id: row.get(0)?,
                snapshot_id: row.get(1)?,
                file_id: row.get(2)?,
                stable_key: row.get(3)?,
                name: row.get(4)?,
                qualified_name: row.get(5)?,
                kind: row.get(6)?,
                start_line: row.get::<_, i64>(7)? as u32,
                start_column: row.get::<_, i64>(8)? as u32,
                end_line: row.get::<_, i64>(9)? as u32,
                end_column: row.get::<_, i64>(10)? as u32,
                signature: row.get(11)?,
                visibility: row.get(12)?,
            })
        })?;
        let mut items = Vec::new();
        for r in rows {
            items.push(r?);
        }
        Ok(items)
    }

    pub fn save_code_map(
        &self,
        repository_id: &str,
        snapshot_id: &str,
        name: &str,
        description: Option<&str>,
        config: &MapLayoutConfig,
        items: &[MapItemPosition],
    ) -> Result<CodeMapRecord, CoreError> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let config_json = serde_json::to_string(config)?;

        tx.execute(
            "INSERT INTO code_maps (id, repository_id, name, description, created_at, updated_at, snapshot_id, map_config_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![id, repository_id, name.trim(), description, now, now, snapshot_id, config_json],
        )?;

        {
            let mut stmt = tx.prepare(
                "INSERT INTO map_items (id, map_id, entity_type, entity_id, stable_key, position_x, position_y, collapsed, pinned)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for item in items {
                stmt.execute(params![
                    Uuid::new_v4().to_string(),
                    id,
                    item.entity_type,
                    item.entity_id,
                    item.stable_key,
                    item.position_x,
                    item.position_y,
                    if item.collapsed { 1 } else { 0 },
                    if item.pinned { 1 } else { 0 },
                ])?;
            }
        }
        tx.commit()?;

        Ok(CodeMapRecord {
            id,
            repository_id: repository_id.to_string(),
            name: name.trim().to_string(),
            description: description.map(str::to_string),
            created_at: now.clone(),
            updated_at: now,
            snapshot_id: snapshot_id.to_string(),
            is_stale: false,
            config: config.clone(),
            items: items.to_vec(),
        })
    }

    pub fn list_code_maps(&self, repository_id: &str) -> Result<Vec<CodeMapRecord>, CoreError> {
        let latest_id = self
            .get_latest_good_snapshot(repository_id)?
            .map(|s| s.id);

        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, repository_id, name, description, created_at, updated_at, snapshot_id, map_config_json
             FROM code_maps WHERE repository_id = ?1 ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map(params![repository_id], |row| {
            let config_json: String = row.get(7)?;
            let config: MapLayoutConfig = serde_json::from_str(&config_json).unwrap_or_default();
            let snap_id: String = row.get(6)?;
            let is_stale = latest_id.as_deref().map(|l| l != snap_id).unwrap_or(true);
            Ok(CodeMapRecord {
                id: row.get(0)?,
                repository_id: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                snapshot_id: snap_id,
                is_stale,
                config,
                items: Vec::new(),
            })
        })?;
        let mut maps = Vec::new();
        for r in rows {
            maps.push(r?);
        }
        Ok(maps)
    }

    pub fn load_code_map(&self, map_id: &str) -> Result<CodeMapRecord, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut map = conn
            .query_row(
                "SELECT id, repository_id, name, description, created_at, updated_at, snapshot_id, map_config_json
                 FROM code_maps WHERE id = ?1",
                params![map_id],
                |row| {
                    let config_json: String = row.get(7)?;
                    let config: MapLayoutConfig =
                        serde_json::from_str(&config_json).unwrap_or_default();
                    Ok(CodeMapRecord {
                        id: row.get(0)?,
                        repository_id: row.get(1)?,
                        name: row.get(2)?,
                        description: row.get(3)?,
                        created_at: row.get(4)?,
                        updated_at: row.get(5)?,
                        snapshot_id: row.get(6)?,
                        is_stale: false,
                        config,
                        items: Vec::new(),
                    })
                },
            )
            .optional()?
            .ok_or_else(|| CoreError::SnapshotNotFound(map_id.to_string()))?;

        let latest_id: Option<String> = conn
            .query_row(
                "SELECT id FROM snapshots
                 WHERE repository_id = ?1 AND status IN ('complete', 'partial')
                 ORDER BY created_at DESC LIMIT 1",
                params![map.repository_id],
                |row| row.get(0),
            )
            .optional()?;
        map.is_stale = latest_id.as_deref().map(|l| l != map.snapshot_id).unwrap_or(true);

        let mut stmt = conn.prepare(
            "SELECT entity_type, entity_id, stable_key, position_x, position_y, collapsed, pinned
             FROM map_items WHERE map_id = ?1",
        )?;
        let rows = stmt.query_map(params![map_id], |row| {
            Ok(MapItemPosition {
                entity_type: row.get(0)?,
                entity_id: row.get(1)?,
                stable_key: row.get(2)?,
                position_x: row.get(3)?,
                position_y: row.get(4)?,
                collapsed: row.get::<_, i64>(5)? != 0,
                pinned: row.get::<_, i64>(6)? != 0,
            })
        })?;
        for r in rows {
            map.items.push(r?);
        }

        Ok(map)
    }

    pub fn delete_code_map(&self, map_id: &str) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute("DELETE FROM code_maps WHERE id = ?1", params![map_id])?;
        Ok(())
    }

    pub fn rename_code_map(&self, map_id: &str, name: &str, description: Option<&str>) -> Result<CodeMapRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            let now = Utc::now().to_rfc3339();
            let affected = conn.execute(
                "UPDATE code_maps SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
                params![name.trim(), description, now, map_id],
            )?;
            if affected == 0 {
                return Err(CoreError::SnapshotNotFound(map_id.to_string()));
            }
        }
        self.load_code_map(map_id)
    }

    pub fn duplicate_code_map(&self, map_id: &str, new_name: &str) -> Result<CodeMapRecord, CoreError> {
        let orig = self.load_code_map(map_id)?;
        self.save_code_map(
            &orig.repository_id,
            &orig.snapshot_id,
            new_name,
            orig.description.as_deref(),
            &orig.config,
            &orig.items,
        )
    }

    pub fn update_code_map_layout(
        &self,
        map_id: &str,
        snapshot_id: &str,
        config: &MapLayoutConfig,
        items: &[MapItemPosition],
    ) -> Result<CodeMapRecord, CoreError> {
        {
            let mut conn = self.conn.lock().expect("db mutex poisoned");
            let tx = conn.transaction()?;
            let now = Utc::now().to_rfc3339();
            let config_json = serde_json::to_string(config)?;
            let affected = tx.execute(
                "UPDATE code_maps SET snapshot_id = ?1, map_config_json = ?2, updated_at = ?3 WHERE id = ?4",
                params![snapshot_id, config_json, now, map_id],
            )?;
            if affected == 0 {
                return Err(CoreError::SnapshotNotFound(map_id.to_string()));
            }
            tx.execute("DELETE FROM map_items WHERE map_id = ?1", params![map_id])?;
            {
                let mut stmt = tx.prepare(
                    "INSERT INTO map_items (id, map_id, entity_type, entity_id, stable_key, position_x, position_y, collapsed, pinned)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                )?;
                for item in items {
                    stmt.execute(params![
                        Uuid::new_v4().to_string(),
                        map_id,
                        item.entity_type,
                        item.entity_id,
                        item.stable_key,
                        item.position_x,
                        item.position_y,
                        if item.collapsed { 1 } else { 0 },
                        if item.pinned { 1 } else { 0 },
                    ])?;
                }
            }
            tx.commit()?;
        }
        self.load_code_map(map_id)
    }

    pub fn create_tour(
        &self,
        repository_id: &str,
        name: &str,
        description: Option<&str>,
    ) -> Result<TourRecord, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO tours (id, repository_id, name, description, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, repository_id, name.trim(), description, now, now],
        )?;
        Ok(TourRecord {
            id,
            repository_id: repository_id.to_string(),
            name: name.trim().to_string(),
            description: description.map(str::to_string),
            created_at: now.clone(),
            updated_at: now,
            steps: Vec::new(),
            progress: None,
        })
    }

    pub fn list_tours(&self, repository_id: &str) -> Result<Vec<TourRecord>, CoreError> {
        let tour_ids: Vec<String> = {
            let conn = self.conn.lock().expect("db mutex poisoned");
            let mut stmt = conn.prepare(
                "SELECT id FROM tours WHERE repository_id = ?1 ORDER BY updated_at DESC",
            )?;
            let rows = stmt.query_map(params![repository_id], |row| row.get(0))?;
            let mut ids = Vec::new();
            for r in rows {
                ids.push(r?);
            }
            ids
        };
        let mut tours = Vec::with_capacity(tour_ids.len());
        for tid in tour_ids {
            tours.push(self.get_tour(&tid)?);
        }
        Ok(tours)
    }

    pub fn get_tour(&self, tour_id: &str) -> Result<TourRecord, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut tour = conn
            .query_row(
                "SELECT id, repository_id, name, description, created_at, updated_at
                 FROM tours WHERE id = ?1",
                params![tour_id],
                |row| {
                    Ok(TourRecord {
                        id: row.get(0)?,
                        repository_id: row.get(1)?,
                        name: row.get(2)?,
                        description: row.get(3)?,
                        created_at: row.get(4)?,
                        updated_at: row.get(5)?,
                        steps: Vec::new(),
                        progress: None,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| CoreError::SnapshotNotFound(tour_id.to_string()))?;

        // Build stable key set from latest good snapshot for stale-reference detection.
        let latest_snap_id: Option<String> = conn
            .query_row(
                "SELECT id FROM snapshots
                 WHERE repository_id = ?1 AND status IN ('complete', 'partial')
                 ORDER BY created_at DESC LIMIT 1",
                params![tour.repository_id],
                |row| row.get(0),
            )
            .optional()?;

        let mut valid_keys = std::collections::HashSet::<String>::new();
        if let Some(ref sid) = latest_snap_id {
            for query in [
                "SELECT stable_key FROM modules WHERE snapshot_id = ?1",
                "SELECT relative_path FROM files WHERE snapshot_id = ?1",
                "SELECT stable_key FROM symbols WHERE snapshot_id = ?1",
            ] {
                let mut stmt = conn.prepare(query)?;
                let rows = stmt.query_map(params![sid], |row| row.get::<_, String>(0))?;
                for r in rows {
                    valid_keys.insert(r?);
                }
            }
        }

        let mut step_stmt = conn.prepare(
            "SELECT id, tour_id, position, entity_type, entity_stable_key, title, content_markdown, source_reference_json
             FROM tour_steps WHERE tour_id = ?1 ORDER BY position ASC",
        )?;
        let step_rows = step_stmt.query_map(params![tour_id], |row| {
            let stable_key: String = row.get(4)?;
            let src_json: Option<String> = row.get(7)?;
            let (file_path, start_line, end_line) = parse_source_ref(src_json.as_deref());
            let is_stale = latest_snap_id.is_some() && !valid_keys.contains(&stable_key);
            Ok(TourStepRecord {
                id: row.get(0)?,
                tour_id: row.get(1)?,
                position: row.get::<_, i64>(2)? as usize,
                entity_type: row.get(3)?,
                entity_stable_key: stable_key,
                title: row.get(5)?,
                content_markdown: row.get(6)?,
                file_path,
                start_line,
                end_line,
                is_stale,
            })
        })?;
        for r in step_rows {
            tour.steps.push(r?);
        }

        tour.progress = conn
            .query_row(
                "SELECT tour_id, last_step_id, completed_steps_json, updated_at
                 FROM tour_progress WHERE tour_id = ?1",
                params![tour_id],
                |row| {
                    let completed_json: String = row.get(2)?;
                    let completed_step_ids: Vec<String> =
                        serde_json::from_str(&completed_json).unwrap_or_default();
                    Ok(TourProgressRecord {
                        tour_id: row.get(0)?,
                        last_step_id: row.get(1)?,
                        completed_step_ids,
                        updated_at: row.get(3)?,
                    })
                },
            )
            .optional()?;

        Ok(tour)
    }

    pub fn rename_tour(
        &self,
        tour_id: &str,
        name: &str,
        description: Option<&str>,
    ) -> Result<TourRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            let now = Utc::now().to_rfc3339();
            let affected = conn.execute(
                "UPDATE tours SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
                params![name.trim(), description, now, tour_id],
            )?;
            if affected == 0 {
                return Err(CoreError::SnapshotNotFound(tour_id.to_string()));
            }
        }
        self.get_tour(tour_id)
    }

    pub fn duplicate_tour(&self, tour_id: &str, new_name: &str) -> Result<TourRecord, CoreError> {
        let orig = self.get_tour(tour_id)?;
        let created = self.create_tour(&orig.repository_id, new_name, orig.description.as_deref())?;
        for step in orig.steps {
            self.add_tour_step(
                &created.id,
                &step.entity_type,
                &step.entity_stable_key,
                &step.title,
                &step.content_markdown,
                step.file_path.as_deref(),
                step.start_line,
                step.end_line,
            )?;
        }
        self.get_tour(&created.id)
    }

    pub fn delete_tour(&self, tour_id: &str) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute("DELETE FROM tours WHERE id = ?1", params![tour_id])?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_tour_step(
        &self,
        tour_id: &str,
        entity_type: &str,
        entity_stable_key: &str,
        title: &str,
        content_markdown: &str,
        file_path: Option<&str>,
        start_line: Option<u32>,
        end_line: Option<u32>,
    ) -> Result<TourRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            let next_pos: i64 = conn.query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM tour_steps WHERE tour_id = ?1",
                params![tour_id],
                |row| row.get(0),
            )?;
            let src_json = serde_json::json!({
                "filePath": file_path,
                "startLine": start_line,
                "endLine": end_line,
            })
            .to_string();
            conn.execute(
                "INSERT INTO tour_steps (id, tour_id, position, entity_type, entity_stable_key, title, content_markdown, source_reference_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    tour_id,
                    next_pos,
                    entity_type,
                    entity_stable_key,
                    title.trim(),
                    content_markdown,
                    src_json
                ],
            )?;
            conn.execute(
                "UPDATE tours SET updated_at = ?1 WHERE id = ?2",
                params![Utc::now().to_rfc3339(), tour_id],
            )?;
        }
        self.get_tour(tour_id)
    }

    pub fn update_tour_step(
        &self,
        tour_id: &str,
        step_id: &str,
        title: &str,
        content_markdown: &str,
    ) -> Result<TourRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            conn.execute(
                "UPDATE tour_steps SET title = ?1, content_markdown = ?2 WHERE id = ?3 AND tour_id = ?4",
                params![title.trim(), content_markdown, step_id, tour_id],
            )?;
            conn.execute(
                "UPDATE tours SET updated_at = ?1 WHERE id = ?2",
                params![Utc::now().to_rfc3339(), tour_id],
            )?;
        }
        self.get_tour(tour_id)
    }

    pub fn delete_tour_step(&self, tour_id: &str, step_id: &str) -> Result<TourRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            conn.execute(
                "DELETE FROM tour_steps WHERE id = ?1 AND tour_id = ?2",
                params![step_id, tour_id],
            )?;
        }
        self.get_tour(tour_id)
    }

    pub fn reorder_tour_steps(&self, tour_id: &str, ordered_step_ids: &[String]) -> Result<TourRecord, CoreError> {
        {
            let mut conn = self.conn.lock().expect("db mutex poisoned");
            let tx = conn.transaction()?;
            for (idx, step_id) in ordered_step_ids.iter().enumerate() {
                tx.execute(
                    "UPDATE tour_steps SET position = ?1 WHERE id = ?2 AND tour_id = ?3",
                    params![idx as i64, step_id, tour_id],
                )?;
            }
            tx.execute(
                "UPDATE tours SET updated_at = ?1 WHERE id = ?2",
                params![Utc::now().to_rfc3339(), tour_id],
            )?;
            tx.commit()?;
        }
        self.get_tour(tour_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn repair_tour_step(
        &self,
        tour_id: &str,
        step_id: &str,
        entity_type: &str,
        entity_stable_key: &str,
        file_path: Option<&str>,
        start_line: Option<u32>,
        end_line: Option<u32>,
    ) -> Result<TourRecord, CoreError> {
        {
            let conn = self.conn.lock().expect("db mutex poisoned");
            let src_json = serde_json::json!({
                "filePath": file_path,
                "startLine": start_line,
                "endLine": end_line,
            })
            .to_string();
            conn.execute(
                "UPDATE tour_steps
                 SET entity_type = ?1, entity_stable_key = ?2, source_reference_json = ?3
                 WHERE id = ?4 AND tour_id = ?5",
                params![entity_type, entity_stable_key, src_json, step_id, tour_id],
            )?;
        }
        self.get_tour(tour_id)
    }

    pub fn save_tour_progress(
        &self,
        tour_id: &str,
        last_step_id: Option<&str>,
        completed_step_ids: &[String],
    ) -> Result<TourProgressRecord, CoreError> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let now = Utc::now().to_rfc3339();
        let completed_json = serde_json::to_string(completed_step_ids)?;
        conn.execute(
            "INSERT INTO tour_progress (tour_id, last_step_id, completed_steps_json, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(tour_id) DO UPDATE SET
               last_step_id = excluded.last_step_id,
               completed_steps_json = excluded.completed_steps_json,
               updated_at = excluded.updated_at",
            params![tour_id, last_step_id, completed_json, now],
        )?;
        Ok(TourProgressRecord {
            tour_id: tour_id.to_string(),
            last_step_id: last_step_id.map(str::to_string),
            completed_step_ids: completed_step_ids.to_vec(),
            updated_at: now,
        })
    }
}

fn parse_source_ref(raw: Option<&str>) -> (Option<String>, Option<u32>, Option<u32>) {
    let Some(s) = raw else {
        return (None, None, None);
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(s) else {
        return (None, None, None);
    };
    let fp = val.get("filePath").and_then(|v| v.as_str()).map(str::to_string);
    let sl = val.get("startLine").and_then(|v| v.as_u64()).map(|n| n as u32);
    let el = val.get("endLine").and_then(|v| v.as_u64()).map(|n| n as u32);
    (fp, sl, el)
}

fn row_to_snapshot(row: &rusqlite::Row<'_>) -> rusqlite::Result<SnapshotRecord> {
    let status_str: String = row.get(6)?;
    Ok(SnapshotRecord {
        id: row.get(0)?,
        repository_id: row.get(1)?,
        created_at: row.get(2)?,
        analysis_version: row.get(3)?,
        git_ref: row.get(4)?,
        content_fingerprint: row.get(5)?,
        status: SnapshotStatus::from_db(&status_str),
        diagnostics_json: row.get(7)?,
        file_count: row.get::<_, i64>(8)? as u64,
        symbol_count: row.get::<_, i64>(9)? as u64,
        module_count: row.get::<_, i64>(10)? as u64,
        node_count: row.get::<_, i64>(11)? as u64,
        edge_count: row.get::<_, i64>(12)? as u64,
        reused_files: row.get::<_, i64>(13)? as u64,
        reparsed_files: row.get::<_, i64>(14)? as u64,
    })
}

fn row_to_repository(row: &rusqlite::Row<'_>) -> rusqlite::Result<RepositoryRecord> {
    let settings_json: String = row.get(5)?;
    let settings: RepositorySettings = serde_json::from_str(&settings_json).unwrap_or_default();
    let status_str: String = row.get(6)?;
    Ok(RepositoryRecord {
        id: row.get(0)?,
        canonical_path: row.get(1)?,
        display_name: row.get(2)?,
        created_at: row.get(3)?,
        last_opened_at: row.get(4)?,
        settings,
        status: RepositoryStatus::from_db(&status_str),
    })
}
