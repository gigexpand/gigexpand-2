import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo, CommandError, EngineStatus, Settings, UpdateSettingsResult } from "./types";

/** Event emitted by the back end on every engine status change. */
export const ENGINE_STATUS_EVENT = "engine-status";

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  engineStatus: () => invoke<EngineStatus>("engine_status"),
  engineStart: () => invoke<EngineStatus>("engine_start"),
  engineStop: () => invoke<EngineStatus>("engine_stop"),
  engineRestart: () => invoke<EngineStatus>("engine_restart"),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (settings: Settings) => invoke<UpdateSettingsResult>("update_settings", { settings }),
  openLogFolder: () => invoke<string>("open_log_folder"),
  onEngineStatus: (cb: (s: EngineStatus) => void): Promise<UnlistenFn> =>
    listen<EngineStatus>(ENGINE_STATUS_EVENT, (e) => cb(e.payload)),
};

export type Api = typeof api;

/** Normalises anything thrown by `invoke` into a CommandError. */
export function toCommandError(e: unknown): CommandError {
  if (e && typeof e === "object" && "message" in e) {
    const o = e as Partial<CommandError>;
    return { code: o.code ?? "error", message: String(o.message), fields: o.fields ?? [] };
  }
  return { code: "error", message: String(e), fields: [] };
}
