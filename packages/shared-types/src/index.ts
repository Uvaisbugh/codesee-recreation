export type RepositoryStatus = "ready" | "missing" | "archived";

export interface RepositorySettings {
  excludePatterns: string[];
  maxFileSizeBytes: number;
  followSymlinks: boolean;
}

export interface RepositoryRecord {
  id: string;
  canonicalPath: string;
  displayName: string;
  createdAt: string;
  lastOpenedAt: string;
  settings: RepositorySettings;
  status: RepositoryStatus;
}

export interface AppSettings {
  theme: "system" | "dark" | "light";
  telemetryEnabled: boolean;
  aiAssistantEnabled: boolean;
  defaultExcludePatterns: string[];
}

export type JobStatus = "queued" | "running" | "completed" | "cancelled" | "failed";

export interface JobInfo {
  id: string;
  kind: string;
  status: JobStatus;
  current: number;
  total: number;
  message: string;
  createdAt: string;
  updatedAt: string;
}

export type DiagnosticLevel = "info" | "warn" | "error";

export interface DiagnosticEntry {
  id: string;
  timestamp: string;
  level: DiagnosticLevel;
  subsystem: string;
  code: string;
  message: string;
  contextJson: string | null;
}

export interface ApiError {
  code: string;
  message: string;
}

export type SnapshotStatus = "running" | "complete" | "partial" | "failed" | "cancelled";

export interface SnapshotRecord {
  id: string;
  repositoryId: string;
  createdAt: string;
  analysisVersion: string;
  gitRef: string | null;
  contentFingerprint: string;
  status: SnapshotStatus;
  diagnosticsJson: string | null;
  fileCount: number;
  symbolCount: number;
  moduleCount: number;
  nodeCount: number;
  edgeCount: number;
  reusedFiles: number;
  reparsedFiles: number;
}

export interface FileEntity {
  id: string;
  snapshotId: string;
  relativePath: string;
  language: string;
  fileKind: string;
  contentHash: string;
  sizeBytes: number;
  mtime: number | null;
  parseStatus: string;
}

export interface SymbolEntity {
  id: string;
  snapshotId: string;
  fileId: string;
  stableKey: string;
  name: string;
  qualifiedName: string;
  kind: string;
  startLine: number;
  startColumn: number;
  endLine: number;
  endColumn: number;
  signature: string | null;
  visibility: string;
}

export interface ModuleEntity {
  id: string;
  snapshotId: string;
  stableKey: string;
  name: string;
  moduleKind: string;
  rootPath: string;
  description: string | null;
}

export type RelationshipType =
  | "contains"
  | "imports"
  | "exports"
  | "calls"
  | "references"
  | "extends"
  | "implements"
  | "instantiates"
  | "tests"
  | "depends_on"
  | "routes_to"
  | "registers"
  | "annotated_by";

export type SupportLevel =
  | "proven_static"
  | "resolved_static"
  | "framework_derived"
  | "heuristic"
  | "user_asserted"
  | "ai_suggested";

export interface EvidenceRecord {
  id: string;
  snapshotId: string;
  evidenceKind: string;
  fileId: string;
  startLine: number;
  endLine: number;
  extractorId: string;
  extractorVersion: string;
  detailsJson: string | null;
}

export interface GraphNodeRecord {
  id: string;
  snapshotId: string;
  entityType: string;
  entityId: string;
  label: string;
  attributesJson: string | null;
}

export interface GraphEdgeRecord {
  id: string;
  snapshotId: string;
  sourceNodeId: string;
  targetNodeId: string;
  relationshipType: RelationshipType;
  evidenceId: string;
  supportLevel: SupportLevel;
  attributesJson: string | null;
}

export interface SnapshotGraph {
  snapshot: SnapshotRecord;
  modules: ModuleEntity[];
  files: FileEntity[];
  nodes: GraphNodeRecord[];
  edges: GraphEdgeRecord[];
  evidence: EvidenceRecord[];
}

export interface MapProjectionRequest {
  snapshotId: string;
  expandedModuleIds: string[];
  expandedFileIds: string[];
  relationshipTypes?: RelationshipType[] | null;
  supportLevels?: SupportLevel[] | null;
  maxNodes?: number | null;
}

export interface ProjectedNode {
  id: string;
  entityType: string;
  entityId: string;
  stableKey: string;
  label: string;
  subtitle: string | null;
  parentNodeId: string | null;
  isExpanded: boolean;
  childCount: number;
  positionX: number;
  positionY: number;
  filePath: string | null;
  startLine: number | null;
  endLine: number | null;
}

export interface ProjectedEdge {
  id: string;
  sourceNodeId: string;
  targetNodeId: string;
  relationshipType: RelationshipType;
  supportLevel: SupportLevel;
  evidenceId: string | null;
  evidenceKind: string | null;
  sourceFilePath: string | null;
  startLine: number | null;
  endLine: number | null;
  aggregatedCount: number;
}

export interface MapProjection {
  snapshotId: string;
  nodes: ProjectedNode[];
  edges: ProjectedEdge[];
  truncated: boolean;
  totalCanonicalNodes: number;
}

export interface SearchResultItem {
  nodeId: string;
  entityType: string;
  entityId: string;
  label: string;
  filePath: string | null;
  startLine: number | null;
}

export interface NeighborItem {
  nodeId: string;
  label: string;
  entityType: string;
  relationshipType: RelationshipType;
  supportLevel: SupportLevel;
  direction: "upstream" | "downstream";
}

export interface SourceLine {
  lineNumber: number;
  text: string;
}

export interface SourceSlice {
  relativePath: string;
  language: string;
  totalLines: number;
  startLine: number;
  endLine: number;
  lines: SourceLine[];
}

export interface MapLayoutConfig {
  expandedModuleIds: string[];
  expandedFileIds: string[];
  viewportX: number;
  viewportY: number;
  viewportZoom: number;
  relationshipTypes?: RelationshipType[] | null;
  supportLevels?: SupportLevel[] | null;
}

export interface MapItemPosition {
  entityType: string;
  entityId: string;
  stableKey?: string | null;
  positionX: number;
  positionY: number;
  collapsed: boolean;
  pinned: boolean;
}

export interface CodeMapRecord {
  id: string;
  repositoryId: string;
  name: string;
  description: string | null;
  createdAt: string;
  updatedAt: string;
  snapshotId: string;
  isStale: boolean;
  config: MapLayoutConfig;
  items: MapItemPosition[];
}

export interface TourStepRecord {
  id: string;
  tourId: string;
  position: number;
  entityType: string;
  entityStableKey: string;
  title: string;
  contentMarkdown: string;
  filePath: string | null;
  startLine: number | null;
  endLine: number | null;
  isStale: boolean;
}

export interface TourProgressRecord {
  tourId: string;
  lastStepId: string | null;
  completedStepIds: string[];
  updatedAt: string;
}

export interface TourRecord {
  id: string;
  repositoryId: string;
  name: string;
  description: string | null;
  createdAt: string;
  updatedAt: string;
  steps: TourStepRecord[];
  progress: TourProgressRecord | null;
}

export interface GitRefItem {
  name: string;
  refKind: string;
  commitOid: string;
  summary: string | null;
}

export interface GitRepoStatus {
  isGitRepo: boolean;
  headRef: string | null;
  headOid: string | null;
  isShallow: boolean;
  dirtyCount: number;
  refs: GitRefItem[];
}

export type FileChangeKind = "added" | "modified" | "deleted" | "renamed";

export interface ChangedFileItem {
  relativePath: string;
  oldPath: string | null;
  changeKind: FileChangeKind;
  isBinary: boolean;
  additions: number | null;
  deletions: number | null;
  canonicalFileId: string | null;
  canonicalNodeId: string | null;
  moduleId: string | null;
  moduleNodeId: string | null;
}

export interface ModuleChangeSummary {
  moduleId: string;
  moduleNodeId: string;
  rootPath: string;
  added: number;
  modified: number;
  deleted: number;
  renamed: number;
}

export interface GitChangeComparison {
  baseRef: string;
  targetRef: string;
  isShallow: boolean;
  files: ChangedFileItem[];
  modules: ModuleChangeSummary[];
}

export interface FileDiffPreview {
  relativePath: string;
  baseRef: string;
  targetRef: string;
  isBinary: boolean;
  diffText: string;
}
