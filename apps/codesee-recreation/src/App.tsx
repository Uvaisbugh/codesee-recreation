import { useEffect, useState } from "react";
import type {
  AppSettings,
  DiagnosticEntry,
  JobInfo,
  RepositoryRecord,
  SnapshotGraph,
  SymbolEntity,
} from "@codesee/shared-types";
import {
  addRepository,
  cancelJob,
  getAppSettings,
  getFileSymbols,
  getLatestSnapshot,
  getSnapshotGraph,
  indexRepository,
  listDiagnostics,
  listJobs,
  listRepositories,
  openRepository,
  pickRepositoryFolder,
  removeRepository,
  saveAppSettings,
} from "./ipc";

type NavTab = "repositories" | "workspace" | "diagnostics" | "settings";

function formatError(err: unknown): string {
  if (typeof err === "object" && err !== null && "message" in err) {
    return String((err as { message: unknown }).message);
  }
  return String(err);
}

export function App() {
  const [tab, setTab] = useState<NavTab>("repositories");
  const [repositories, setRepositories] = useState<RepositoryRecord[]>([]);
  const [activeRepo, setActiveRepo] = useState<RepositoryRecord | null>(null);
  const [diagnostics, setDiagnostics] = useState<DiagnosticEntry[]>([]);
  const [jobs, setJobs] = useState<JobInfo[]>([]);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [snapshotGraph, setSnapshotGraph] = useState<SnapshotGraph | null>(null);
  const [selectedFileId, setSelectedFileId] = useState<string | null>(null);
  const [fileSymbols, setFileSymbols] = useState<SymbolEntity[]>([]);
  const [indexing, setIndexing] = useState(false);
  const [pathInput, setPathInput] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function refreshAll() {
    try {
      const [repos, diag, jobList, appSettings] = await Promise.all([
        listRepositories(),
        listDiagnostics(50),
        listJobs(),
        getAppSettings(),
      ]);
      setRepositories(repos);
      setDiagnostics(diag);
      setJobs(jobList);
      setSettings(appSettings);
    } catch (err) {
      setError(formatError(err));
    }
  }

  useEffect(() => {
    void refreshAll();
  }, []);

  async function handleBrowseAndAdd() {
    setError(null);
    try {
      const picked = await pickRepositoryFolder();
      if (!picked) return;
      const created = await addRepository(picked);
      setActiveRepo(created);
      await refreshAll();
    } catch (err) {
      setError(formatError(err));
    }
  }

  async function handleAddFromInput(e: React.FormEvent) {
    e.preventDefault();
    if (!pathInput.trim()) return;
    setError(null);
    try {
      const created = await addRepository(pathInput);
      setPathInput("");
      setActiveRepo(created);
      await refreshAll();
    } catch (err) {
      setError(formatError(err));
    }
  }

  async function loadSnapshotForRepo(repoId: string) {
    const latest = await getLatestSnapshot(repoId);
    if (!latest) {
      setSnapshotGraph(null);
      setSelectedFileId(null);
      setFileSymbols([]);
      return;
    }
    const graph = await getSnapshotGraph(latest.id);
    setSnapshotGraph(graph);
    setSelectedFileId(null);
    setFileSymbols([]);
  }

  async function handleOpen(id: string) {
    setError(null);
    try {
      const opened = await openRepository(id);
      setActiveRepo(opened);
      setTab("workspace");
      await Promise.all([refreshAll(), loadSnapshotForRepo(opened.id)]);
    } catch (err) {
      setError(formatError(err));
      await refreshAll();
    }
  }

  async function handleRunIndex() {
    if (!activeRepo) return;
    setError(null);
    setIndexing(true);
    try {
      const snap = await indexRepository(activeRepo.id);
      const graph = await getSnapshotGraph(snap.id);
      setSnapshotGraph(graph);
      setSelectedFileId(null);
      setFileSymbols([]);
      await refreshAll();
    } catch (err) {
      setError(formatError(err));
    } finally {
      setIndexing(false);
    }
  }

  async function handleSelectFile(fileId: string) {
    if (!snapshotGraph) return;
    setSelectedFileId(fileId);
    try {
      const syms = await getFileSymbols(snapshotGraph.snapshot.id, fileId);
      setFileSymbols(syms);
    } catch (err) {
      setError(formatError(err));
    }
  }

  async function handleRemove(id: string) {
    setError(null);
    try {
      await removeRepository(id);
      if (activeRepo?.id === id) {
        setActiveRepo(null);
      }
      await refreshAll();
    } catch (err) {
      setError(formatError(err));
    }
  }

  async function handleSaveSettings(next: AppSettings) {
    setError(null);
    try {
      const saved = await saveAppSettings(next);
      setSettings(saved);
    } catch (err) {
      setError(formatError(err));
    }
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <h1>CodeAtlas</h1>
          <p>Local-first codebase explorer</p>
        </div>
        <nav className="nav" aria-label="Primary">
          <button
            type="button"
            className={tab === "repositories" ? "active" : ""}
            onClick={() => setTab("repositories")}
          >
            Repositories
          </button>
          <button
            type="button"
            className={tab === "workspace" ? "active" : ""}
            disabled={!activeRepo}
            onClick={() => setTab("workspace")}
          >
            Workspace
          </button>
          <button
            type="button"
            className={tab === "diagnostics" ? "active" : ""}
            onClick={() => {
              setTab("diagnostics");
              void refreshAll();
            }}
          >
            Jobs &amp; Diagnostics
          </button>
          <button
            type="button"
            className={tab === "settings" ? "active" : ""}
            onClick={() => setTab("settings")}
          >
            Settings
          </button>
        </nav>
      </aside>

      <main className="main-content">
        {error && (
          <div className="error-banner" role="alert">
            {error}
          </div>
        )}

        {tab === "repositories" && (
          <>
            <section className="panel">
              <h2>Add Local Repository</h2>
              <p className="muted">
                Repositories remain strictly local and are accessed read-only within their validated root.
              </p>
              <form className="row" onSubmit={handleAddFromInput}>
                <input
                  type="text"
                  value={pathInput}
                  onChange={(e) => setPathInput(e.target.value)}
                  placeholder="Enter local directory path (e.g. G:\proworks\my-repo)"
                  aria-label="Repository path"
                />
                <button type="submit" className="primary">
                  Add Path
                </button>
                <button type="button" className="secondary" onClick={handleBrowseAndAdd}>
                  Browse Folder
                </button>
              </form>
            </section>

            <section className="panel">
              <h2>Recent Repositories</h2>
              {repositories.length === 0 ? (
                <p className="muted">No repositories registered yet. Add a local folder above to begin.</p>
              ) : (
                <div className="repo-list">
                  {repositories.map((repo) => (
                    <div key={repo.id} className="repo-card">
                      <div>
                        <div className="row">
                          <strong>{repo.displayName}</strong>
                          <span className={`badge ${repo.status}`}>{repo.status}</span>
                        </div>
                        <div className="muted">{repo.canonicalPath}</div>
                      </div>
                      <div className="row">
                        <button
                          type="button"
                          className="primary"
                          onClick={() => handleOpen(repo.id)}
                        >
                          Open
                        </button>
                        <button
                          type="button"
                          className="danger"
                          onClick={() => handleRemove(repo.id)}
                        >
                          Remove
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}

        {tab === "workspace" && activeRepo && (
          <>
            <section className="panel">
              <div className="row" style={{ justifyContent: "space-between" }}>
                <div>
                  <h2 style={{ margin: 0 }}>{activeRepo.displayName}</h2>
                  <p className="muted" style={{ margin: "4px 0 0" }}>
                    {activeRepo.canonicalPath}
                  </p>
                </div>
                <button
                  type="button"
                  className="primary"
                  disabled={indexing}
                  onClick={() => void handleRunIndex()}
                >
                  {indexing ? "Indexing..." : snapshotGraph ? "Re-Index Repository" : "Index Repository"}
                </button>
              </div>
              {snapshotGraph ? (
                <p className="muted" style={{ marginTop: 12 }}>
                  Snapshot <strong>{snapshotGraph.snapshot.status}</strong> ·{" "}
                  {snapshotGraph.snapshot.fileCount} files ·{" "}
                  {snapshotGraph.snapshot.symbolCount} symbols ·{" "}
                  {snapshotGraph.snapshot.moduleCount} modules ·{" "}
                  {snapshotGraph.snapshot.edgeCount} edges (reused{" "}
                  {snapshotGraph.snapshot.reusedFiles}, reparsed{" "}
                  {snapshotGraph.snapshot.reparsedFiles})
                </p>
              ) : (
                <p className="muted" style={{ marginTop: 12 }}>
                  No indexed snapshot yet. Click &ldquo;Index Repository&rdquo; to scan and build
                  the canonical graph.
                </p>
              )}
            </section>

            {snapshotGraph && (
              <>
                <section className="panel">
                  <h3>Indexed Files ({snapshotGraph.files.length})</h3>
                  <div className="repo-list">
                    {snapshotGraph.files.slice(0, 100).map((f) => (
                      <div key={f.id} className="repo-card">
                        <div>
                          <strong>{f.relativePath}</strong>
                          <div className="muted">
                            {f.language} · {f.fileKind} · parse: {f.parseStatus}
                          </div>
                        </div>
                        <button
                          type="button"
                          className="secondary"
                          onClick={() => void handleSelectFile(f.id)}
                        >
                          {selectedFileId === f.id ? "Selected" : "Inspect Symbols"}
                        </button>
                      </div>
                    ))}
                  </div>
                </section>

                {selectedFileId && (
                  <section className="panel">
                    <h3>Symbols ({fileSymbols.length})</h3>
                    {fileSymbols.length === 0 ? (
                      <p className="muted">No symbols extracted for this file.</p>
                    ) : (
                      <div className="repo-list">
                        {fileSymbols.map((s) => (
                          <div key={s.id} className="repo-card">
                            <div>
                              <strong>{s.qualifiedName}</strong>{" "}
                              <span className="badge">{s.kind}</span>{" "}
                              <span className="badge">{s.visibility}</span>
                              <div className="muted">
                                Lines {s.startLine}–{s.endLine}
                                {s.signature ? ` · ${s.signature}` : ""}
                              </div>
                            </div>
                          </div>
                        ))}
                      </div>
                    )}
                  </section>
                )}

                <section className="panel">
                  <h3>Graph Edges ({snapshotGraph.edges.length})</h3>
                  <div className="repo-list">
                    {snapshotGraph.edges.slice(0, 100).map((edge) => {
                      const src = snapshotGraph.nodes.find((n) => n.id === edge.sourceNodeId);
                      const tgt = snapshotGraph.nodes.find((n) => n.id === edge.targetNodeId);
                      const ev = snapshotGraph.evidence.find((e) => e.id === edge.evidenceId);
                      return (
                        <div key={edge.id} className="repo-card">
                          <div>
                            <strong>{src?.label ?? edge.sourceNodeId}</strong>{" "}
                            <span className="badge">{edge.relationshipType}</span>{" "}
                            <strong>{tgt?.label ?? edge.targetNodeId}</strong>
                            <div className="muted">
                              Support: {edge.supportLevel}
                              {ev ? ` · Evidence: ${ev.evidenceKind} (lines ${ev.startLine}–${ev.endLine})` : ""}
                            </div>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </section>
              </>
            )}
          </>
        )}

        {tab === "diagnostics" && (
          <>
            <section className="panel">
              <h2>Background Jobs</h2>
              {jobs.length === 0 ? (
                <p className="muted">No active or recent background jobs.</p>
              ) : (
                <div className="repo-list">
                  {jobs.map((job) => (
                    <div key={job.id} className="repo-card">
                      <div>
                        <strong>{job.kind}</strong> <span className="badge">{job.status}</span>
                        <div className="muted">
                          {job.message} ({job.current}/{job.total})
                        </div>
                      </div>
                      {job.status === "running" && (
                        <button
                          type="button"
                          className="danger"
                          onClick={() => void cancelJob(job.id).then(refreshAll)}
                        >
                          Cancel
                        </button>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section className="panel">
              <h2>Diagnostics Log</h2>
              {diagnostics.length === 0 ? (
                <p className="muted">No diagnostics recorded.</p>
              ) : (
                <div className="repo-list">
                  {diagnostics.map((d) => (
                    <div key={d.id} className="repo-card">
                      <div>
                        <strong>[{d.level.toUpperCase()}]</strong> {d.subsystem} · {d.code}
                        <div>{d.message}</div>
                        <div className="muted">{d.timestamp}</div>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}

        {tab === "settings" && settings && (
          <section className="panel">
            <h2>Application Settings</h2>
            <div className="repo-list">
              <label className="row">
                <input
                  type="checkbox"
                  checked={settings.aiAssistantEnabled}
                  onChange={(e) =>
                    void handleSaveSettings({
                      ...settings,
                      aiAssistantEnabled: e.target.checked,
                    })
                  }
                />
                <span>Enable optional AI assistant (off by default, local-first)</span>
              </label>
              <label className="row">
                <input
                  type="checkbox"
                  checked={settings.telemetryEnabled}
                  onChange={(e) =>
                    void handleSaveSettings({
                      ...settings,
                      telemetryEnabled: e.target.checked,
                    })
                  }
                />
                <span>Enable local diagnostics telemetry</span>
              </label>
            </div>
          </section>
        )}
      </main>
    </div>
  );
}
