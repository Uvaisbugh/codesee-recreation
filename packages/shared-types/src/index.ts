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
