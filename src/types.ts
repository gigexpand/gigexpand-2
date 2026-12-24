// Mirrors the Rust types sent over Tauri IPC (serde camelCase).

export type EngineState = "stopped" | "starting" | "running" | "unhealthy" | "stopping" | "crashed";

export interface EngineStatus {
  state: EngineState;
  version: string | null;
  rcUrl: string | null;
  pid: number | null;
  startedAtMs: number | null;
  uptimeSecs: number | null;
  restartCount: number;
  consecutiveFailures: number;
  nextRestartInMs: number | null;
  lastError: string | null;
}

export interface Settings {
  schemaVersion: number;
  driveLetter: string;
  driveLabel: string;
  chunkSizeMib: number;
  cacheDir: string;
  cacheMaxSizeGib: number;
  startEngineOnLaunch: boolean;
}

export interface FieldError {
  field: keyof Settings | string;
  message: string;
}

export interface CommandError {
  code: string;
  message: string;
  fields: FieldError[];
}

export interface UpdateSettingsResult {
  settings: Settings;
  restartRequired: boolean;
}

export interface AppInfo {
  name: string;
  version: string;
  identifier: string;
  tauriVersion: string;
  os: string;
  arch: string;
  configDir: string;
  dataDir: string;
  logDir: string;
  settingsFile: string;
  engineBinary: string;
  engineLogFile: string;
  settingsWarning: string | null;
}
