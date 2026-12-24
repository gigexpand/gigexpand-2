import { useState, type FormEvent } from "react";
import type { CommandError, FieldError, Settings, UpdateSettingsResult } from "../types";
import { toCommandError } from "../api";

const DRIVE_LETTERS = "DEFGHIJKLMNOPQRSTUVWXYZ".split("");

export interface SettingsFormProps {
  settings: Settings;
  onSave: (s: Settings) => Promise<UpdateSettingsResult>;
}

export function SettingsForm({ settings, onSave }: SettingsFormProps) {
  const [draft, setDraft] = useState<Settings>(settings);
  const [saving, setSaving] = useState(false);
  const [errors, setErrors] = useState<FieldError[]>([]);
  const [message, setMessage] = useState<{ kind: "ok" | "error"; text: string } | null>(null);

  const fieldError = (field: keyof Settings) => errors.find((e) => e.field === field)?.message;
  const set = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    setDraft((d) => ({ ...d, [key]: value }));
    setMessage(null);
  };

  async function submit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setMessage(null);
    try {
      const res = await onSave(draft);
      setErrors([]);
      setDraft(res.settings);
      setMessage({
        kind: "ok",
        text: res.restartRequired
          ? "Settings saved. Restart the engine to use the new cache folder."
          : "Settings saved.",
      });
    } catch (err) {
      const ce: CommandError = toCommandError(err);
      setErrors(ce.fields);
      setMessage({ kind: "error", text: ce.message });
    } finally {
      setSaving(false);
    }
  }

  const describedBy = (field: keyof Settings, hint?: string) =>
    [hint, fieldError(field) ? `${field}-error` : undefined].filter(Boolean).join(" ") || undefined;

  const errorText = (field: keyof Settings) =>
    fieldError(field) ? (
      <span id={`${field}-error`} className="field-error">
        {fieldError(field)}
      </span>
    ) : null;

  return (
    <section className="card" aria-labelledby="settings-heading">
      <h2 id="settings-heading">Settings</h2>
      <form onSubmit={submit} noValidate>
        <div className="form-grid">
          <label htmlFor="driveLetter">Drive letter</label>
          <div>
            <select
              id="driveLetter"
              value={draft.driveLetter}
              onChange={(e) => set("driveLetter", e.target.value)}
              aria-invalid={!!fieldError("driveLetter")}
              aria-describedby={describedBy("driveLetter", "driveLetter-hint")}
            >
              {!DRIVE_LETTERS.includes(draft.driveLetter) && <option value={draft.driveLetter}>{draft.driveLetter}</option>}
              {DRIVE_LETTERS.map((l) => (
                <option key={l} value={l}>
                  {l}:
                </option>
              ))}
            </select>
            <span id="driveLetter-hint" className="hint">
              Used when the drive is mounted (coming in a later version).
            </span>
            {errorText("driveLetter")}
          </div>

          <label htmlFor="driveLabel">Drive name</label>
          <div>
            <input
              id="driveLabel"
              type="text"
              maxLength={32}
              value={draft.driveLabel}
              onChange={(e) => set("driveLabel", e.target.value)}
              aria-invalid={!!fieldError("driveLabel")}
              aria-describedby={describedBy("driveLabel")}
            />
            {errorText("driveLabel")}
          </div>

          <label htmlFor="chunkSizeMib">Chunk size (MiB)</label>
          <div>
            <input
              id="chunkSizeMib"
              type="number"
              min={16}
              max={4096}
              step={16}
              value={draft.chunkSizeMib}
              onChange={(e) => set("chunkSizeMib", Number(e.target.value))}
              aria-invalid={!!fieldError("chunkSizeMib")}
              aria-describedby={describedBy("chunkSizeMib", "chunkSizeMib-hint")}
            />
            <span id="chunkSizeMib-hint" className="hint">
              Files larger than this are split across accounts.
            </span>
            {errorText("chunkSizeMib")}
          </div>

          <label htmlFor="cacheDir">Cache folder</label>
          <div>
            <input
              id="cacheDir"
              type="text"
              spellCheck={false}
              value={draft.cacheDir}
              onChange={(e) => set("cacheDir", e.target.value)}
              aria-invalid={!!fieldError("cacheDir")}
              aria-describedby={describedBy("cacheDir")}
            />
            {errorText("cacheDir")}
          </div>

          <label htmlFor="cacheMaxSizeGib">Cache size limit (GiB)</label>
          <div>
            <input
              id="cacheMaxSizeGib"
              type="number"
              min={1}
              max={4096}
              value={draft.cacheMaxSizeGib}
              onChange={(e) => set("cacheMaxSizeGib", Number(e.target.value))}
              aria-invalid={!!fieldError("cacheMaxSizeGib")}
              aria-describedby={describedBy("cacheMaxSizeGib")}
            />
            {errorText("cacheMaxSizeGib")}
          </div>

          <span />
          <label className="checkbox">
            <input
              type="checkbox"
              checked={draft.startEngineOnLaunch}
              onChange={(e) => set("startEngineOnLaunch", e.target.checked)}
            />
            Start the engine when GigExpand opens
          </label>
        </div>

        <div className="button-row">
          <button type="submit" className="btn btn-primary" disabled={saving}>
            {saving ? "Saving…" : "Save settings"}
          </button>
          {message && (
            <span className={message.kind === "ok" ? "save-ok" : "field-error"} role={message.kind === "ok" ? "status" : "alert"}>
              {message.text}
            </span>
          )}
        </div>
      </form>
    </section>
  );
}
