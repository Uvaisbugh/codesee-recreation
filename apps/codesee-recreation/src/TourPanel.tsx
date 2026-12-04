import { useCallback, useEffect, useState } from "react";
import type { ProjectedNode, TourRecord, TourStepRecord } from "@codesee/shared-types";
import {
  addTourStep,
  createTour,
  deleteTour,
  deleteTourStep,
  duplicateTour,
  listTours,
  reorderTourSteps,
  repairTourStep,
  saveTourProgress,
} from "./ipc";

interface TourPanelProps {
  repositoryId: string;
  selectedNode: ProjectedNode | null;
  onFocusStep: (step: TourStepRecord) => void;
  onError: (msg: string) => void;
}

export function TourPanel({
  repositoryId,
  selectedNode,
  onFocusStep,
  onError,
}: TourPanelProps) {
  const [tours, setTours] = useState<TourRecord[]>([]);
  const [activeTour, setActiveTour] = useState<TourRecord | null>(null);
  const [newTourName, setNewTourName] = useState("");
  const [stepTitle, setStepTitle] = useState("");
  const [stepBody, setStepBody] = useState("");
  const [activeStepIdx, setActiveStepIdx] = useState<number>(0);
  const [playing, setPlaying] = useState(false);

  const refreshTours = useCallback(async () => {
    try {
      const list = await listTours(repositoryId);
      setTours(list);
      if (activeTour) {
        const updated = list.find((t) => t.id === activeTour.id) ?? null;
        setActiveTour(updated);
      }
    } catch (err) {
      onError(String(err));
    }
  }, [repositoryId, activeTour, onError]);

  useEffect(() => {
    void listTours(repositoryId).then(setTours).catch((e) => onError(String(e)));
  }, [repositoryId, onError]);

  useEffect(() => {
    if (!playing || !activeTour || activeTour.steps.length === 0) return;
    const timer = window.setInterval(() => {
      setActiveStepIdx((prev) => {
        const next = prev + 1;
        if (next >= activeTour.steps.length) {
          setPlaying(false);
          return prev;
        }
        const step = activeTour.steps[next];
        if (step) {
          onFocusStep(step);
          const completed = new Set(activeTour.progress?.completedStepIds ?? []);
          completed.add(step.id);
          void saveTourProgress(activeTour.id, step.id, Array.from(completed));
        }
        return next;
      });
    }, 3500);
    return () => window.clearInterval(timer);
  }, [playing, activeTour, onFocusStep]);

  async function handleCreateTour(e: React.FormEvent) {
    e.preventDefault();
    if (!newTourName.trim()) return;
    try {
      const created = await createTour(repositoryId, newTourName.trim());
      setNewTourName("");
      setActiveTour(created);
      setActiveStepIdx(0);
      await refreshTours();
    } catch (err) {
      onError(String(err));
    }
  }

  async function handleAddSelectedNodeAsStep(e: React.FormEvent) {
    e.preventDefault();
    if (!activeTour || !selectedNode) return;
    try {
      const updated = await addTourStep({
        tourId: activeTour.id,
        entityType: selectedNode.entityType,
        entityStableKey: selectedNode.stableKey,
        title: stepTitle.trim() || selectedNode.label,
        contentMarkdown: stepBody.trim() || `Inspect \`${selectedNode.label}\`.`,
        filePath: selectedNode.filePath,
        startLine: selectedNode.startLine,
        endLine: selectedNode.endLine,
      });
      setStepTitle("");
      setStepBody("");
      setActiveTour(updated);
      await refreshTours();
    } catch (err) {
      onError(String(err));
    }
  }

  async function goToStep(idx: number) {
    if (!activeTour || idx < 0 || idx >= activeTour.steps.length) return;
    setActiveStepIdx(idx);
    const step = activeTour.steps[idx];
    onFocusStep(step);
    const completed = new Set(activeTour.progress?.completedStepIds ?? []);
    completed.add(step.id);
    try {
      const prog = await saveTourProgress(activeTour.id, step.id, Array.from(completed));
      setActiveTour({ ...activeTour, progress: prog });
    } catch (err) {
      onError(String(err));
    }
  }

  function handleResumeTour(tour: TourRecord) {
    setActiveTour(tour);
    setPlaying(false);
    const lastId = tour.progress?.lastStepId;
    const idx = lastId ? Math.max(0, tour.steps.findIndex((s) => s.id === lastId)) : 0;
    setActiveStepIdx(idx);
    if (tour.steps[idx]) {
      onFocusStep(tour.steps[idx]);
    }
  }

  async function moveStep(idx: number, delta: -1 | 1) {
    if (!activeTour) return;
    const target = idx + delta;
    if (target < 0 || target >= activeTour.steps.length) return;
    const ids = activeTour.steps.map((s) => s.id);
    const [moved] = ids.splice(idx, 1);
    ids.splice(target, 0, moved);
    try {
      const updated = await reorderTourSteps(activeTour.id, ids);
      setActiveTour(updated);
    } catch (err) {
      onError(String(err));
    }
  }

  async function handleRepairWithSelected(step: TourStepRecord) {
    if (!activeTour || !selectedNode) return;
    try {
      const updated = await repairTourStep({
        tourId: activeTour.id,
        stepId: step.id,
        entityType: selectedNode.entityType,
        entityStableKey: selectedNode.stableKey,
        filePath: selectedNode.filePath,
        startLine: selectedNode.startLine,
        endLine: selectedNode.endLine,
      });
      setActiveTour(updated);
      await refreshTours();
    } catch (err) {
      onError(String(err));
    }
  }

  return (
    <div className="panel-section">
      <h4>Onboarding Tours ({tours.length})</h4>
      <form className="row" onSubmit={handleCreateTour}>
        <input
          type="text"
          value={newTourName}
          onChange={(e) => setNewTourName(e.target.value)}
          placeholder="New tour name..."
          style={{ minWidth: 0, width: "100%" }}
        />
        <button type="submit" className="secondary" style={{ width: "100%" }}>
          Create Tour
        </button>
      </form>

      <div className="mini-list">
        {tours.map((t) => (
          <div key={t.id} className="row" style={{ justifyContent: "space-between" }}>
            <button
              type="button"
              className="mini-list-item"
              style={{ flex: 1 }}
              onClick={() => handleResumeTour(t)}
            >
              {t.name} ({t.steps.length} stops)
            </button>
            <button
              type="button"
              className="secondary"
              title="Duplicate tour"
              onClick={() => void duplicateTour(t.id, `${t.name} (Copy)`).then(refreshTours)}
            >
              ⧉
            </button>
            <button
              type="button"
              className="danger"
              title="Delete tour"
              onClick={() => {
                if (activeTour?.id === t.id) setActiveTour(null);
                void deleteTour(t.id).then(refreshTours);
              }}
            >
              ×
            </button>
          </div>
        ))}
      </div>

      {activeTour && (
        <div style={{ marginTop: 12, borderTop: "1px solid var(--border)", paddingTop: 10 }}>
          <div className="row" style={{ justifyContent: "space-between" }}>
            <strong>{activeTour.name}</strong>
            <div className="row">
              <button
                type="button"
                className="secondary"
                disabled={activeStepIdx <= 0}
                onClick={() => void goToStep(activeStepIdx - 1)}
              >
                Prev
              </button>
              <button
                type="button"
                className="secondary"
                onClick={() => setPlaying((p) => !p)}
              >
                {playing ? "Pause" : "Play"}
              </button>
              <button
                type="button"
                className="secondary"
                disabled={activeStepIdx >= activeTour.steps.length - 1}
                onClick={() => void goToStep(activeStepIdx + 1)}
              >
                Next
              </button>
            </div>
          </div>

          {activeTour.steps[activeStepIdx] && (
            <div className="panel" style={{ marginTop: 8, padding: 10 }}>
              <div className="row" style={{ justifyContent: "space-between" }}>
                <strong>
                  Stop {activeStepIdx + 1}/{activeTour.steps.length}:{" "}
                  {activeTour.steps[activeStepIdx].title}
                </strong>
                {activeTour.steps[activeStepIdx].isStale && (
                  <span className="badge missing">Stale entity</span>
                )}
              </div>
              <p className="muted" style={{ margin: "6px 0" }}>
                {activeTour.steps[activeStepIdx].contentMarkdown}
              </p>
              {activeTour.steps[activeStepIdx].isStale && selectedNode && (
                <button
                  type="button"
                  className="secondary"
                  onClick={() => void handleRepairWithSelected(activeTour.steps[activeStepIdx])}
                >
                  Repair with &ldquo;{selectedNode.label}&rdquo;
                </button>
              )}
            </div>
          )}

          <div className="mini-list">
            {activeTour.steps.map((s, idx) => (
              <div key={s.id} className="row" style={{ justifyContent: "space-between" }}>
                <button
                  type="button"
                  className="mini-list-item"
                  style={{
                    flex: 1,
                    borderColor: idx === activeStepIdx ? "var(--accent)" : undefined,
                  }}
                  onClick={() => void goToStep(idx)}
                >
                  {idx + 1}. {s.title} {s.isStale ? "(stale)" : ""}
                </button>
                <button type="button" className="secondary" onClick={() => void moveStep(idx, -1)}>
                  ↑
                </button>
                <button type="button" className="secondary" onClick={() => void moveStep(idx, 1)}>
                  ↓
                </button>
                <button
                  type="button"
                  className="danger"
                  onClick={() =>
                    void deleteTourStep(activeTour.id, s.id).then((u) => {
                      setActiveTour(u);
                      return refreshTours();
                    })
                  }
                >
                  ×
                </button>
              </div>
            ))}
          </div>

          {selectedNode && (
            <form onSubmit={handleAddSelectedNodeAsStep} style={{ marginTop: 10 }}>
              <input
                type="text"
                placeholder={`Stop title (${selectedNode.label})`}
                value={stepTitle}
                onChange={(e) => setStepTitle(e.target.value)}
                style={{ width: "100%", minWidth: 0, marginBottom: 4 }}
              />
              <input
                type="text"
                placeholder="Explanation (Markdown)..."
                value={stepBody}
                onChange={(e) => setStepBody(e.target.value)}
                style={{ width: "100%", minWidth: 0, marginBottom: 4 }}
              />
              <button type="submit" className="primary" style={{ width: "100%" }}>
                Add &ldquo;{selectedNode.label}&rdquo; to Tour
              </button>
            </form>
          )}
        </div>
      )}
    </div>
  );
}
