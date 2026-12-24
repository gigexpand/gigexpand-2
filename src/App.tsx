import { useCallback, useEffect, useState } from "react";
import logo from "./assets/gigexpand-logo-reverse.png";
import { api as defaultApi, toCommandError, type Api } from "./api";
import { SettingsForm } from "./components/SettingsForm";
import { StatusPanel } from "./components/StatusPanel";
import type { AppInfo, EngineStatus, Settings } from "./types";

export function App({ api = defaultApi }: { api?: Api }) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [busy, setBusy] = useState(false);
  const [engineError, setEngineError] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    api
      .onEngineStatus((s) => setStatus(s))
      .then((u) => (cancelled ? u() : (unlisten = u)))
      .catch(() => undefined);
    Promise.all([api.appInfo(), api.engineStatus(), api.getSettings()])
      .then(([i, s, st]) => {
        if (cancelled) return;
        setInfo(i);
        setStatus((cur) => cur ?? s);
        setSettings(st);
      })
      .catch((e) => !cancelled && setLoadError(toCommandError(e).message));
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [api]);

  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(t);
  }, []);

  const run = useCallback(async (action: () => Promise<EngineStatus>) => {
    setBusy(true);
    setEngineError(null);
    try {
      setStatus(await action());
    } catch (e) {
      setEngineError(toCommandError(e).message);
    } finally {
      setBusy(false);
    }
  }, []);

  const saveSettings = useCallback(
    async (s: Settings) => {
      const res = await api.updateSettings(s);
      setSettings(res.settings);
      return res;
    },
    [api],
  );

  async function openLogs() {
    try {
      await api.openLogFolder();
    } catch (e) {
      setEngineError(toCommandError(e).message);
    }
  }

  return (
    <div className="app">
      <header className="app-header">
        <img src={logo} alt="GigExpand" className="logo" />
        {info && <span className="version">Version {info.version}</span>}
      </header>

      <main className="content">
        {loadError && (
          <p className="notice notice-error" role="alert">
            Could not talk to the GigExpand back end: {loadError}
          </p>
        )}
        {info?.settingsWarning && <p className="notice notice-warn">{info.settingsWarning}</p>}

        <StatusPanel
          status={status}
          now={now}
          busy={busy}
          error={engineError}
          onStart={() => run(api.engineStart)}
          onStop={() => run(api.engineStop)}
          onRestart={() => run(api.engineRestart)}
        />

        {settings && <SettingsForm settings={settings} onSave={saveSettings} />}

        <section className="card" aria-labelledby="logs-heading">
          <h2 id="logs-heading">Logs</h2>
          <p>
            Log folder: <code data-testid="log-dir">{info?.logDir ?? "–"}</code>
          </p>
          <div className="button-row">
            <button type="button" className="btn" onClick={openLogs} disabled={!info}>
              Open log folder
            </button>
          </div>
          <p className="muted small">
            Logs never contain passwords or sign-in tokens. GigExpand has no servers and sends no data anywhere.
          </p>
        </section>
      </main>
    </div>
  );
}
