//! Storage engine (rclone) integration: process supervision, health checks, rc client.

pub mod backoff;
pub mod process;
pub mod rc;
pub mod state;
pub mod supervisor;

pub use state::EngineState;
pub use supervisor::{EngineConfig, EngineStatus, Notifier, Supervisor};

/// File name of the bundled engine next to the app executable.
pub fn sidecar_file_name() -> String {
    format!("rclone{}", std::env::consts::EXE_SUFFIX)
}

/// Locates the engine binary: `GIGEXPAND_ENGINE` (development / tests) or the
/// sidecar that Tauri installs next to the app executable.
pub fn locate_binary() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("GIGEXPAND_ENGINE").filter(|p| !p.is_empty()) {
        return p.into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join(sidecar_file_name())))
        .unwrap_or_else(|| sidecar_file_name().into())
}
