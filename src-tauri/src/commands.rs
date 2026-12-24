//! Tauri commands called by the UI.

use crate::engine::{EngineStatus, Supervisor};
use crate::paths::AppPaths;
use crate::settings::{FieldError, Settings, SettingsError, SettingsStore};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

/// Shared state managed by Tauri.
pub struct AppState {
    pub supervisor: Supervisor,
    pub store: SettingsStore,
    pub settings: Mutex<Settings>,
    pub settings_warning: Mutex<Option<String>>,
    pub paths: AppPaths,
    pub engine_binary: PathBuf,
}

/// Error returned to the UI.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: &'static str,
    pub message: String,
    pub fields: Vec<FieldError>,
}

impl CommandError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: Vec::new(),
        }
    }
}

impl From<crate::engine::supervisor::SupervisorError> for CommandError {
    fn from(e: crate::engine::supervisor::SupervisorError) -> Self {
        Self::new("engine", e.to_string())
    }
}

impl From<SettingsError> for CommandError {
    fn from(e: SettingsError) -> Self {
        match e {
            SettingsError::Invalid(fields) => Self {
                code: "invalid",
                message: "Some settings are not valid.".into(),
                fields,
            },
            other => Self::new("settings", other.to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub tauri_version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    pub settings_file: PathBuf,
    pub engine_binary: PathBuf,
    pub engine_log_file: PathBuf,
    pub settings_warning: Option<String>,
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle, state: State<'_, AppState>) -> AppInfo {
    let cfg = app.config();
    AppInfo {
        name: app.package_info().name.clone(),
        version: app.package_info().version.to_string(),
        identifier: cfg.identifier.clone(),
        tauri_version: tauri::VERSION,
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        config_dir: state.paths.config_dir.clone(),
        data_dir: state.paths.data_dir.clone(),
        log_dir: state.paths.log_dir.clone(),
        settings_file: state.store.path().to_path_buf(),
        engine_binary: state.engine_binary.clone(),
        engine_log_file: state.paths.engine_log_file(),
        settings_warning: state.settings_warning.lock().ok().and_then(|w| w.clone()),
    }
}

#[tauri::command]
pub fn engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.supervisor.status()
}

#[tauri::command]
pub async fn engine_start(state: State<'_, AppState>) -> Result<EngineStatus, CommandError> {
    state.supervisor.start().await?;
    Ok(state.supervisor.status())
}

#[tauri::command]
pub async fn engine_stop(state: State<'_, AppState>) -> Result<EngineStatus, CommandError> {
    state.supervisor.stop().await?;
    Ok(state.supervisor.status())
}

#[tauri::command]
pub async fn engine_restart(state: State<'_, AppState>) -> Result<EngineStatus, CommandError> {
    state.supervisor.restart().await?;
    Ok(state.supervisor.status())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, CommandError> {
    state
        .settings
        .lock()
        .map(|s| s.clone())
        .map_err(|_| CommandError::new("internal", "settings lock poisoned"))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsResult {
    pub settings: Settings,
    /// The change takes effect only after the engine is restarted.
    pub restart_required: bool,
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<UpdateSettingsResult, CommandError> {
    let saved = state.store.save(&settings)?;
    let previous = {
        let mut current = state
            .settings
            .lock()
            .map_err(|_| CommandError::new("internal", "settings lock poisoned"))?;
        std::mem::replace(&mut *current, saved.clone())
    };
    if let Ok(mut w) = state.settings_warning.lock() {
        *w = None;
    }
    let cache_changed = previous.cache_dir != saved.cache_dir;
    if cache_changed {
        state
            .supervisor
            .set_cache_dir(saved.cache_dir.clone())
            .await?;
    }
    tracing::info!(cache_changed, "settings updated");
    Ok(UpdateSettingsResult {
        restart_required: cache_changed && state.supervisor.status().state.has_process(),
        settings: saved,
    })
}

/// Opens the log folder in the system file manager and returns its path.
#[tauri::command]
pub fn open_log_folder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, CommandError> {
    use tauri_plugin_opener::OpenerExt;
    let dir = state.paths.log_dir.clone();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.display().to_string();
    app.opener()
        .open_path(path.clone(), None::<&str>)
        .map_err(|e| CommandError::new("open", format!("Could not open {path}: {e}")))?;
    Ok(path)
}
