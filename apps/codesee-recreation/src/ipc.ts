import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppSettings,
  CodeMapRecord,
  DiagnosticEntry,
  JobInfo,
  MapItemPosition,
  MapLayoutConfig,
  MapProjection,
  MapProjectionRequest,
  NeighborItem,
  RepositoryRecord,
  SearchResultItem,
  SnapshotGraph,
  SnapshotRecord,
  SourceSlice,
  SymbolEntity,
} from "@codesee/shared-types";

export async function pickRepositoryFolder(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select Local Repository Root",
  });
  return typeof selected === "string" ? selected : null;
}

export function listRepositories(): Promise<RepositoryRecord[]> {
  return invoke<RepositoryRecord[]>("list_repositories");
}

export function addRepository(path: string, displayName?: string): Promise<RepositoryRecord> {
  return invoke<RepositoryRecord>("add_repository", {
    path,
    displayName: displayName?.trim() || null,
  });
}

export function openRepository(id: string): Promise<RepositoryRecord> {
  return invoke<RepositoryRecord>("open_repository", { id });
}

export function removeRepository(id: string): Promise<void> {
  return invoke<void>("remove_repository", { id });
}

export function getAppSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_app_settings");
}

export function saveAppSettings(settings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>("save_app_settings", { settings });
}

export function listDiagnostics(limit = 50): Promise<DiagnosticEntry[]> {
  return invoke<DiagnosticEntry[]>("list_diagnostics", { limit });
}

export function listJobs(): Promise<JobInfo[]> {
  return invoke<JobInfo[]>("list_jobs");
}

export function cancelJob(jobId: string): Promise<JobInfo> {
  return invoke<JobInfo>("cancel_job", { jobId });
}

export function indexRepository(repositoryId: string): Promise<SnapshotRecord> {
  return invoke<SnapshotRecord>("index_repository", { repositoryId });
}

export function getLatestSnapshot(repositoryId: string): Promise<SnapshotRecord | null> {
  return invoke<SnapshotRecord | null>("get_latest_snapshot", { repositoryId });
}

export function getSnapshotGraph(snapshotId: string): Promise<SnapshotGraph> {
  return invoke<SnapshotGraph>("get_snapshot_graph", { snapshotId });
}

export function getFileSymbols(snapshotId: string, fileId: string): Promise<SymbolEntity[]> {
  return invoke<SymbolEntity[]>("get_file_symbols", { snapshotId, fileId });
}

export function projectMap(request: MapProjectionRequest): Promise<MapProjection> {
  return invoke<MapProjection>("project_map", { request });
}

export function searchEntities(
  snapshotId: string,
  query: string,
  limit = 25
): Promise<SearchResultItem[]> {
  return invoke<SearchResultItem[]>("search_entities", { snapshotId, query, limit });
}

export function getNodeNeighbors(snapshotId: string, nodeId: string): Promise<NeighborItem[]> {
  return invoke<NeighborItem[]>("get_node_neighbors", { snapshotId, nodeId });
}

export function readSourceFile(
  repositoryId: string,
  relativePath: string,
  centerLine?: number | null,
  radius = 25
): Promise<SourceSlice> {
  return invoke<SourceSlice>("read_source_file", {
    repositoryId,
    relativePath,
    centerLine: centerLine ?? null,
    radius,
  });
}

export function openInEditor(
  repositoryId: string,
  relativePath: string,
  line?: number | null
): Promise<void> {
  return invoke<void>("open_in_editor", {
    repositoryId,
    relativePath,
    line: line ?? null,
  });
}

export function saveCodeMap(params: {
  repositoryId: string;
  snapshotId: string;
  name: string;
  description?: string | null;
  config: MapLayoutConfig;
  items: MapItemPosition[];
}): Promise<CodeMapRecord> {
  return invoke<CodeMapRecord>("save_code_map", {
    repositoryId: params.repositoryId,
    snapshotId: params.snapshotId,
    name: params.name,
    description: params.description ?? null,
    config: params.config,
    items: params.items,
  });
}

export function listCodeMaps(repositoryId: string): Promise<CodeMapRecord[]> {
  return invoke<CodeMapRecord[]>("list_code_maps", { repositoryId });
}

export function loadCodeMap(mapId: string): Promise<CodeMapRecord> {
  return invoke<CodeMapRecord>("load_code_map", { mapId });
}

export function deleteCodeMap(mapId: string): Promise<void> {
  return invoke<void>("delete_code_map", { mapId });
}
