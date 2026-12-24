//! GigExpand desktop app (Tauri back end).

pub mod engine;
pub mod logging;
pub mod paths;
pub mod settings;

mod app;
mod commands;

/// Event emitted to the UI whenever the engine status changes. Payload: [`engine::EngineStatus`].
pub const ENGINE_STATUS_EVENT: &str = "engine-status";

pub use app::run;
