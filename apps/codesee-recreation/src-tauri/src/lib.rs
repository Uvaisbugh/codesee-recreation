use codesee_core::db::Database;
use codesee_core::error::ApiError;
use codesee_core::indexer;
use codesee_core::jobs::JobRegistry;
use codesee_core::models::{
    AppSettings, DiagnosticEntry, DiagnosticLevel, JobInfo, RepositoryRecord, SnapshotGraph,
    SnapshotRecord, SymbolEntity,
};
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
