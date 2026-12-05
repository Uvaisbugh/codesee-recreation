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
  TourProgressRecord,
  TourRecord,
  GitRepoStatus,
  GitChangeComparison,
  FileDiffPreview,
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

export function renameCodeMap(
  mapId: string,
  name: string,
  description?: string | null
): Promise<CodeMapRecord> {
  return invoke<CodeMapRecord>("rename_code_map", {
    mapId,
    name,
    description: description ?? null,
  });
}

export function duplicateCodeMap(mapId: string, newName: string): Promise<CodeMapRecord> {
  return invoke<CodeMapRecord>("duplicate_code_map", { mapId, newName });
}

export function updateCodeMapLayout(params: {
  mapId: string;
  snapshotId: string;
  config: MapLayoutConfig;
  items: MapItemPosition[];
}): Promise<CodeMapRecord> {
  return invoke<CodeMapRecord>("update_code_map_layout", params);
}

export function createTour(
  repositoryId: string,
  name: string,
  description?: string | null
): Promise<TourRecord> {
  return invoke<TourRecord>("create_tour", {
    repositoryId,
    name,
    description: description ?? null,
  });
}

export function listTours(repositoryId: string): Promise<TourRecord[]> {
  return invoke<TourRecord[]>("list_tours", { repositoryId });
}

export function getTour(tourId: string): Promise<TourRecord> {
  return invoke<TourRecord>("get_tour", { tourId });
}

export function renameTour(
  tourId: string,
  name: string,
  description?: string | null
): Promise<TourRecord> {
  return invoke<TourRecord>("rename_tour", {
    tourId,
    name,
    description: description ?? null,
  });
}

export function duplicateTour(tourId: string, newName: string): Promise<TourRecord> {
  return invoke<TourRecord>("duplicate_tour", { tourId, newName });
}

export function deleteTour(tourId: string): Promise<void> {
  return invoke<void>("delete_tour", { tourId });
}

export function addTourStep(params: {
  tourId: string;
  entityType: string;
  entityStableKey: string;
  title: string;
  contentMarkdown: string;
  filePath?: string | null;
  startLine?: number | null;
  endLine?: number | null;
}): Promise<TourRecord> {
  return invoke<TourRecord>("add_tour_step", {
    tourId: params.tourId,
    entityType: params.entityType,
    entityStableKey: params.entityStableKey,
    title: params.title,
    contentMarkdown: params.contentMarkdown,
    filePath: params.filePath ?? null,
    startLine: params.startLine ?? null,
    endLine: params.endLine ?? null,
  });
}

export function updateTourStep(
  tourId: string,
  stepId: string,
  title: string,
  contentMarkdown: string
): Promise<TourRecord> {
  return invoke<TourRecord>("update_tour_step", {
    tourId,
    stepId,
    title,
    contentMarkdown,
  });
}

export function deleteTourStep(tourId: string, stepId: string): Promise<TourRecord> {
  return invoke<TourRecord>("delete_tour_step", { tourId, stepId });
}

export function reorderTourSteps(tourId: string, orderedStepIds: string[]): Promise<TourRecord> {
  return invoke<TourRecord>("reorder_tour_steps", { tourId, orderedStepIds });
}

export function repairTourStep(params: {
  tourId: string;
  stepId: string;
  entityType: string;
  entityStableKey: string;
  filePath?: string | null;
  startLine?: number | null;
  endLine?: number | null;
}): Promise<TourRecord> {
  return invoke<TourRecord>("repair_tour_step", {
    tourId: params.tourId,
    stepId: params.stepId,
    entityType: params.entityType,
    entityStableKey: params.entityStableKey,
    filePath: params.filePath ?? null,
    startLine: params.startLine ?? null,
    endLine: params.endLine ?? null,
  });
}

export function saveTourProgress(
  tourId: string,
  lastStepId: string | null,
  completedStepIds: string[]
): Promise<TourProgressRecord> {
  return invoke<TourProgressRecord>("save_tour_progress", {
    tourId,
    lastStepId,
    completedStepIds,
  });
}

export function getGitRepoStatus(repositoryId: string): Promise<GitRepoStatus> {
  return invoke<GitRepoStatus>("get_git_repo_status", { repositoryId });
}

export function compareGitRefs(params: {
  repositoryId: string;
  snapshotId?: string | null;
  baseRef: string;
  targetRef: string;
}): Promise<GitChangeComparison> {
  return invoke<GitChangeComparison>("compare_git_refs", {
    repositoryId: params.repositoryId,
    snapshotId: params.snapshotId ?? null,
    baseRef: params.baseRef,
    targetRef: params.targetRef,
  });
}

export function getFileDiff(params: {
  repositoryId: string;
  baseRef: string;
  targetRef: string;
  relativePath: string;
}): Promise<FileDiffPreview> {
  return invoke<FileDiffPreview>("get_file_diff", params);
}
