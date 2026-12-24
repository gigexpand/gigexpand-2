import type { EngineState } from "./types";

/** "45 s", "3 min 05 s", "2 h 07 min", "3 d 4 h". */
export function formatUptime(totalSecs: number): string {
  const s = Math.max(0, Math.floor(totalSecs));
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  if (d > 0) return `${d} d ${h} h`;
  if (h > 0) return `${h} h ${String(m).padStart(2, "0")} min`;
  if (m > 0) return `${m} min ${String(sec).padStart(2, "0")} s`;
  return `${sec} s`;
}

export const STATE_LABEL: Record<EngineState, string> = {
  stopped: "Stopped",
  starting: "Starting…",
  running: "Running",
  unhealthy: "Not responding",
  stopping: "Stopping…",
  crashed: "Stopped unexpectedly",
};

export const STATE_DESCRIPTION: Record<EngineState, string> = {
  stopped: "The storage engine is not running.",
  starting: "The storage engine is starting.",
  running: "The storage engine is running and healthy.",
  unhealthy: "The storage engine is not answering health checks. GigExpand will restart it if this continues.",
  stopping: "The storage engine is shutting down.",
  crashed: "The storage engine stopped unexpectedly.",
};
