use std::collections::{BTreeMap, HashMap, HashSet};

use crate::db::Database;
use crate::error::CoreError;
use crate::models::{
    MapProjection, MapProjectionRequest, NeighborItem, ProjectedEdge, ProjectedNode,
    RelationshipType, SearchResultItem, SourceLine, SourceSlice, SupportLevel,
};
use crate::path_guard::{resolve_scoped_path, validate_repo_root};
use crate::scanner::detect_language_and_kind;

const DEFAULT_MAX_NODES: usize = 150;

pub fn project_repository_map(
    db: &Database,
    req: &MapProjectionRequest,
) -> Result<MapProjection, CoreError> {
    let graph = db.get_snapshot_graph(&req.snapshot_id)?;
    let symbols = db.get_snapshot_symbols(&req.snapshot_id)?;
    let max_nodes = req.max_nodes.unwrap_or(DEFAULT_MAX_NODES).max(10);

    let expanded_modules: HashSet<&str> = req.expanded_module_ids.iter().map(String::as_str).collect();
    let expanded_files: HashSet<&str> = req.expanded_file_ids.iter().map(String::as_str).collect();

    let rel_filter: Option<HashSet<&RelationshipType>> = req
        .relationship_types
        .as_ref()
        .map(|list| list.iter().collect());
    let sup_filter: Option<HashSet<&SupportLevel>> = req
        .support_levels
        .as_ref()
        .map(|list| list.iter().collect());

    let module_by_id: HashMap<&str, _> = graph.modules.iter().map(|m| (m.id.as_str(), m)).collect();
    let file_by_id: HashMap<&str, _> = graph.files.iter().map(|f| (f.id.as_str(), f)).collect();
    let symbol_by_id: HashMap<&str, _> = symbols.iter().map(|s| (s.id.as_str(), s)).collect();
    let evidence_by_id: HashMap<&str, _> = graph.evidence.iter().map(|e| (e.id.as_str(), e)).collect();
    let node_by_id: HashMap<&str, _> = graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    // Map containment: file_node_id -> module_node_id, symbol_node_id -> file_node_id
    let mut file_node_to_mod_node: HashMap<&str, &str> = HashMap::new();
    let mut sym_node_to_file_node: HashMap<&str, &str> = HashMap::new();
    let mut mod_child_counts: HashMap<&str, usize> = HashMap::new();
    let mut file_child_counts: HashMap<&str, usize> = HashMap::new();

    for edge in &graph.edges {
        if edge.relationship_type == RelationshipType::Contains {
            if let (Some(src), Some(tgt)) = (
                node_by_id.get(edge.source_node_id.as_str()),
                node_by_id.get(edge.target_node_id.as_str()),
            ) {
                if src.entity_type == "module" && tgt.entity_type == "file" {
                    file_node_to_mod_node.insert(tgt.id.as_str(), src.id.as_str());
                    *mod_child_counts.entry(src.id.as_str()).or_insert(0) += 1;
                } else if src.entity_type == "file" && tgt.entity_type == "symbol" {
                    sym_node_to_file_node.insert(tgt.id.as_str(), src.id.as_str());
                    *file_child_counts.entry(src.id.as_str()).or_insert(0) += 1;
                }
            }
        }
    }

    // Determine visible canonical nodes (respecting progressive expansion + max_nodes cap).
    let mut projected_nodes: Vec<ProjectedNode> = Vec::new();
    let mut visible_node_ids: HashSet<String> = HashSet::new();
    let mut truncated = false;

    // 1. Always start with module nodes (up to max_nodes).
    let module_nodes: Vec<_> = graph
        .nodes
        .iter()
        .filter(|n| n.entity_type == "module")
        .collect();

    for (idx, mn) in module_nodes.iter().enumerate() {
        if projected_nodes.len() >= max_nodes {
            truncated = true;
            break;
        }
        let mod_entity = module_by_id.get(mn.entity_id.as_str());
        let is_exp = expanded_modules.contains(mn.entity_id.as_str()) || expanded_modules.contains(mn.id.as_str());
        let col = (idx % 4) as f64;
        let row = (idx / 4) as f64;
        visible_node_ids.insert(mn.id.clone());
        projected_nodes.push(ProjectedNode {
            id: mn.id.clone(),
            entity_type: "module".to_string(),
            entity_id: mn.entity_id.clone(),
            stable_key: mod_entity
                .map(|m| m.stable_key.clone())
                .unwrap_or_else(|| mn.entity_id.clone()),
            label: mn.label.clone(),
            subtitle: mod_entity.map(|m| m.root_path.clone()),
            parent_node_id: None,
            is_expanded: is_exp,
            child_count: *mod_child_counts.get(mn.id.as_str()).unwrap_or(&0),
            position_x: 60.0 + col * 320.0,
            position_y: 60.0 + row * 220.0,
            file_path: None,
            start_line: None,
            end_line: None,
        });
    }

    // 2. Add files for expanded modules.
    let mut file_idx = 0usize;
    for fn_node in graph.nodes.iter().filter(|n| n.entity_type == "file") {
        let Some(&mod_node_id) = file_node_to_mod_node.get(fn_node.id.as_str()) else {
            continue;
        };
        let mod_entity_id = node_by_id
            .get(mod_node_id)
            .map(|n| n.entity_id.as_str())
            .unwrap_or("");
        if !expanded_modules.contains(mod_entity_id) && !expanded_modules.contains(mod_node_id) {
            continue;
        }
        if projected_nodes.len() >= max_nodes {
            truncated = true;
            break;
        }
        let file_ent = file_by_id.get(fn_node.entity_id.as_str());
        let is_exp = expanded_files.contains(fn_node.entity_id.as_str())
            || expanded_files.contains(fn_node.id.as_str());
        let col = (file_idx % 4) as f64;
        let row = (file_idx / 4) as f64;
        file_idx += 1;

        visible_node_ids.insert(fn_node.id.clone());
        projected_nodes.push(ProjectedNode {
            id: fn_node.id.clone(),
            entity_type: "file".to_string(),
            entity_id: fn_node.entity_id.clone(),
            stable_key: file_ent
                .map(|f| f.relative_path.clone())
                .unwrap_or_else(|| fn_node.label.clone()),
            label: fn_node
                .label
                .rsplit('/')
                .next()
                .unwrap_or(&fn_node.label)
                .to_string(),
            subtitle: file_ent.map(|f| format!("{} · {}", f.language, f.parse_status)),
            parent_node_id: Some(mod_node_id.to_string()),
            is_expanded: is_exp,
            child_count: *file_child_counts.get(fn_node.id.as_str()).unwrap_or(&0),
            position_x: 100.0 + col * 260.0,
            position_y: 340.0 + row * 130.0,
            file_path: file_ent.map(|f| f.relative_path.clone()),
            start_line: Some(1),
            end_line: Some(1),
        });
    }

    // 3. Add symbols for expanded files.
    let mut sym_idx = 0usize;
    for sn_node in graph.nodes.iter().filter(|n| n.entity_type == "symbol") {
        let Some(&file_node_id) = sym_node_to_file_node.get(sn_node.id.as_str()) else {
            continue;
        };
        let file_entity_id = node_by_id
            .get(file_node_id)
            .map(|n| n.entity_id.as_str())
            .unwrap_or("");
        if !expanded_files.contains(file_entity_id) && !expanded_files.contains(file_node_id) {
            continue;
        }
        if projected_nodes.len() >= max_nodes {
            truncated = true;
            break;
        }
        let sym_ent = symbol_by_id.get(sn_node.entity_id.as_str());
        let file_ent = sym_ent.and_then(|s| file_by_id.get(s.file_id.as_str()));
        let col = (sym_idx % 4) as f64;
        let row = (sym_idx / 4) as f64;
        sym_idx += 1;

        visible_node_ids.insert(sn_node.id.clone());
        projected_nodes.push(ProjectedNode {
            id: sn_node.id.clone(),
            entity_type: "symbol".to_string(),
            entity_id: sn_node.entity_id.clone(),
            stable_key: sym_ent
                .map(|s| s.stable_key.clone())
                .unwrap_or_else(|| sn_node.entity_id.clone()),
            label: sn_node.label.clone(),
            subtitle: sym_ent.map(|s| format!("{} · {}", s.kind, s.visibility)),
            parent_node_id: Some(file_node_id.to_string()),
            is_expanded: false,
            child_count: 0,
            position_x: 120.0 + col * 240.0,
            position_y: 560.0 + row * 100.0,
            file_path: file_ent.map(|f| f.relative_path.clone()),
            start_line: sym_ent.map(|s| s.start_line),
            end_line: sym_ent.map(|s| s.end_line),
        });
    }

    // Helper: resolve any canonical node ID to its visible representative node ID.
    fn resolve_rep(
        raw_id: &str,
        visible: &HashSet<String>,
        sym_to_file: &HashMap<&str, &str>,
        file_to_mod: &HashMap<&str, &str>,
    ) -> Option<String> {
        if visible.contains(raw_id) {
            return Some(raw_id.to_string());
        }
        if let Some(&f_node) = sym_to_file.get(raw_id) {
            if visible.contains(f_node) {
                return Some(f_node.to_string());
            }
            if let Some(&m_node) = file_to_mod.get(f_node) {
                if visible.contains(m_node) {
                    return Some(m_node.to_string());
                }
            }
        }
        if let Some(&m_node) = file_to_mod.get(raw_id) {
            if visible.contains(m_node) {
                return Some(m_node.to_string());
            }
        }
        None
    }

    // 4. Aggregate non-Contains edges between visible representatives (including external/unresolved).
    type EdgeKey = (String, String, String);
    let mut agg_edges: BTreeMap<EdgeKey, ProjectedEdge> = BTreeMap::new();
    let mut extra_nodes_to_add: Vec<ProjectedNode> = Vec::new();
    let mut extra_idx = 0usize;

    for edge in &graph.edges {
        if edge.relationship_type == RelationshipType::Contains {
            continue;
        }
        if let Some(ref rf) = rel_filter {
            if !rf.contains(&edge.relationship_type) {
                continue;
            }
        }
        if let Some(ref sf) = sup_filter {
            if !sf.contains(&edge.support_level) {
                continue;
            }
        }

        let Some(src_rep) = resolve_rep(
            &edge.source_node_id,
            &visible_node_ids,
            &sym_node_to_file_node,
            &file_node_to_mod_node,
        ) else {
            continue;
        };

        let tgt_rep = if let Some(rep) = resolve_rep(
            &edge.target_node_id,
            &visible_node_ids,
            &sym_node_to_file_node,
            &file_node_to_mod_node,
        ) {
            rep
        } else if let Some(tgt_node) = node_by_id.get(edge.target_node_id.as_str()) {
            if matches!(tgt_node.entity_type.as_str(), "external_package" | "unresolved") {
                if !visible_node_ids.contains(&tgt_node.id) {
                    if projected_nodes.len() + extra_nodes_to_add.len() >= max_nodes {
                        truncated = true;
                        continue;
                    }
                    visible_node_ids.insert(tgt_node.id.clone());
                    let col = (extra_idx % 4) as f64;
                    let row = (extra_idx / 4) as f64;
                    extra_idx += 1;
                    extra_nodes_to_add.push(ProjectedNode {
                        id: tgt_node.id.clone(),
                        entity_type: tgt_node.entity_type.clone(),
                        entity_id: tgt_node.entity_id.clone(),
                        stable_key: tgt_node.entity_id.clone(),
                        label: tgt_node.label.clone(),
                        subtitle: Some(tgt_node.entity_type.clone()),
                        parent_node_id: None,
                        is_expanded: false,
                        child_count: 0,
                        position_x: 820.0 + col * 220.0,
                        position_y: 60.0 + row * 110.0,
                        file_path: None,
                        start_line: None,
                        end_line: None,
                    });
                }
                tgt_node.id.clone()
            } else {
                continue;
            }
        } else {
            continue;
        };

        if src_rep == tgt_rep {
            continue;
        }

        let key = (
            src_rep.clone(),
            tgt_rep.clone(),
            edge.relationship_type.as_str().to_string(),
        );
        let ev = evidence_by_id.get(edge.evidence_id.as_str());
        let ev_file_path = ev
            .and_then(|e| file_by_id.get(e.file_id.as_str()))
            .map(|f| f.relative_path.clone());

        agg_edges
            .entry(key)
            .and_modify(|existing| {
                existing.aggregated_count += 1;
            })
            .or_insert_with(|| ProjectedEdge {
                id: edge.id.clone(),
                source_node_id: src_rep,
                target_node_id: tgt_rep,
                relationship_type: edge.relationship_type.clone(),
                support_level: edge.support_level.clone(),
                evidence_id: Some(edge.evidence_id.clone()),
                evidence_kind: ev.map(|e| e.evidence_kind.clone()),
                source_file_path: ev_file_path,
                start_line: ev.map(|e| e.start_line),
                end_line: ev.map(|e| e.end_line),
                aggregated_count: 1,
            });
    }

    projected_nodes.extend(extra_nodes_to_add);

    Ok(MapProjection {
        snapshot_id: req.snapshot_id.clone(),
        nodes: projected_nodes,
        edges: agg_edges.into_values().collect(),
        truncated,
        total_canonical_nodes: graph.nodes.len(),
    })
}

pub fn search_entities(
    db: &Database,
    snapshot_id: &str,
    query: &str,
    limit: usize,
) -> Result<Vec<SearchResultItem>, CoreError> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let graph = db.get_snapshot_graph(snapshot_id)?;
    let symbols = db.get_snapshot_symbols(snapshot_id)?;

    let file_by_id: HashMap<&str, _> = graph.files.iter().map(|f| (f.id.as_str(), f)).collect();
    let symbol_by_id: HashMap<&str, _> = symbols.iter().map(|s| (s.id.as_str(), s)).collect();

    let mut results = Vec::new();
    for node in &graph.nodes {
        if node.label.to_ascii_lowercase().contains(&q) {
            let (file_path, start_line) = match node.entity_type.as_str() {
                "file" => (
                    file_by_id
                        .get(node.entity_id.as_str())
                        .map(|f| f.relative_path.clone()),
                    Some(1),
                ),
                "symbol" => {
                    let sym = symbol_by_id.get(node.entity_id.as_str());
                    let fp = sym
                        .and_then(|s| file_by_id.get(s.file_id.as_str()))
                        .map(|f| f.relative_path.clone());
                    (fp, sym.map(|s| s.start_line))
                }
                _ => (None, None),
            };
            results.push(SearchResultItem {
                node_id: node.id.clone(),
                entity_type: node.entity_type.clone(),
                entity_id: node.entity_id.clone(),
                label: node.label.clone(),
                file_path,
                start_line,
            });
            if results.len() >= limit {
                break;
            }
        }
    }
    Ok(results)
}

pub fn get_node_neighbors(
    db: &Database,
    snapshot_id: &str,
    node_id: &str,
) -> Result<Vec<NeighborItem>, CoreError> {
    let graph = db.get_snapshot_graph(snapshot_id)?;
    let node_by_id: HashMap<&str, _> = graph.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut items = Vec::new();

    for edge in &graph.edges {
        if edge.relationship_type == RelationshipType::Contains {
            continue;
        }
        if edge.source_node_id == node_id {
            if let Some(tgt) = node_by_id.get(edge.target_node_id.as_str()) {
                items.push(NeighborItem {
                    node_id: tgt.id.clone(),
                    label: tgt.label.clone(),
                    entity_type: tgt.entity_type.clone(),
                    relationship_type: edge.relationship_type.clone(),
                    support_level: edge.support_level.clone(),
                    direction: "downstream".to_string(),
                });
            }
        } else if edge.target_node_id == node_id {
            if let Some(src) = node_by_id.get(edge.source_node_id.as_str()) {
                items.push(NeighborItem {
                    node_id: src.id.clone(),
                    label: src.label.clone(),
                    entity_type: src.entity_type.clone(),
                    relationship_type: edge.relationship_type.clone(),
                    support_level: edge.support_level.clone(),
                    direction: "upstream".to_string(),
                });
            }
        }
    }
    Ok(items)
}

pub fn read_scoped_source(
    db: &Database,
    repository_id: &str,
    relative_path: &str,
    center_line: Option<u32>,
    radius: u32,
) -> Result<SourceSlice, CoreError> {
    let repo = db.open_repository(repository_id)?;
    let root = validate_repo_root(&repo.canonical_path)?;
    let abs_file = resolve_scoped_path(&root, relative_path)?;
    if !abs_file.is_file() {
        return Err(CoreError::PathNotFound(relative_path.to_string()));
    }

    let content = std::fs::read_to_string(&abs_file)?;
    let all_lines: Vec<&str> = content.lines().collect();
    let total_lines = all_lines.len() as u32;

    let (start_line, end_line) = match center_line {
        Some(line) if total_lines > 0 => {
            let start = line.saturating_sub(radius).max(1);
            let end = (line + radius).min(total_lines);
            (start, end)
        }
        _ => (1, total_lines.min(400)),
    };

    let mut lines = Vec::new();
    if total_lines > 0 && start_line <= end_line {
        for ln in start_line..=end_line {
            if let Some(text) = all_lines.get((ln - 1) as usize) {
                lines.push(SourceLine {
                    line_number: ln,
                    text: (*text).to_string(),
                });
            }
        }
    }

    let (language, _) = detect_language_and_kind(relative_path);
    Ok(SourceSlice {
        relative_path: relative_path.to_string(),
        language: language.to_string(),
        total_lines,
        start_line,
        end_line,
        lines,
    })
}
