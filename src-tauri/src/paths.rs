//! Where GigExpand keeps its files. All locations come from Tauri's path
//! resolver, so they follow each platform's conventions (see docs/dev).

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppPaths {
    /// Settings (`settings.json`). Windows: `%APPDATA%\<identifier>`.
    pub config_dir: PathBuf,
    /// Engine configuration (`engine\rclone.conf`). Windows: `%APPDATA%\<identifier>`.
    pub data_dir: PathBuf,
    /// App and engine logs. Windows: `%LOCALAPPDATA%\<identifier>\logs`.
    pub log_dir: PathBuf,
    /// Parent of the default engine cache. Windows: `%LOCALAPPDATA%\<identifier>`.
    pub cache_root: PathBuf,
}

impl AppPaths {
    pub fn resolve(app: &tauri::AppHandle) -> tauri::Result<Self> {
        use tauri::Manager;
        let p = app.path();
        Ok(Self {
            config_dir: p.app_config_dir()?,
            data_dir: p.app_data_dir()?,
            log_dir: p.app_log_dir()?,
            cache_root: p.app_cache_dir()?,
        })
    }

    pub fn engine_config_file(&self) -> PathBuf {
        self.data_dir.join("engine").join("rclone.conf")
    }

    pub fn engine_log_file(&self) -> PathBuf {
        self.log_dir.join("engine.log")
    }

    pub fn default_cache_dir(&self) -> PathBuf {
        self.cache_root.join("engine-cache")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_paths_live_under_app_dirs() {
        let p = AppPaths {
            config_dir: "/c".into(),
            data_dir: "/d".into(),
            log_dir: "/l".into(),
            cache_root: "/k".into(),
        };
        assert_eq!(
            p.engine_config_file(),
            PathBuf::from("/d/engine/rclone.conf")
        );
        assert_eq!(p.engine_log_file(), PathBuf::from("/l/engine.log"));
        assert_eq!(p.default_cache_dir(), PathBuf::from("/k/engine-cache"));
    }
}
