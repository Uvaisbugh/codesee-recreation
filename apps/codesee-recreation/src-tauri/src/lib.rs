use codesee_core::db::Database;
use codesee_core::error::ApiError;
use codesee_core::git_diff;
use codesee_core::graph_query;
use codesee_core::indexer;
use codesee_core::jobs::JobRegistry;
use codesee_core::models::{
    AppSettings, CodeMapRecord, DiagnosticEntry, DiagnosticLevel, FileDiffPreview,
    GitChangeComparison, GitRepoStatus, JobInfo, MapItemPosition, MapLayoutConfig, MapProjection,
    MapProjectionRequest, NeighborItem, RepositoryRecord, SearchResultItem, SnapshotGraph,
    SnapshotRecord, SourceSlice, SymbolEntity, TourProgressRecord, TourRecord,
};
use codesee_core::path_guard::{resolve_scoped_path, validate_repo_root};
use tauri::{Manager, State};

pub struct AppState {
    pub db: Database,
    pub jobs: JobRegistry,
}

#[tauri::command]
fn list_repositories(state: State<'_, AppState>) -> Result<Vec<RepositoryRecord>, ApiError> {
    state.db.list_repositories().map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn add_repository(
    state: State<'_, AppState>,
    path: String,
    display_name: Option<String>,
) -> Result<RepositoryRecord, ApiError> {
    let record = state
        .db
        .add_repository(&path, display_name.as_deref())
        .map_err(|e| {
            let _ = state.db.record_diagnostic(
                DiagnosticLevel::Warn,
                "repository",
                "ADD_REPOSITORY_FAILED",
                &e.to_string(),
                None,
            );
            ApiError::from(&e)
        })?;

    let _ = state.db.record_diagnostic(
        DiagnosticLevel::Info,
        "repository",
        "REPOSITORY_ADDED",
        &format!("Registered repository {}", record.display_name),
        Some(serde_json::json!({ "canonicalPath": record.canonical_path }).to_string()),
    );
    Ok(record)
}

#[tauri::command]
fn open_repository(state: State<'_, AppState>, id: String) -> Result<RepositoryRecord, ApiError> {
    state.db.open_repository(&id).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn remove_repository(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    state.db.remove_repository(&id).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_app_settings(state: State<'_, AppState>) -> Result<AppSettings, ApiError> {
    state.db.get_app_settings().map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn save_app_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, ApiError> {
    state
        .db
        .save_app_settings(&settings)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn list_diagnostics(state: State<'_, AppState>, limit: Option<usize>) -> Result<Vec<DiagnosticEntry>, ApiError> {
    state
        .db
        .list_diagnostics(limit.unwrap_or(50))
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn list_jobs(state: State<'_, AppState>) -> Result<Vec<JobInfo>, ApiError> {
    Ok(state.jobs.list_jobs())
}

#[tauri::command]
fn cancel_job(state: State<'_, AppState>, job_id: String) -> Result<JobInfo, ApiError> {
    state.jobs.cancel_job(&job_id).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn index_repository(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<SnapshotRecord, ApiError> {
    indexer::index_repository(&state.db, &state.jobs, &repository_id, None)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_latest_snapshot(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<Option<SnapshotRecord>, ApiError> {
    state
        .db
        .get_latest_good_snapshot(&repository_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_snapshot_graph(
    state: State<'_, AppState>,
    snapshot_id: String,
) -> Result<SnapshotGraph, ApiError> {
    state
        .db
        .get_snapshot_graph(&snapshot_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_file_symbols(
    state: State<'_, AppState>,
    snapshot_id: String,
    file_id: String,
) -> Result<Vec<SymbolEntity>, ApiError> {
    state
        .db
        .get_file_symbols(&snapshot_id, &file_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn project_map(
    state: State<'_, AppState>,
    request: MapProjectionRequest,
) -> Result<MapProjection, ApiError> {
    graph_query::project_repository_map(&state.db, &request).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn search_entities(
    state: State<'_, AppState>,
    snapshot_id: String,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SearchResultItem>, ApiError> {
    graph_query::search_entities(&state.db, &snapshot_id, &query, limit.unwrap_or(25))
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_node_neighbors(
    state: State<'_, AppState>,
    snapshot_id: String,
    node_id: String,
) -> Result<Vec<NeighborItem>, ApiError> {
    graph_query::get_node_neighbors(&state.db, &snapshot_id, &node_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn read_source_file(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    center_line: Option<u32>,
    radius: Option<u32>,
) -> Result<SourceSlice, ApiError> {
    graph_query::read_scoped_source(
        &state.db,
        &repository_id,
        &relative_path,
        center_line,
        radius.unwrap_or(25),
    )
    .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn open_in_editor(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    line: Option<u32>,
) -> Result<(), ApiError> {
    let repo = state
        .db
        .open_repository(&repository_id)
        .map_err(|e| ApiError::from(&e))?;
    let root = validate_repo_root(&repo.canonical_path).map_err(|e| ApiError::from(&e))?;
    let abs = resolve_scoped_path(&root, &relative_path).map_err(|e| ApiError::from(&e))?;
    let target = match line {
        Some(l) => format!("{}:{}", abs.to_string_lossy(), l),
        None => abs.to_string_lossy().to_string(),
    };

    #[cfg(target_os = "windows")]
    {
        let launched = std::process::Command::new("code.cmd")
            .args(["--goto", &target])
            .spawn();
        if launched.is_err() {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &abs.to_string_lossy()])
                .spawn();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("code")
            .args(["--goto", &target])
            .spawn();
    }
    Ok(())
}

#[tauri::command]
fn save_code_map(
    state: State<'_, AppState>,
    repository_id: String,
    snapshot_id: String,
    name: String,
    description: Option<String>,
    config: MapLayoutConfig,
    items: Vec<MapItemPosition>,
) -> Result<CodeMapRecord, ApiError> {
    state
        .db
        .save_code_map(
            &repository_id,
            &snapshot_id,
            &name,
            description.as_deref(),
            &config,
            &items,
        )
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn list_code_maps(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<Vec<CodeMapRecord>, ApiError> {
    state
        .db
        .list_code_maps(&repository_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn load_code_map(state: State<'_, AppState>, map_id: String) -> Result<CodeMapRecord, ApiError> {
    state
        .db
        .load_code_map(&map_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn delete_code_map(state: State<'_, AppState>, map_id: String) -> Result<(), ApiError> {
    state
        .db
        .delete_code_map(&map_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn rename_code_map(
    state: State<'_, AppState>,
    map_id: String,
    name: String,
    description: Option<String>,
) -> Result<CodeMapRecord, ApiError> {
    state
        .db
        .rename_code_map(&map_id, &name, description.as_deref())
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn duplicate_code_map(
    state: State<'_, AppState>,
    map_id: String,
    new_name: String,
) -> Result<CodeMapRecord, ApiError> {
    state
        .db
        .duplicate_code_map(&map_id, &new_name)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn update_code_map_layout(
    state: State<'_, AppState>,
    map_id: String,
    snapshot_id: String,
    config: MapLayoutConfig,
    items: Vec<MapItemPosition>,
) -> Result<CodeMapRecord, ApiError> {
    state
        .db
        .update_code_map_layout(&map_id, &snapshot_id, &config, &items)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn create_tour(
    state: State<'_, AppState>,
    repository_id: String,
    name: String,
    description: Option<String>,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .create_tour(&repository_id, &name, description.as_deref())
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn list_tours(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<Vec<TourRecord>, ApiError> {
    state
        .db
        .list_tours(&repository_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_tour(state: State<'_, AppState>, tour_id: String) -> Result<TourRecord, ApiError> {
    state.db.get_tour(&tour_id).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn rename_tour(
    state: State<'_, AppState>,
    tour_id: String,
    name: String,
    description: Option<String>,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .rename_tour(&tour_id, &name, description.as_deref())
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn duplicate_tour(
    state: State<'_, AppState>,
    tour_id: String,
    new_name: String,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .duplicate_tour(&tour_id, &new_name)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn delete_tour(state: State<'_, AppState>, tour_id: String) -> Result<(), ApiError> {
    state
        .db
        .delete_tour(&tour_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn add_tour_step(
    state: State<'_, AppState>,
    tour_id: String,
    entity_type: String,
    entity_stable_key: String,
    title: String,
    content_markdown: String,
    file_path: Option<String>,
    start_line: Option<u32>,
    end_line: Option<u32>,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .add_tour_step(
            &tour_id,
            &entity_type,
            &entity_stable_key,
            &title,
            &content_markdown,
            file_path.as_deref(),
            start_line,
            end_line,
        )
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn update_tour_step(
    state: State<'_, AppState>,
    tour_id: String,
    step_id: String,
    title: String,
    content_markdown: String,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .update_tour_step(&tour_id, &step_id, &title, &content_markdown)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn delete_tour_step(
    state: State<'_, AppState>,
    tour_id: String,
    step_id: String,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .delete_tour_step(&tour_id, &step_id)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn reorder_tour_steps(
    state: State<'_, AppState>,
    tour_id: String,
    ordered_step_ids: Vec<String>,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .reorder_tour_steps(&tour_id, &ordered_step_ids)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn repair_tour_step(
    state: State<'_, AppState>,
    tour_id: String,
    step_id: String,
    entity_type: String,
    entity_stable_key: String,
    file_path: Option<String>,
    start_line: Option<u32>,
    end_line: Option<u32>,
) -> Result<TourRecord, ApiError> {
    state
        .db
        .repair_tour_step(
            &tour_id,
            &step_id,
            &entity_type,
            &entity_stable_key,
            file_path.as_deref(),
            start_line,
            end_line,
        )
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn save_tour_progress(
    state: State<'_, AppState>,
    tour_id: String,
    last_step_id: Option<String>,
    completed_step_ids: Vec<String>,
) -> Result<TourProgressRecord, ApiError> {
    state
        .db
        .save_tour_progress(&tour_id, last_step_id.as_deref(), &completed_step_ids)
        .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_git_repo_status(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<GitRepoStatus, ApiError> {
    git_diff::get_git_repo_status(&state.db, &repository_id).map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn compare_git_refs(
    state: State<'_, AppState>,
    repository_id: String,
    snapshot_id: Option<String>,
    base_ref: String,
    target_ref: String,
) -> Result<GitChangeComparison, ApiError> {
    git_diff::compare_git_refs(
        &state.db,
        &repository_id,
        snapshot_id.as_deref(),
        &base_ref,
        &target_ref,
        None,
    )
    .map_err(|e| ApiError::from(&e))
}

#[tauri::command]
fn get_file_diff(
    state: State<'_, AppState>,
    repository_id: String,
    base_ref: String,
    target_ref: String,
    relative_path: String,
) -> Result<FileDiffPreview, ApiError> {
    git_diff::get_file_diff(
        &state.db,
        &repository_id,
        &base_ref,
        &target_ref,
        &relative_path,
    )
    .map_err(|e| ApiError::from(&e))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let db_path = app_data_dir.join("codesee_recreation.db");
            let db = Database::open(&db_path).expect("failed to initialize SQLite database");
            let _ = db.record_diagnostic(
                DiagnosticLevel::Info,
                "lifecycle",
                "APP_STARTED",
                "CodeAtlas desktop shell initialized",
                None,
            );
            app.manage(AppState {
                db,
                jobs: JobRegistry::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_repositories,
            add_repository,
            open_repository,
            remove_repository,
            get_app_settings,
            save_app_settings,
            list_diagnostics,
            list_jobs,
            cancel_job,
            index_repository,
            get_latest_snapshot,
            get_snapshot_graph,
            get_file_symbols,
            project_map,
            search_entities,
            get_node_neighbors,
            read_source_file,
            open_in_editor,
            save_code_map,
            list_code_maps,
            load_code_map,
            delete_code_map,
            rename_code_map,
            duplicate_code_map,
            update_code_map_layout,
            create_tour,
            list_tours,
            get_tour,
            rename_tour,
            duplicate_tour,
            delete_tour,
            add_tour_step,
            update_tour_step,
            delete_tour_step,
            reorder_tour_steps,
            repair_tour_step,
            save_tour_progress,
            get_git_repo_status,
            compare_git_refs,
            get_file_diff,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
