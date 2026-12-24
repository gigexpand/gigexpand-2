//! Tauri wiring: plugins, state, commands, engine lifecycle tied to the app.

use crate::commands::{self, AppState};
use crate::engine::{self, EngineConfig, EngineStatus, Notifier, Supervisor};
use crate::paths::AppPaths;
use crate::settings::SettingsStore;
use crate::{logging, ENGINE_STATUS_EVENT};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tauri::{Emitter, Manager, RunEvent};

/// Keeps the log writer alive until the process ends.
static LOG_GUARD: OnceLock<logging::LogGuard> = OnceLock::new();

/// Upper bound for stopping the engine when the app exits.
const EXIT_STOP_BUDGET: Duration = Duration::from_secs(15);

pub fn run() {
    let app = tauri::Builder::default()
        // Must be registered first: a second launch focuses the existing window and exits.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            setup(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::engine_status,
            commands::engine_start,
            commands::engine_stop,
            commands::engine_restart,
            commands::get_settings,
            commands::update_settings,
            commands::open_log_folder,
        ])
        .build(tauri::generate_context!())
        .expect("error while building the GigExpand app");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            stop_engine_on_exit(app);
        }
    });
}

fn setup(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let paths = AppPaths::resolve(app)?;
    let _ = LOG_GUARD.set(logging::init(&paths.log_dir));
    tracing::info!(
        version = %app.package_info().version,
        os = std::env::consts::OS,
        "GigExpand starting"
    );

    let store = SettingsStore::new(&paths.config_dir, paths.default_cache_dir());
    let loaded = store.load();
    if let Some(w) = &loaded.warning {
        tracing::warn!("{w}");
    }
    let settings = loaded.settings;

    let engine_binary = engine::locate_binary();
    let mut cfg = EngineConfig::new(
        engine_binary.clone(),
        paths.engine_config_file(),
        settings.cache_dir.clone(),
        paths.engine_log_file(),
    );
    if let Ok(level) = std::env::var("GIGEXPAND_ENGINE_LOG_LEVEL") {
        cfg.log_level = level;
    }

    let emitter = app.clone();
    let notifier: Notifier = Arc::new(move |status: &EngineStatus| {
        if let Err(e) = emitter.emit(ENGINE_STATUS_EVENT, status) {
            tracing::warn!("could not emit engine status: {e}");
        }
    });
    // The supervisor task runs on Tauri's Tokio runtime.
    let supervisor =
        tauri::async_runtime::block_on(async { Supervisor::spawn(cfg, Some(notifier)) });

    if settings.start_engine_on_launch {
        let sup = supervisor.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(e) = sup.start().await {
                tracing::error!("could not start engine: {e}");
            }
        });
    }

    app.manage(AppState {
        supervisor,
        store,
        settings: Mutex::new(settings),
        settings_warning: Mutex::new(loaded.warning),
        paths,
        engine_binary,
    });
    Ok(())
}

/// Always stop the engine before the process ends.
fn stop_engine_on_exit(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    tracing::info!("app exiting; stopping engine");
    let supervisor = state.supervisor.clone();
    let finished = tauri::async_runtime::block_on(async move {
        tokio::time::timeout(EXIT_STOP_BUDGET, supervisor.shutdown())
            .await
            .is_ok()
    });
    if !finished {
        // The supervisor kills the child on drop, and the OS-level safety nets
        // (PR_SET_PDEATHSIG / job object) cover the rest.
        tracing::error!("engine did not stop within {EXIT_STOP_BUDGET:?}");
    }
    tracing::info!("GigExpand stopped");
}
