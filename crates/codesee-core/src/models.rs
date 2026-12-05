use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RepositoryStatus {
    Ready,
    Missing,
    Archived,
}

impl RepositoryStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Missing => "missing",
            Self::Archived => "archived",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "missing" => Self::Missing,
            "archived" => Self::Archived,
            _ => Self::Ready,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepositorySettings {
    pub exclude_patterns: Vec<String>,
    pub max_file_size_bytes: u64,
    pub follow_symlinks: bool,
}

impl Default for RepositorySettings {
    fn default() -> Self {
        Self {
            exclude_patterns: vec![
                ".git".into(),
                "node_modules".into(),
                "target".into(),
                "dist".into(),
                "build".into(),
            ],
            max_file_size_bytes: 2 * 1024 * 1024,
            follow_symlinks: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryRecord {
    pub id: String,
    pub canonical_path: String,
    pub display_name: String,
    pub created_at: String,
    pub last_opened_at: String,
    pub settings: RepositorySettings,
    pub status: RepositoryStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub telemetry_enabled: bool,
    pub ai_assistant_enabled: bool,
    pub default_exclude_patterns: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            telemetry_enabled: false,
            ai_assistant_enabled: false,
            default_exclude_patterns: RepositorySettings::default().exclude_patterns,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobInfo {
    pub id: String,
    pub kind: String,
    pub status: JobStatus,
    pub current: u64,
    pub total: u64,
    pub message: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DiagnosticLevel {
    Info,
    Warn,
    Error,
}

impl DiagnosticLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "warn" => Self::Warn,
            "error" => Self::Error,
            _ => Self::Info,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticEntry {
    pub id: String,
    pub timestamp: String,
    pub level: DiagnosticLevel,
    pub subsystem: String,
    pub code: String,
    pub message: String,
    pub context_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SnapshotStatus {
    Running,
    Complete,
    Partial,
    Failed,
    Cancelled,
}

impl SnapshotStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Complete => "complete",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "running" => Self::Running,
            "complete" => Self::Complete,
            "partial" => Self::Partial,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Failed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotRecord {
    pub id: String,
    pub repository_id: String,
    pub created_at: String,
    pub analysis_version: String,
    pub git_ref: Option<String>,
    pub content_fingerprint: String,
    pub status: SnapshotStatus,
    pub diagnostics_json: Option<String>,
    pub file_count: u64,
    pub symbol_count: u64,
    pub module_count: u64,
    pub node_count: u64,
    pub edge_count: u64,
    pub reused_files: u64,
    pub reparsed_files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntity {
    pub id: String,
    pub snapshot_id: String,
    pub relative_path: String,
    pub language: String,
    pub file_kind: String,
    pub content_hash: String,
    pub size_bytes: u64,
    pub mtime: Option<i64>,
    pub parse_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolEntity {
    pub id: String,
    pub snapshot_id: String,
    pub file_id: String,
    pub stable_key: String,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub signature: Option<String>,
    pub visibility: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleEntity {
    pub id: String,
    pub snapshot_id: String,
    pub stable_key: String,
    pub name: String,
    pub module_kind: String,
    pub root_path: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    Contains,
    Imports,
    Exports,
    Calls,
    References,
    Extends,
    Implements,
    Instantiates,
    Tests,
    DependsOn,
    RoutesTo,
    Registers,
    AnnotatedBy,
}

impl RelationshipType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Imports => "imports",
            Self::Exports => "exports",
            Self::Calls => "calls",
            Self::References => "references",
            Self::Extends => "extends",
            Self::Implements => "implements",
            Self::Instantiates => "instantiates",
            Self::Tests => "tests",
            Self::DependsOn => "depends_on",
            Self::RoutesTo => "routes_to",
            Self::Registers => "registers",
            Self::AnnotatedBy => "annotated_by",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "contains" => Self::Contains,
            "imports" => Self::Imports,
            "exports" => Self::Exports,
            "calls" => Self::Calls,
            "references" => Self::References,
            "extends" => Self::Extends,
            "implements" => Self::Implements,
            "instantiates" => Self::Instantiates,
            "tests" => Self::Tests,
            "depends_on" => Self::DependsOn,
            "routes_to" => Self::RoutesTo,
            "registers" => Self::Registers,
            "annotated_by" => Self::AnnotatedBy,
            _ => Self::DependsOn,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SupportLevel {
    ProvenStatic,
    ResolvedStatic,
    FrameworkDerived,
    Heuristic,
    UserAsserted,
    AiSuggested,
}

impl SupportLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProvenStatic => "proven_static",
            Self::ResolvedStatic => "resolved_static",
            Self::FrameworkDerived => "framework_derived",
            Self::Heuristic => "heuristic",
            Self::UserAsserted => "user_asserted",
            Self::AiSuggested => "ai_suggested",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "proven_static" => Self::ProvenStatic,
            "resolved_static" => Self::ResolvedStatic,
            "framework_derived" => Self::FrameworkDerived,
            "heuristic" => Self::Heuristic,
            "user_asserted" => Self::UserAsserted,
            "ai_suggested" => Self::AiSuggested,
            _ => Self::Heuristic,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRecord {
    pub id: String,
    pub snapshot_id: String,
    pub evidence_kind: String,
    pub file_id: String,
    pub start_line: u32,
    pub end_line: u32,
    pub extractor_id: String,
    pub extractor_version: String,
    pub details_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNodeRecord {
    pub id: String,
    pub snapshot_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub label: String,
    pub attributes_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdgeRecord {
    pub id: String,
    pub snapshot_id: String,
    pub source_node_id: String,
    pub target_node_id: String,
    pub relationship_type: RelationshipType,
    pub evidence_id: String,
    pub support_level: SupportLevel,
    pub attributes_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotGraph {
    pub snapshot: SnapshotRecord,
    pub modules: Vec<ModuleEntity>,
    pub files: Vec<FileEntity>,
    pub nodes: Vec<GraphNodeRecord>,
    pub edges: Vec<GraphEdgeRecord>,
    pub evidence: Vec<EvidenceRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MapProjectionRequest {
    pub snapshot_id: String,
    pub expanded_module_ids: Vec<String>,
    pub expanded_file_ids: Vec<String>,
    pub relationship_types: Option<Vec<RelationshipType>>,
    pub support_levels: Option<Vec<SupportLevel>>,
    pub max_nodes: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedNode {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub stable_key: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub parent_node_id: Option<String>,
    pub is_expanded: bool,
    pub child_count: usize,
    pub position_x: f64,
    pub position_y: f64,
    pub file_path: Option<String>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedEdge {
    pub id: String,
    pub source_node_id: String,
    pub target_node_id: String,
    pub relationship_type: RelationshipType,
    pub support_level: SupportLevel,
    pub evidence_id: Option<String>,
    pub evidence_kind: Option<String>,
    pub source_file_path: Option<String>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub aggregated_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapProjection {
    pub snapshot_id: String,
    pub nodes: Vec<ProjectedNode>,
    pub edges: Vec<ProjectedEdge>,
    pub truncated: bool,
    pub total_canonical_nodes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultItem {
    pub node_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub label: String,
    pub file_path: Option<String>,
    pub start_line: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NeighborItem {
    pub node_id: String,
    pub label: String,
    pub entity_type: String,
    pub relationship_type: RelationshipType,
    pub support_level: SupportLevel,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLine {
    pub line_number: u32,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSlice {
    pub relative_path: String,
    pub language: String,
    pub total_lines: u32,
    pub start_line: u32,
    pub end_line: u32,
    pub lines: Vec<SourceLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MapLayoutConfig {
    pub expanded_module_ids: Vec<String>,
    pub expanded_file_ids: Vec<String>,
    pub viewport_x: f64,
    pub viewport_y: f64,
    pub viewport_zoom: f64,
    #[serde(default)]
    pub relationship_types: Option<Vec<RelationshipType>>,
    #[serde(default)]
    pub support_levels: Option<Vec<SupportLevel>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapItemPosition {
    pub entity_type: String,
    pub entity_id: String,
    #[serde(default)]
    pub stable_key: Option<String>,
    pub position_x: f64,
    pub position_y: f64,
    pub collapsed: bool,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeMapRecord {
    pub id: String,
    pub repository_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub snapshot_id: String,
    pub is_stale: bool,
    pub config: MapLayoutConfig,
    pub items: Vec<MapItemPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TourStepRecord {
    pub id: String,
    pub tour_id: String,
    pub position: usize,
    pub entity_type: String,
    pub entity_stable_key: String,
    pub title: String,
    pub content_markdown: String,
    pub file_path: Option<String>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub is_stale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TourProgressRecord {
    pub tour_id: String,
    pub last_step_id: Option<String>,
    pub completed_step_ids: Vec<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TourRecord {
    pub id: String,
    pub repository_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub steps: Vec<TourStepRecord>,
    pub progress: Option<TourProgressRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRefItem {
    pub name: String,
    pub ref_kind: String,
    pub commit_oid: String,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepoStatus {
    pub is_git_repo: bool,
    pub head_ref: Option<String>,
    pub head_oid: Option<String>,
    pub is_shallow: bool,
    pub dirty_count: usize,
    pub refs: Vec<GitRefItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FileChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFileItem {
    pub relative_path: String,
    pub old_path: Option<String>,
    pub change_kind: FileChangeKind,
    pub is_binary: bool,
    pub additions: Option<u64>,
    pub deletions: Option<u64>,
    pub canonical_file_id: Option<String>,
    pub canonical_node_id: Option<String>,
    pub module_id: Option<String>,
    pub module_node_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleChangeSummary {
    pub module_id: String,
    pub module_node_id: String,
    pub root_path: String,
    pub added: usize,
    pub modified: usize,
    pub deleted: usize,
    pub renamed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitChangeComparison {
    pub base_ref: String,
    pub target_ref: String,
    pub is_shallow: bool,
    pub files: Vec<ChangedFileItem>,
    pub modules: Vec<ModuleChangeSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiffPreview {
    pub relative_path: String,
    pub base_ref: String,
    pub target_ref: String,
    pub is_binary: bool,
    pub diff_text: String,
}
