//! User settings: a JSON file in the app config directory.
//!
//! * `schemaVersion` + [`migrate`] let later versions change the format.
//! * Missing fields take their default, unknown fields are ignored.
//! * Every save is validated and written atomically (temp file + rename).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Current settings format.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const SETTINGS_FILE_NAME: &str = "settings.json";

pub const MIN_CHUNK_SIZE_MIB: u64 = 16;
pub const MAX_CHUNK_SIZE_MIB: u64 = 4096;
pub const MAX_CACHE_SIZE_GIB: u64 = 4096;
pub const MAX_LABEL_LEN: usize = 32;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    /// Drive letter for the mounted drive (used from P1-I4). D–Z.
    pub drive_letter: String,
    /// Volume label shown in File Explorer.
    pub drive_label: String,
    /// Chunk size and split threshold, in MiB (plan section 4.2; used from P2-I2).
    pub chunk_size_mib: u64,
    /// Engine cache directory (passed to the engine as `--cache-dir`).
    pub cache_dir: PathBuf,
    /// Upper limit for the local file cache, in GiB (used from P1-I4 / P2-I3).
    pub cache_max_size_gib: u64,
    /// Start the engine automatically when the app starts.
    pub start_engine_on_launch: bool,
}

impl Settings {
    pub fn defaults(default_cache_dir: &Path) -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            drive_letter: "G".into(),
            drive_label: "GigExpand".into(),
            chunk_size_mib: 256,
            cache_dir: default_cache_dir.to_path_buf(),
            cache_max_size_gib: 10,
            start_engine_on_launch: true,
        }
    }

    /// Trims text and upper-cases the drive letter (accepts "g" or "g:").
    pub fn normalized(mut self) -> Self {
        self.drive_letter = self
            .drive_letter
            .trim()
            .trim_end_matches(':')
            .to_ascii_uppercase();
        self.drive_label = self.drive_label.trim().to_string();
        self
    }

    /// Checks every field; returns all problems at once.
    pub fn validate(&self) -> Result<(), Vec<FieldError>> {
        let mut errs = Vec::new();
        let mut err = |field: &str, message: String| {
            errs.push(FieldError {
                field: field.into(),
                message,
            })
        };

        let mut letters = self.drive_letter.chars();
        match (letters.next(), letters.next()) {
            (Some(c), None) if c.is_ascii_uppercase() && c >= 'D' => {}
            _ => err("driveLetter", "Choose a drive letter from D to Z.".into()),
        }

        let label = &self.drive_label;
        if label.is_empty() {
            err("driveLabel", "Enter a drive name.".into());
        } else if label.chars().count() > MAX_LABEL_LEN {
            err(
                "driveLabel",
                format!("Use at most {MAX_LABEL_LEN} characters."),
            );
        } else if label
            .chars()
            .any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c))
        {
            err(
                "driveLabel",
                r#"The drive name can't contain \ / : * ? " < > |"#.into(),
            );
        }

        if !(MIN_CHUNK_SIZE_MIB..=MAX_CHUNK_SIZE_MIB).contains(&self.chunk_size_mib) {
            err(
                "chunkSizeMib",
                format!("Use a chunk size from {MIN_CHUNK_SIZE_MIB} to {MAX_CHUNK_SIZE_MIB} MiB."),
            );
        }

        if self.cache_dir.as_os_str().is_empty() || !self.cache_dir.is_absolute() {
            err("cacheDir", "Enter a full folder path for the cache.".into());
        }

        if !(1..=MAX_CACHE_SIZE_GIB).contains(&self.cache_max_size_gib) {
            err(
                "cacheMaxSizeGib",
                format!("Use a cache size from 1 to {MAX_CACHE_SIZE_GIB} GiB."),
            );
        }

        if self.schema_version != CURRENT_SCHEMA_VERSION {
            err(
                "schemaVersion",
                format!("Expected schema version {CURRENT_SCHEMA_VERSION}."),
            );
        }

        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("settings file could not be read or written: {0}")]
    Io(#[from] io::Error),
    #[error("settings file is not valid: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("settings file was written by a newer GigExpand (schema {found}, this version understands {CURRENT_SCHEMA_VERSION})")]
    FutureVersion { found: u64 },
    #[error("invalid settings")]
    Invalid(Vec<FieldError>),
}

type Migration = fn(&mut Map<String, Value>);

/// `MIGRATIONS[n]` upgrades schema `n` to `n + 1`.
const MIGRATIONS: [Migration; CURRENT_SCHEMA_VERSION as usize] = [migrate_v0_to_v1];

/// v0 = a file without `schemaVersion` (hand-written or from a pre-release build).
/// It may use a lower-case drive letter with a colon ("g:").
fn migrate_v0_to_v1(obj: &mut Map<String, Value>) {
    if let Some(Value::String(letter)) = obj.get_mut("driveLetter") {
        *letter = letter.trim().trim_end_matches(':').to_ascii_uppercase();
    }
}

/// Brings a parsed settings document up to [`CURRENT_SCHEMA_VERSION`].
pub fn migrate(mut value: Value) -> Result<Value, SettingsError> {
    let obj = value.as_object_mut().ok_or_else(|| {
        SettingsError::Parse(serde::de::Error::custom("settings must be a JSON object"))
    })?;
    let mut version = obj
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if version > u64::from(CURRENT_SCHEMA_VERSION) {
        return Err(SettingsError::FutureVersion { found: version });
    }
    while version < u64::from(CURRENT_SCHEMA_VERSION) {
        MIGRATIONS[version as usize](obj);
        version += 1;
        obj.insert("schemaVersion".into(), Value::from(version));
    }
    Ok(value)
}

/// Parses settings JSON: migrate, then fill missing fields from the defaults.
pub fn parse(text: &str, default_cache_dir: &Path) -> Result<Settings, SettingsError> {
    let value = migrate(serde_json::from_str::<Value>(text)?)?;
    let mut merged = serde_json::to_value(Settings::defaults(default_cache_dir))?;
    if let (Some(base), Some(file)) = (merged.as_object_mut(), value.as_object()) {
        for (k, v) in file {
            if base.contains_key(k) {
                base.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(serde_json::from_value::<Settings>(merged)?.normalized())
}

/// Writes `bytes` to `path` atomically: a reader sees either the old or the new
/// content, never a partial file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?
        .to_string_lossy();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));

    let result = (|| {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        // On Windows, std's rename replaces an existing file (MoveFileExW with REPLACE_EXISTING).
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
        return result;
    }
    #[cfg(unix)]
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all(); // make the rename itself durable
    }
    Ok(())
}

/// Result of loading settings.
#[derive(Debug)]
pub struct Loaded {
    pub settings: Settings,
    /// Set when the file could not be used and defaults were applied instead.
    pub warning: Option<String>,
}

/// Reads and writes the settings file.
#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
    default_cache_dir: PathBuf,
}

impl SettingsStore {
    pub fn new(config_dir: &Path, default_cache_dir: PathBuf) -> Self {
        Self {
            path: config_dir.join(SETTINGS_FILE_NAME),
            default_cache_dir,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn defaults(&self) -> Settings {
        Settings::defaults(&self.default_cache_dir)
    }

    /// Loads the settings. Never fails: a missing file gives the defaults; a
    /// corrupt or invalid file is kept as `settings.json.corrupt` and defaults
    /// are used; a file from a newer version is left untouched.
    pub fn load(&self) -> Loaded {
        let text = match fs::read_to_string(&self.path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Loaded {
                    settings: self.defaults(),
                    warning: None,
                }
            }
            Err(e) => {
                return Loaded {
                    settings: self.defaults(),
                    warning: Some(format!("Could not read settings, using defaults: {e}")),
                }
            }
        };
        let parsed = parse(&text, &self.default_cache_dir).and_then(|s| {
            s.validate().map_err(SettingsError::Invalid)?;
            Ok(s)
        });
        match parsed {
            Ok(settings) => {
                let file_version = serde_json::from_str::<Value>(&text)
                    .ok()
                    .and_then(|v| v.get("schemaVersion").and_then(Value::as_u64));
                if file_version != Some(u64::from(CURRENT_SCHEMA_VERSION)) {
                    // Persist the upgraded format; failure is harmless (retried next time).
                    let _ = self.save(&settings);
                }
                Loaded {
                    settings,
                    warning: None,
                }
            }
            Err(e @ SettingsError::FutureVersion { .. }) => Loaded {
                settings: self.defaults(),
                warning: Some(format!("{e}. Using defaults for this session.")),
            },
            Err(e) => {
                let backup = self.path.with_extension("json.corrupt");
                let _ = fs::rename(&self.path, &backup);
                let detail = match &e {
                    SettingsError::Invalid(fields) => fields
                        .iter()
                        .map(|f| format!("{}: {}", f.field, f.message))
                        .collect::<Vec<_>>()
                        .join("; "),
                    other => other.to_string(),
                };
                Loaded {
                    settings: self.defaults(),
                    warning: Some(format!(
                        "Settings were reset to defaults ({detail}). The old file was kept as {}.",
                        backup.display()
                    )),
                }
            }
        }
    }

    /// Normalises, validates and atomically saves the settings.
    pub fn save(&self, settings: &Settings) -> Result<Settings, SettingsError> {
        let settings = settings.clone().normalized();
        settings.validate().map_err(SettingsError::Invalid)?;
        let mut json = serde_json::to_string_pretty(&settings)?;
        json.push('\n');
        write_atomic(&self.path, json.as_bytes())?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn cache_dir(tmp: &TempDir) -> PathBuf {
        tmp.path().join("cache")
    }

    fn store(tmp: &TempDir) -> SettingsStore {
        SettingsStore::new(&tmp.path().join("config"), cache_dir(tmp))
    }

    #[test]
    fn defaults_match_the_plan() {
        let tmp = TempDir::new().unwrap();
        let s = Settings::defaults(&cache_dir(&tmp));
        assert_eq!(s.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(s.drive_letter, "G");
        assert_eq!(s.drive_label, "GigExpand");
        assert_eq!(s.chunk_size_mib, 256);
        assert_eq!(s.cache_dir, cache_dir(&tmp));
        assert_eq!(s.cache_max_size_gib, 10);
        assert!(s.start_engine_on_launch);
        assert_eq!(s.validate(), Ok(()));
    }

    #[test]
    fn missing_file_gives_defaults_without_writing() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        let loaded = st.load();
        assert_eq!(loaded.settings, st.defaults());
        assert!(loaded.warning.is_none());
        assert!(!st.path().exists());
    }

    #[test]
    fn save_then_load_round_trips() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        let mut s = st.defaults();
        s.drive_letter = "x:".into();
        s.drive_label = "  My Clouds ".into();
        s.chunk_size_mib = 512;
        s.start_engine_on_launch = false;
        let saved = st.save(&s).unwrap();
        assert_eq!(saved.drive_letter, "X");
        assert_eq!(saved.drive_label, "My Clouds");
        let loaded = st.load();
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.settings, saved);
        let text = fs::read_to_string(st.path()).unwrap();
        assert!(text.contains("\"schemaVersion\": 1"));
        assert!(text.contains("\"chunkSizeMib\": 512"));
    }

    #[test]
    fn validation_reports_every_bad_field() {
        let tmp = TempDir::new().unwrap();
        let mut s = Settings::defaults(&cache_dir(&tmp));
        s.drive_letter = "C".into();
        s.drive_label = "bad|name".into();
        s.chunk_size_mib = 8;
        s.cache_dir = PathBuf::from("relative/path");
        s.cache_max_size_gib = 0;
        let errs = s.validate().unwrap_err();
        let fields: Vec<&str> = errs.iter().map(|e| e.field.as_str()).collect();
        assert_eq!(
            fields,
            [
                "driveLetter",
                "driveLabel",
                "chunkSizeMib",
                "cacheDir",
                "cacheMaxSizeGib"
            ]
        );
    }

    #[test]
    fn drive_letter_rules() {
        let tmp = TempDir::new().unwrap();
        for (letter, ok) in [
            ("D", true),
            ("Z", true),
            ("g", true),
            ("g:", true),
            ("A", false),
            ("B", false),
            ("C", false),
            ("", false),
            ("GG", false),
            ("1", false),
            ("É", false),
        ] {
            let mut s = Settings::defaults(&cache_dir(&tmp));
            s.drive_letter = letter.into();
            assert_eq!(s.normalized().validate().is_ok(), ok, "{letter:?}");
        }
    }

    #[test]
    fn label_length_limit() {
        let tmp = TempDir::new().unwrap();
        let mut s = Settings::defaults(&cache_dir(&tmp));
        s.drive_label = "x".repeat(MAX_LABEL_LEN);
        assert!(s.validate().is_ok());
        s.drive_label = "x".repeat(MAX_LABEL_LEN + 1);
        assert!(s.validate().is_err());
    }

    #[test]
    fn invalid_settings_are_not_saved() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        let mut s = st.defaults();
        s.chunk_size_mib = 0;
        assert!(matches!(st.save(&s), Err(SettingsError::Invalid(_))));
        assert!(!st.path().exists());
    }

    #[test]
    fn migrates_v0_file_and_fills_missing_fields() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        fs::create_dir_all(st.path().parent().unwrap()).unwrap();
        fs::write(
            st.path(),
            r#"{ "driveLetter": "k:", "driveLabel": "Old", "someRemovedField": true }"#,
        )
        .unwrap();
        let loaded = st.load();
        assert!(loaded.warning.is_none(), "{:?}", loaded.warning);
        assert_eq!(loaded.settings.drive_letter, "K");
        assert_eq!(loaded.settings.drive_label, "Old");
        assert_eq!(loaded.settings.chunk_size_mib, 256);
        assert_eq!(loaded.settings.schema_version, 1);
        // The upgraded file is written back.
        let text = fs::read_to_string(st.path()).unwrap();
        assert!(text.contains("\"schemaVersion\": 1"));
        assert!(!text.contains("someRemovedField"));
    }

    #[test]
    fn migrate_is_a_no_op_for_current_version() {
        let v = serde_json::json!({ "schemaVersion": 1, "driveLetter": "q:" });
        assert_eq!(migrate(v.clone()).unwrap(), v);
    }

    #[test]
    fn future_version_is_left_untouched() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        fs::create_dir_all(st.path().parent().unwrap()).unwrap();
        let content = r#"{ "schemaVersion": 99, "driveLetter": "H" }"#;
        fs::write(st.path(), content).unwrap();
        let loaded = st.load();
        assert_eq!(loaded.settings, st.defaults());
        assert!(loaded.warning.unwrap().contains("newer"));
        assert_eq!(fs::read_to_string(st.path()).unwrap(), content);
    }

    #[test]
    fn corrupt_file_is_kept_aside_and_defaults_used() {
        let tmp = TempDir::new().unwrap();
        let st = store(&tmp);
        fs::create_dir_all(st.path().parent().unwrap()).unwrap();
        fs::write(st.path(), "{ not json").unwrap();
        let loaded = st.load();
        assert_eq!(loaded.settings, st.defaults());
        assert!(loaded.warning.unwrap().contains("reset to defaults"));
        assert!(!st.path().exists());
        assert_eq!(
            fs::read_to_string(st.path().with_extension("json.corrupt")).unwrap(),
            "{ not json"
        );
    }

    #[test]
    fn atomic_write_replaces_and_leaves_no_temp_files() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("sub").join("file.json");
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        let names: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from("file.json")]);
    }

    #[test]
    fn failed_atomic_write_keeps_target_and_cleans_up() {
        let tmp = TempDir::new().unwrap();
        // The target is a non-empty directory, so the final rename must fail.
        let target = tmp.path().join("target");
        fs::create_dir_all(target.join("keep")).unwrap();
        assert!(write_atomic(&target, b"data").is_err());
        assert!(target.join("keep").is_dir());
        let leftovers: Vec<_> = fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }
}
