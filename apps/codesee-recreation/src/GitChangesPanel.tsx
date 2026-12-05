import { useEffect, useState } from "react";
import type {
  ChangedFileItem,
  FileDiffPreview,
  GitChangeComparison,
  GitRepoStatus,
} from "@codesee/shared-types";
import { compareGitRefs, getFileDiff, getGitRepoStatus } from "./ipc";

interface GitChangesPanelProps {
  repositoryId: string;
  snapshotId: string | null;
  onComparisonChange: (comparison: GitChangeComparison | null) => void;
  onSelectDiff: (diff: FileDiffPreview | null) => void;
  onError: (msg: string) => void;
}

export function GitChangesPanel({
  repositoryId,
  snapshotId,
  onComparisonChange,
  onSelectDiff,
  onError,
}: GitChangesPanelProps) {
  const [status, setStatus] = useState<GitRepoStatus | null>(null);
  const [baseRef, setBaseRef] = useState("HEAD");
  const [targetRef, setTargetRef] = useState("WORKING_TREE");
  const [comparison, setComparison] = useState<GitChangeComparison | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    void getGitRepoStatus(repositoryId)
      .then((s) => {
        setStatus(s);
        if (s.headRef) {
          setBaseRef(s.headRef);
        }
      })
      .catch((e) => onError(String(e)));
  }, [repositoryId, onError]);

  async function handleCompare(e: React.FormEvent) {
    e.preventDefault();
    setLoading(true);
    try {
      const res = await compareGitRefs({
        repositoryId,
        snapshotId,
        baseRef,
        targetRef,
      });
      setComparison(res);
      onComparisonChange(res);
    } catch (err) {
      onError(String(err));
    } finally {
      setLoading(false);
    }
  }

  async function handleInspectFileDiff(item: ChangedFileItem) {
    if (!comparison) return;
    try {
      const preview = await getFileDiff({
        repositoryId,
        baseRef: comparison.baseRef,
        targetRef: comparison.targetRef,
        relativePath: item.relativePath,
      });
      onSelectDiff(preview);
    } catch (err) {
      onError(String(err));
    }
  }

  if (!status) {
    return (
      <div className="panel-section">
        <h4>Git Changes</h4>
        <p className="muted">Loading Git status...</p>
      </div>
    );
  }

  if (!status.isGitRepo) {
    return (
      <div className="panel-section">
        <h4>Git Changes</h4>
        <p className="muted">This directory is not a Git repository.</p>
      </div>
    );
  }

  return (
    <div className="panel-section">
      <h4>Git Changes</h4>
      <div className="muted" style={{ marginBottom: 8 }}>
        HEAD: <strong>{status.headRef ?? status.headOid ?? "detached"}</strong>
        {status.dirtyCount > 0 ? ` · ${status.dirtyCount} dirty` : " · clean"}
        {status.isShallow && " · shallow clone"}
      </div>

      <form onSubmit={handleCompare} className="mini-list">
        <label className="muted">Base ref</label>
        <input
          type="text"
          list="git-refs-list"
          value={baseRef}
          onChange={(e) => setBaseRef(e.target.value)}
          style={{ width: "100%", minWidth: 0, padding: "5px 8px" }}
        />
        <label className="muted">Target ref</label>
        <input
          type="text"
          list="git-refs-list"
          value={targetRef}
          onChange={(e) => setTargetRef(e.target.value)}
          style={{ width: "100%", minWidth: 0, padding: "5px 8px" }}
        />
        <datalist id="git-refs-list">
          <option value="WORKING_TREE" />
          <option value="HEAD" />
          {status.refs.map((r) => (
            <option key={`${r.refKind}-${r.name}`} value={r.name} />
          ))}
        </datalist>
        <div className="row">
          <button type="submit" className="secondary" disabled={loading} style={{ flex: 1 }}>
            {loading ? "Comparing..." : "Compare"}
          </button>
          {comparison && (
            <button
              type="button"
              className="secondary"
              onClick={() => {
                setComparison(null);
                onComparisonChange(null);
                onSelectDiff(null);
              }}
            >
              Clear
            </button>
          )}
        </div>
      </form>

      {comparison && (
        <div className="mini-list" style={{ marginTop: 8 }}>
          <div className="muted">
            {comparison.files.length} changed files across {comparison.modules.length} modules
          </div>
          {comparison.files.slice(0, 40).map((f) => (
            <button
              key={`${f.changeKind}-${f.relativePath}`}
              type="button"
              className="mini-list-item"
              onClick={() => void handleInspectFileDiff(f)}
            >
              <span className="badge">{f.changeKind}</span> {f.relativePath}
              {f.isBinary ? " (binary)" : ""}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
