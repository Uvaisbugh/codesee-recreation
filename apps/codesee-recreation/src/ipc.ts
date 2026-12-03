import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppSettings,
  DiagnosticEntry,
  JobInfo,
  RepositoryRecord,
  SnapshotGraph,
  SnapshotRecord,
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
