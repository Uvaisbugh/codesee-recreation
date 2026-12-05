import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  useNodesState,
  type Edge,
  type Node,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import type {
  CodeMapRecord,
  FileDiffPreview,
  GitChangeComparison,
  MapItemPosition,
  MapProjection,
  NeighborItem,
  ProjectedEdge,
  ProjectedNode,
  RelationshipType,
  RepositoryRecord,
  SearchResultItem,
  SnapshotRecord,
  SourceSlice,
  SupportLevel,
  TourStepRecord,
} from "@codesee/shared-types";
import { GitChangesPanel } from "./GitChangesPanel";
import { TourPanel } from "./TourPanel";
import {
  deleteCodeMap,
  duplicateCodeMap,
  getNodeNeighbors,
  listCodeMaps,
  loadCodeMap,
  openInEditor,
  projectMap,
  readSourceFile,
  renameCodeMap,
  saveCodeMap,
  searchEntities,
  updateCodeMapLayout,
} from "./ipc";

interface MapWorkspaceProps {
  repository: RepositoryRecord;
  snapshot: SnapshotRecord | null;
  indexing: boolean;
  onRunIndex: () => Promise<void>;
  onError: (msg: string) => void;
}

const ALL_REL_TYPES: RelationshipType[] = [
  "imports",
  "exports",
  "extends",
  "implements",
  "depends_on",
];

const ALL_SUPPORT_LEVELS: SupportLevel[] = [
  "proven_static",
  "resolved_static",
  "heuristic",
];

export function MapWorkspace({
  repository,
  snapshot,
  indexing,
  onRunIndex,
  onError,
}: MapWorkspaceProps) {
  const [expandedModules, setExpandedModules] = useState<string[]>([]);
  const [expandedFiles, setExpandedFiles] = useState<string[]>([]);
  const [relFilters, setRelFilters] = useState<RelationshipType[]>(ALL_REL_TYPES);
  const [supFilters, setSupFilters] = useState<SupportLevel[]>(ALL_SUPPORT_LEVELS);
  const [projection, setProjection] = useState<MapProjection | null>(null);
  const [flowNodes, setFlowNodes, onNodesChange] = useNodesState<Node>([]);
  const [savedPositions, setSavedPositions] = useState<Record<string, { x: number; y: number }>>({});

  const [selectedNode, setSelectedNode] = useState<ProjectedNode | null>(null);
  const [selectedEdge, setSelectedEdge] = useState<ProjectedEdge | null>(null);
  const [neighbors, setNeighbors] = useState<NeighborItem[]>([]);
  const [sourceSlice, setSourceSlice] = useState<SourceSlice | null>(null);
  const [highlightLine, setHighlightLine] = useState<number | null>(null);

  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<SearchResultItem[]>([]);

  const [savedMaps, setSavedMaps] = useState<CodeMapRecord[]>([]);
  const [mapNameInput, setMapNameInput] = useState("");
  const [activeMap, setActiveMap] = useState<CodeMapRecord | null>(null);
  const [gitComparison, setGitComparison] = useState<GitChangeComparison | null>(null);
  const [diffPreview, setDiffPreview] = useState<FileDiffPreview | null>(null);

  const refreshSavedMaps = useCallback(async () => {
    try {
      const maps = await listCodeMaps(repository.id);
      setSavedMaps(maps);
    } catch (err) {
      onError(String(err));
    }
  }, [repository.id, onError]);

  useEffect(() => {
    void refreshSavedMaps();
  }, [refreshSavedMaps]);

  const loadProjection = useCallback(async () => {
    if (!snapshot) {
      setProjection(null);
      setFlowNodes([]);
      return;
    }
    try {
      const proj = await projectMap({
        snapshotId: snapshot.id,
        expandedModuleIds: expandedModules,
        expandedFileIds: expandedFiles,
        relationshipTypes: relFilters,
        supportLevels: supFilters,
        maxNodes: 150,
      });
      setProjection(proj);
    } catch (err) {
      onError(String(err));
    }
  }, [snapshot, expandedModules, expandedFiles, relFilters, supFilters, onError]);

  useEffect(() => {
    void loadProjection();
  }, [loadProjection]);

  const toggleModuleExpand = useCallback((entityId: string) => {
    setExpandedModules((prev) =>
      prev.includes(entityId) ? prev.filter((id) => id !== entityId) : [...prev, entityId]
    );
  }, []);

  const toggleFileExpand = useCallback((entityId: string) => {
    setExpandedFiles((prev) =>
      prev.includes(entityId) ? prev.filter((id) => id !== entityId) : [...prev, entityId]
    );
  }, []);

  // Sync projected nodes to React Flow nodes while preserving dragged/loaded positions.
  useEffect(() => {
    if (!projection) {
      setFlowNodes([]);
      return;
    }
    setFlowNodes((prev) => {
      const existingPos = new Map(prev.map((n) => [n.id, n.position]));
      const changedNodeIds = new Set<string>();
      if (gitComparison) {
        for (const f of gitComparison.files) {
          if (f.canonicalNodeId) changedNodeIds.add(f.canonicalNodeId);
        }
        for (const m of gitComparison.modules) {
          changedNodeIds.add(m.moduleNodeId);
        }
      }
      return projection.nodes.map((pn) => {
        const pos =
          savedPositions[`${pn.entityType}:${pn.entityId}`] ??
          existingPos.get(pn.id) ?? {
            x: pn.positionX,
            y: pn.positionY,
          };
        const canExpand =
          (pn.entityType === "module" || pn.entityType === "file") && pn.childCount > 0;
        const isChanged = changedNodeIds.has(pn.id);

        return {
          id: pn.id,
          position: pos,
          data: {
            label: (
              <div
                className={`rf-node rf-node-${pn.entityType}${isChanged ? " rf-node-changed" : ""}`}
              >
                <div className="rf-node-header">
                  <span className="rf-node-kind">
                    {pn.entityType}
                    {isChanged ? " · changed" : ""}
                  </span>
                  {canExpand && (
                    <button
                      type="button"
                      className="rf-expand-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        if (pn.entityType === "module") {
                          toggleModuleExpand(pn.entityId);
                        } else {
                          toggleFileExpand(pn.entityId);
                        }
                      }}
                    >
                      {pn.isExpanded ? "−" : `+${pn.childCount}`}
                    </button>
                  )}
                </div>
                <div className="rf-node-title">{pn.label}</div>
                {pn.subtitle && <div className="rf-node-sub">{pn.subtitle}</div>}
              </div>
            ),
          },
          style: {
            background: "transparent",
            border: "none",
            padding: 0,
          },
        };
      });
    });
  }, [projection, savedPositions, gitComparison, toggleModuleExpand, toggleFileExpand]);

  const flowEdges: Edge[] = useMemo(() => {
    if (!projection) return [];
    return projection.edges.map((pe) => ({
      id: pe.id,
      source: pe.sourceNodeId,
      target: pe.targetNodeId,
      label:
        pe.aggregatedCount > 1
          ? `${pe.relationshipType} (×${pe.aggregatedCount})`
          : pe.relationshipType,
      animated: false,
      style: {
        stroke: pe.supportLevel === "heuristic" ? "#f59e0b" : "#60a5fa",
        strokeDasharray: pe.supportLevel === "heuristic" ? "5 4" : undefined,
        strokeWidth: 1.5,
      },
      labelStyle: { fill: "#cbd5e1", fontSize: 11 },
      labelBgStyle: { fill: "#0f1419", fillOpacity: 0.85 },
    }));
  }, [projection]);

  async function inspectNode(pn: ProjectedNode) {
    setSelectedEdge(null);
    setSelectedNode(pn);
    setSourceSlice(null);
    setHighlightLine(pn.startLine ?? null);
    if (!snapshot) return;
    try {
      const [nbrs, slice] = await Promise.all([
        getNodeNeighbors(snapshot.id, pn.id),
        pn.filePath
          ? readSourceFile(repository.id, pn.filePath, pn.startLine ?? 1, 20)
          : Promise.resolve(null),
      ]);
      setNeighbors(nbrs);
      setSourceSlice(slice);
    } catch (err) {
      onError(String(err));
    }
  }

  async function inspectEdge(pe: ProjectedEdge) {
    setSelectedNode(null);
    setNeighbors([]);
    setSelectedEdge(pe);
    setHighlightLine(pe.startLine ?? null);
    if (pe.sourceFilePath) {
      try {
        const slice = await readSourceFile(
          repository.id,
          pe.sourceFilePath,
          pe.startLine ?? 1,
          15
        );
        setSourceSlice(slice);
      } catch (err) {
        onError(String(err));
      }
    } else {
      setSourceSlice(null);
    }
  }

  async function handleSearchChange(val: string) {
    setSearchQuery(val);
    if (!snapshot || !val.trim()) {
      setSearchResults([]);
      return;
    }
    try {
      const res = await searchEntities(snapshot.id, val, 20);
      setSearchResults(res);
    } catch (err) {
      onError(String(err));
    }
  }

  async function handleSelectSearchResult(item: SearchResultItem) {
    if (!projection) return;
    const match = projection.nodes.find((n) => n.id === item.nodeId);
    if (match) {
      await inspectNode(match);
      return;
    }
    if (item.filePath) {
      try {
        const slice = await readSourceFile(
          repository.id,
          item.filePath,
          item.startLine ?? 1,
          20
        );
        setSelectedNode(null);
        setSelectedEdge(null);
        setHighlightLine(item.startLine ?? 1);
        setSourceSlice(slice);
      } catch (err) {
        onError(String(err));
      }
    }
  }

  async function handleSaveMap(e: React.FormEvent) {
    e.preventDefault();
    if (!snapshot || !projection || !mapNameInput.trim()) return;
    try {
      const items: MapItemPosition[] = flowNodes.map((fn) => {
        const pn = projection.nodes.find((p) => p.id === fn.id);
        return {
          entityType: pn?.entityType ?? "unknown",
          entityId: pn?.entityId ?? fn.id,
          stableKey: pn?.stableKey ?? null,
          positionX: fn.position.x,
          positionY: fn.position.y,
          collapsed: pn ? !pn.isExpanded : false,
          pinned: true,
        };
      });
      const config = {
        expandedModuleIds: expandedModules,
        expandedFileIds: expandedFiles,
        viewportX: 0,
        viewportY: 0,
        viewportZoom: 1,
        relationshipTypes: relFilters,
        supportLevels: supFilters,
      };
      const saved = await saveCodeMap({
        repositoryId: repository.id,
        snapshotId: snapshot.id,
        name: mapNameInput.trim(),
        config,
        items,
      });
      setMapNameInput("");
      setActiveMap(saved);
      await refreshSavedMaps();
    } catch (err) {
      onError(String(err));
    }
  }

  async function handleLoadMap(mapId: string) {
    try {
      const loaded = await loadCodeMap(mapId);
      setActiveMap(loaded);
      setExpandedModules(loaded.config.expandedModuleIds);
      setExpandedFiles(loaded.config.expandedFileIds);
      if (loaded.config.relationshipTypes) {
        setRelFilters(loaded.config.relationshipTypes);
      }
      if (loaded.config.supportLevels) {
        setSupFilters(loaded.config.supportLevels);
      }
      const posMap: Record<string, { x: number; y: number }> = {};
      for (const item of loaded.items) {
        posMap[`${item.entityType}:${item.entityId}`] = {
          x: item.positionX,
          y: item.positionY,
        };
        if (item.stableKey) {
          posMap[`key:${item.stableKey}`] = { x: item.positionX, y: item.positionY };
        }
      }
      setSavedPositions(posMap);
    } catch (err) {
      onError(String(err));
    }
  }

  async function handleUpdateActiveMap() {
    if (!activeMap || !snapshot || !projection) return;
    try {
      const items: MapItemPosition[] = flowNodes.map((fn) => {
        const pn = projection.nodes.find((p) => p.id === fn.id);
        return {
          entityType: pn?.entityType ?? "unknown",
          entityId: pn?.entityId ?? fn.id,
          stableKey: pn?.stableKey ?? null,
          positionX: fn.position.x,
          positionY: fn.position.y,
          collapsed: pn ? !pn.isExpanded : false,
          pinned: true,
        };
      });
      const updated = await updateCodeMapLayout({
        mapId: activeMap.id,
        snapshotId: snapshot.id,
        config: {
          expandedModuleIds: expandedModules,
          expandedFileIds: expandedFiles,
          viewportX: 0,
          viewportY: 0,
          viewportZoom: 1,
          relationshipTypes: relFilters,
          supportLevels: supFilters,
        },
        items,
      });
      setActiveMap(updated);
      await refreshSavedMaps();
    } catch (err) {
      onError(String(err));
    }
  }

  function handleFocusTourStep(step: TourStepRecord) {
    const match = projection?.nodes.find((n) => n.stableKey === step.entityStableKey);
    if (match) {
      void inspectNode(match);
    } else if (step.filePath) {
      void readSourceFile(repository.id, step.filePath, step.startLine ?? 1, 20)
        .then((slice) => {
          setSelectedNode(null);
          setSelectedEdge(null);
          setHighlightLine(step.startLine ?? 1);
          setSourceSlice(slice);
        })
        .catch((e) => onError(String(e)));
    }
  }

  return (
    <div className="map-workspace">
      <header className="map-topbar">
        <div className="row">
          <strong>{repository.displayName}</strong>
          <span className="muted">{repository.canonicalPath}</span>
          {snapshot && (
            <span className="badge ready">
              {snapshot.status} · {snapshot.fileCount} files · {snapshot.symbolCount} symbols
            </span>
          )}
          {activeMap?.isStale && (
            <span className="badge missing">Loaded map is from an older snapshot</span>
          )}
        </div>
        <div className="row">
          {snapshot && (
            <form className="row" onSubmit={handleSaveMap}>
              <input
                type="text"
                placeholder="Map name..."
                value={mapNameInput}
                onChange={(e) => setMapNameInput(e.target.value)}
                style={{ minWidth: 150, padding: "6px 10px" }}
              />
              <button type="submit" className="secondary">
                Save Map
              </button>
            </form>
          )}
          <button
            type="button"
            className="primary"
            disabled={indexing}
            onClick={() => void onRunIndex()}
          >
            {indexing ? "Indexing..." : snapshot ? "Re-Index" : "Index Repository"}
          </button>
        </div>
      </header>

      {!snapshot ? (
        <div className="panel" style={{ margin: 24 }}>
          <h3>No Snapshot Indexed Yet</h3>
          <p className="muted">
            Click &ldquo;Index Repository&rdquo; in the top bar to scan files, extract TypeScript/JavaScript
            symbols, and generate an automatic architecture map.
          </p>
        </div>
      ) : (
        <div className="map-panes">
          <aside className="map-left-panel">
            <div className="panel-section">
              <h4>Search Entities</h4>
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => void handleSearchChange(e.target.value)}
                placeholder="Search modules, files, symbols..."
                style={{ width: "100%", minWidth: 0 }}
              />
              {searchResults.length > 0 && (
                <div className="mini-list">
                  {searchResults.map((r) => (
                    <button
                      key={r.nodeId}
                      type="button"
                      className="mini-list-item"
                      onClick={() => void handleSelectSearchResult(r)}
                    >
                      <span className="badge">{r.entityType}</span> {r.label}
                    </button>
                  ))}
                </div>
              )}
            </div>

            <div className="panel-section">
              <h4>Relationship Filters</h4>
              {ALL_REL_TYPES.map((rt) => (
                <label key={rt} className="filter-check">
                  <input
                    type="checkbox"
                    checked={relFilters.includes(rt)}
                    onChange={(e) =>
                      setRelFilters((prev) =>
                        e.target.checked ? [...prev, rt] : prev.filter((x) => x !== rt)
                      )
                    }
                  />
                  <span>{rt}</span>
                </label>
              ))}
            </div>

            <div className="panel-section">
              <h4>Support Level</h4>
              {ALL_SUPPORT_LEVELS.map((sl) => (
                <label key={sl} className="filter-check">
                  <input
                    type="checkbox"
                    checked={supFilters.includes(sl)}
                    onChange={(e) =>
                      setSupFilters((prev) =>
                        e.target.checked ? [...prev, sl] : prev.filter((x) => x !== sl)
                      )
                    }
                  />
                  <span>{sl}</span>
                </label>
              ))}
            </div>

            <div className="panel-section">
              <h4>Saved Maps ({savedMaps.length})</h4>
              {savedMaps.length === 0 ? (
                <p className="muted">No saved maps yet.</p>
              ) : (
                <div className="mini-list">
                  {savedMaps.map((m) => (
                    <div key={m.id} className="row" style={{ justifyContent: "space-between" }}>
                      <button
                        type="button"
                        className="mini-list-item"
                        style={{
                          flex: 1,
                          borderColor: activeMap?.id === m.id ? "var(--accent)" : undefined,
                        }}
                        onClick={() => void handleLoadMap(m.id)}
                      >
                        {m.name} {m.isStale ? "(stale)" : ""}
                      </button>
                      <button
                        type="button"
                        className="secondary"
                        title="Rename map"
                        onClick={() => {
                          const nextName = window.prompt("Rename map:", m.name);
                          if (nextName?.trim()) {
                            void renameCodeMap(m.id, nextName.trim()).then(refreshSavedMaps);
                          }
                        }}
                      >
                        ✎
                      </button>
                      <button
                        type="button"
                        className="secondary"
                        title="Duplicate map"
                        onClick={() =>
                          void duplicateCodeMap(m.id, `${m.name} (Copy)`).then(refreshSavedMaps)
                        }
                      >
                        ⧉
                      </button>
                      <button
                        type="button"
                        className="danger"
                        onClick={() => {
                          if (activeMap?.id === m.id) setActiveMap(null);
                          void deleteCodeMap(m.id).then(refreshSavedMaps);
                        }}
                      >
                        ×
                      </button>
                    </div>
                  ))}
                </div>
              )}
              {activeMap && (
                <button
                  type="button"
                  className="secondary"
                  style={{ width: "100%", marginTop: 6 }}
                  onClick={() => void handleUpdateActiveMap()}
                >
                  Update &ldquo;{activeMap.name}&rdquo; Layout
                </button>
              )}
            </div>

            <TourPanel
              repositoryId={repository.id}
              selectedNode={selectedNode}
              onFocusStep={handleFocusTourStep}
              onError={onError}
            />

            <GitChangesPanel
              repositoryId={repository.id}
              snapshotId={snapshot.id}
              onComparisonChange={setGitComparison}
              onSelectDiff={setDiffPreview}
              onError={onError}
            />
          </aside>

          <section className="map-canvas">
            <ReactFlow
              nodes={flowNodes}
              edges={flowEdges}
              onNodesChange={onNodesChange}
              onNodeClick={(_evt, node) => {
                const pn = projection?.nodes.find((n) => n.id === node.id);
                if (pn) void inspectNode(pn);
              }}
              onEdgeClick={(_evt, edge) => {
                const pe = projection?.edges.find((e) => e.id === edge.id);
                if (pe) void inspectEdge(pe);
              }}
              fitView
            >
              <Background color="#243040" gap={18} />
              <Controls />
              <MiniMap style={{ background: "#171e26" }} />
            </ReactFlow>
            <div className="map-legend">
              <span>Solid blue: static/resolved</span>
              <span>Dashed amber: heuristic</span>
              {projection?.truncated && (
                <span className="badge missing">
                  Showing {projection.nodes.length}/{projection.totalCanonicalNodes} nodes
                </span>
              )}
            </div>
          </section>

          <aside className="map-right-panel">
            {!selectedNode && !selectedEdge && !sourceSlice && (
              <p className="muted">
                Select a node or edge on the map to inspect its relationships, evidence, and source
                code.
              </p>
            )}

            {selectedNode && (
              <div className="panel-section">
                <div className="row" style={{ justifyContent: "space-between" }}>
                  <span className="badge">{selectedNode.entityType}</span>
                  {selectedNode.filePath && (
                    <button
                      type="button"
                      className="secondary"
                      onClick={() =>
                        void openInEditor(
                          repository.id,
                          selectedNode.filePath!,
                          selectedNode.startLine
                        )
                      }
                    >
                      Open in Editor
                    </button>
                  )}
                </div>
                <h3 style={{ margin: "8px 0 4px" }}>{selectedNode.label}</h3>
                {selectedNode.filePath && (
                  <div className="muted">
                    {selectedNode.filePath}
                    {selectedNode.startLine ? `:${selectedNode.startLine}` : ""}
                  </div>
                )}

                <h4 style={{ marginTop: 16 }}>Neighbors ({neighbors.length})</h4>
                {neighbors.length === 0 ? (
                  <p className="muted">No direct dependencies.</p>
                ) : (
                  <div className="mini-list">
                    {neighbors.map((nb, idx) => (
                      <div key={`${nb.nodeId}-${idx}`} className="mini-list-item">
                        <span className="badge">{nb.direction}</span>{" "}
                        <strong>{nb.label}</strong> ({nb.relationshipType})
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}

            {selectedEdge && (
              <div className="panel-section">
                <span className="badge">{selectedEdge.relationshipType}</span>{" "}
                <span className="badge">{selectedEdge.supportLevel}</span>
                <h4 style={{ marginTop: 10 }}>Evidence</h4>
                <div className="muted">
                  Kind: {selectedEdge.evidenceKind ?? "unknown"}
                  {selectedEdge.sourceFilePath && (
                    <div>
                      {selectedEdge.sourceFilePath}:{selectedEdge.startLine}–{selectedEdge.endLine}
                    </div>
                  )}
                </div>
                {selectedEdge.sourceFilePath && (
                  <button
                    type="button"
                    className="secondary"
                    style={{ marginTop: 8 }}
                    onClick={() =>
                      void openInEditor(
                        repository.id,
                        selectedEdge.sourceFilePath!,
                        selectedEdge.startLine
                      )
                    }
                  >
                    Open Evidence in Editor
                  </button>
                )}
              </div>
            )}

            {sourceSlice && (
              <div className="panel-section">
                <h4>
                  Source: {sourceSlice.relativePath} ({sourceSlice.startLine}–{sourceSlice.endLine})
                </h4>
                <pre className="source-preview">
                  {sourceSlice.lines.map((ln) => (
                    <div
                      key={ln.lineNumber}
                      className={ln.lineNumber === highlightLine ? "source-line highlight" : "source-line"}
                    >
                      <span className="line-num">{ln.lineNumber}</span>
                      <span>{ln.text}</span>
                    </div>
                  ))}
                </pre>
              </div>
            )}

            {diffPreview && (
              <div className="panel-section">
                <h4>
                  Diff: {diffPreview.relativePath} ({diffPreview.baseRef} → {diffPreview.targetRef})
                </h4>
                {diffPreview.isBinary ? (
                  <p className="muted">Binary file changed.</p>
                ) : (
                  <pre className="source-preview">{diffPreview.diffText || "No textual diff."}</pre>
                )}
              </div>
            )}
          </aside>
        </div>
      )}
    </div>
  );
}
