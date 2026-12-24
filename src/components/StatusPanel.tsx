import { formatUptime, STATE_DESCRIPTION, STATE_LABEL } from "../format";
import type { EngineStatus } from "../types";

export interface StatusPanelProps {
  status: EngineStatus | null;
  /** Current time in ms; passed in so the uptime ticks and tests are deterministic. */
  now: number;
  /** An engine command is in progress. */
  busy: boolean;
  error: string | null;
  onStart: () => void;
  onStop: () => void;
  onRestart: () => void;
}

export function StatusPanel({ status, now, busy, error, onStart, onStop, onRestart }: StatusPanelProps) {
  const state = status?.state ?? "stopped";
  const canStart = !busy && (state === "stopped" || state === "crashed");
  const canStop = !busy && (state === "starting" || state === "running" || state === "unhealthy" || state === "crashed");
  const canRestart = !busy && (state === "running" || state === "unhealthy" || state === "crashed");

  const uptime =
    status?.startedAtMs != null && (state === "running" || state === "unhealthy")
      ? formatUptime((now - status.startedAtMs) / 1000)
      : "–";

  return (
    <section className="card" aria-labelledby="engine-heading">
      <h2 id="engine-heading">Storage engine</h2>

      <div className="status-row" role="status" aria-live="polite" data-testid="engine-state">
        <span className={`status-light status-${state}`} aria-hidden="true" />
        <span className="status-label">{status ? STATE_LABEL[state] : "Loading…"}</span>
      </div>
      {status && <p className="muted">{STATE_DESCRIPTION[state]}</p>}

      {status?.lastError && (
        <p className="notice notice-warn" data-testid="engine-error">
          {status.lastError}
          {status.nextRestartInMs != null && (
            <> Trying again in {Math.ceil(status.nextRestartInMs / 1000)} s.</>
          )}
        </p>
      )}
      {error && (
        <p className="notice notice-error" role="alert">
          {error}
        </p>
      )}

      <dl className="facts">
        <dt>Engine version</dt>
        <dd data-testid="engine-version">{status?.version ?? "–"}</dd>
        <dt>Control address</dt>
        <dd data-testid="engine-address">
          {status?.rcUrl ? <code>{status.rcUrl}</code> : "–"}
        </dd>
        <dt>Uptime</dt>
        <dd data-testid="engine-uptime">{uptime}</dd>
        <dt>Restarts</dt>
        <dd data-testid="engine-restarts">{status?.restartCount ?? 0}</dd>
      </dl>

      <div className="button-row">
        <button type="button" className="btn btn-primary" onClick={onStart} disabled={!canStart}>
          Start
        </button>
        <button type="button" className="btn" onClick={onStop} disabled={!canStop}>
          Stop
        </button>
        <button type="button" className="btn" onClick={onRestart} disabled={!canRestart}>
          Restart
        </button>
      </div>
    </section>
  );
}
