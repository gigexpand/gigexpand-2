# GigExpand – developer guide

Status: iteration **P1-I1 – App skeleton & engine integration**. The app starts, monitors and
stops the bundled storage engine; it has no accounts, dashboard, mount or tray icon yet.

## 1. Prerequisites

| Tool | Version | Notes |
|---|---|---|
| Rust | stable, ≥ 1.92 (`rust-version` in `src-tauri/Cargo.toml`) | Windows: MSVC toolchain (`x86_64-pc-windows-msvc`) and the "Desktop development with C++" build tools |
| Node.js + npm | Node 22 LTS, npm 10 | `npm ci` installs the Tauri CLI locally (`npx tauri …`) |
| Go | 1.27.5 (see `engine/VERSION`, `engine/go.mod`) | Only needed to build the engine |
| WebView2 runtime | – | Pre-installed on Windows 11 |
| Linux only | `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev libssl-dev` | For development on Linux; the product targets Windows 11 |

WinFsp is **not** needed yet (mounting arrives in P1-I4).

## 2. Repository layout

| Path | Contents |
|---|---|
| `src/` | User interface (React + TypeScript, Vite). Tests next to components (`*.test.tsx`) |
| `src-tauri/` | Rust back end (Tauri 2): engine supervisor, settings, logging, commands |
| `src-tauri/tests/` | Integration tests against the real engine |
| `src-tauri/binaries/` | Engine sidecar `rclone-<target-triple>[.exe]` (built, never committed) |
| `src-tauri/icons/` | App icons generated from the brand app tile (`npx tauri icon`) |
| `engine/` | Trimmed rclone build: `main.go`, `go.mod/go.sum`, `VERSION`, build scripts |
| `tests/` | Reserved for end-to-end tests of the packaged app |
| `docs/dev/` | Developer notes (this file) |
| `.github/workflows/ci.yml` | CI: engine build → tests on Linux + Windows → Windows test installer |

## 3. Build the engine

```sh
engine/build-engine.sh                  # Linux/macOS, host target
pwsh engine/build-engine.ps1            # Windows (adds -tags cmount)
engine/build-engine.sh --target x86_64-pc-windows-msvc   # cross-compile the Windows engine
```

The result is `src-tauri/binaries/rclone-<target-triple>[.exe]`, the name Tauri expects for
`bundle.externalBin: ["binaries/rclone"]`. `tauri build` refuses to run if it is missing
(so does `cargo build`, because `tauri-build` checks external binaries). Details in
[`engine/README.md`](../../engine/README.md).

## 4. Run

```sh
npm ci
npm run tauri dev
```

Environment variables (development and tests):

| Variable | Effect |
|---|---|
| `GIGEXPAND_ENGINE` | Use this engine binary instead of the sidecar next to the executable |
| `GIGEXPAND_LOG` | Log filter for the app, `tracing` syntax (default `info`, e.g. `debug,engine=trace`) |
| `GIGEXPAND_ENGINE_LOG_LEVEL` | Engine `--log-level` (`DEBUG`, `INFO` (default), `NOTICE`, `ERROR`) |
| `GIGEXPAND_REQUIRE_ENGINE=1` | Integration tests fail instead of skipping when no engine is found (set in CI) |

## 5. Test and lint

```sh
npm run typecheck        # tsc --noEmit
npm run lint             # ESLint
npm test                 # Vitest + Testing Library (UI)

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --lib         # unit tests
cargo test --test engine_lifecycle   # real engine (uses the sidecar or GIGEXPAND_ENGINE)
```

The engine integration tests (`src-tauri/tests/engine_lifecycle.rs`) run the real engine:
20 start → healthy → stop cycles; crash (kill) → automatic restart, three times; frozen
process (SIGSTOP, Unix only) → unhealthy → replaced; restart command; rc rejects a wrong
password; dropping the supervisor stops the engine. Every test checks that no engine process
referring to its temporary directory is left over.

## 6. Package

```sh
npm run tauri build -- --bundles nsis,msi   # Windows: NSIS .exe + MSI in src-tauri/target/release/bundle/
npm run tauri build -- --bundles deb        # Linux (development check only)
```

CI builds the Windows test installer on every push (job `installer`, artifact
`gigexpand-windows-test-installer`). NSIS and WiX are downloaded by the Tauri CLI on the runner.
Installers are **not signed** yet (code signing is a later iteration).

## 7. Architecture of the engine supervisor

```
 React UI ──invoke──▶ Tauri commands ──▶ Supervisor handle ──mpsc──▶ supervisor task ──spawn──▶ rclone rcd
    ▲                                                                     │   │                     ▲
    └──────────── "engine-status" event ◀── notifier ◀── status (watch) ─┘   └── HTTP rc (127.0.0.1) ┘
```

- **One owner.** A single Tokio task (`engine/supervisor.rs`) owns the child process. Commands
  (start, stop, restart, set cache dir, shutdown) arrive over a channel; status leaves through a
  `watch` channel and a notifier callback that emits the `engine-status` Tauri event. Process
  exit, health-check timer, restart timer and commands are handled in one `select!` loop, so
  they cannot race.
- **States** (`engine/state.rs`): `Stopped → Starting → Running ⇄ Unhealthy`, `→ Stopping →
  Stopped`, and `→ Crashed` on unexpected exit. All moves go through one `transition()`
  function, covered by unit tests.
- **Launch** (`engine/process.rs`): `rclone rcd --rc-addr 127.0.0.1:<free port> --config
  <data>/engine/rclone.conf --cache-dir <settings.cacheDir> --log-file <logs>/engine.log
  --log-level INFO --log-file-max-size 10M --log-file-max-backups 5`. User name `gigexpand` and a
  random 192-bit password **per engine session** are passed via `RCLONE_RC_USER` /
  `RCLONE_RC_PASS` environment variables, so they never appear in process listings. Inherited
  `RCLONE_*` variables are removed. stdin/stdout are closed; stderr is forwarded to the app log.
- **Health checks** (`engine/rc.rs`): while starting, `core/version` every 200 ms (also records
  the engine version), up to 30 s; while running, `rc/noop` every 5 s with a 3 s timeout. One
  failure → `Unhealthy`; 4 consecutive failures → the process is killed and treated as a crash.
- **Auto-restart** (`engine/backoff.rs`): after a crash, restart after 1 s, 2 s, 4 s … capped at
  60 s; a run that lasted ≥ 60 s resets the count; after 10 consecutive failures it gives up
  (state stays `Crashed` with the error; the user can press Start). Stop cancels a pending
  restart.
- **Graceful stop:** rc `core/quit`, wait up to 10 s, then kill. If `core/quit` fails the
  grace period is 1 s.
- **No orphans:**
  1. the app's `RunEvent::Exit` handler shuts the supervisor down (budget 15 s);
  2. the child is spawned with `kill_on_drop(true)`;
  3. Linux: `PR_SET_PDEATHSIG(SIGKILL)` and its own process group;
  4. Windows: the child is assigned to a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
     so Windows kills it when the app ends for any reason, and it is started with
     `CREATE_NO_WINDOW` (no console window).
- **Engine location:** `GIGEXPAND_ENGINE`, else `rclone[.exe]` next to the app executable (where
  Tauri installs the sidecar, and where `tauri dev` copies it).

Tauri commands (`src-tauri/src/commands.rs`): `app_info`, `engine_status`, `engine_start`,
`engine_stop`, `engine_restart`, `get_settings`, `update_settings`, `open_log_folder`.
Event: `engine-status` (payload = `EngineStatus`, camelCase JSON).

## 8. Settings

File: `settings.json` in the app config directory.

| Platform | Settings file |
|---|---|
| Windows | `%APPDATA%\io.github.gigexpand.desktop\settings.json` |
| Linux | `~/.config/io.github.gigexpand.desktop/settings.json` |

Schema version 1:

```json
{
  "schemaVersion": 1,
  "driveLetter": "G",
  "driveLabel": "GigExpand",
  "chunkSizeMib": 256,
  "cacheDir": "C:\\Users\\<you>\\AppData\\Local\\io.github.gigexpand.desktop\\engine-cache",
  "cacheMaxSizeGib": 10,
  "startEngineOnLaunch": true
}
```

- **Validation:** drive letter D–Z (accepts `g` / `g:`); label 1–32 characters without
  `\ / : * ? " < > |`; chunk size 16–4096 MiB; cache folder must be an absolute path; cache size
  1–4096 GiB. Errors are returned per field and shown next to the field in the UI.
- **Migration:** `settings::migrate()` applies `MIGRATIONS[n]` (schema n → n+1) in order. v0 is a
  file without `schemaVersion`. To change the format: bump `CURRENT_SCHEMA_VERSION`, append a
  migration function, add a test.
- **Robustness:** missing fields take defaults, unknown fields are dropped; a corrupt or invalid
  file is renamed to `settings.json.corrupt` and defaults are used (the UI shows a warning); a
  file from a newer version is left untouched and defaults are used for the session.
- **Atomic writes:** temp file in the same folder → `fsync` → rename over the old file.
- Only `cacheDir` and `startEngineOnLaunch` have an effect in P1-I1 (a changed cache folder
  applies at the next engine start). Drive letter/label are for P1-I4, chunk size for P2-I2,
  cache size for P1-I4/P2-I3.

## 9. Other files and logs

| What | Windows | Linux |
|---|---|---|
| App log (daily, 14 files kept) | `%LOCALAPPDATA%\io.github.gigexpand.desktop\logs\gigexpand.YYYY-MM-DD.log` | `~/.local/share/io.github.gigexpand.desktop/logs/` |
| Engine log (10 MB × 5 backups) | `…\logs\engine.log` | same folder |
| Engine config (empty until P1-I2) | `%APPDATA%\io.github.gigexpand.desktop\engine\rclone.conf` | `~/.local/share/io.github.gigexpand.desktop/engine/` |
| Engine cache (default) | `%LOCALAPPDATA%\io.github.gigexpand.desktop\engine-cache` | `~/.cache/io.github.gigexpand.desktop/engine-cache` |

The app log is also written to stderr. Every line passes through a redacting writer
(`logging.rs`): the current rc password and anything that looks like a token, password,
`Authorization` header, `--rc-pass` flag, `RCLONE_*PASS` variable or URL credentials is replaced
by `[REDACTED]` (unit-tested). The engine writes its own log file directly; at `INFO` level rclone
does not log the rc password (it is never on its command line). The "Open log folder" button
opens the folder in the file manager.

## 10. App identifier

`io.github.gigexpand.desktop`

- Tauri needs a reverse-domain identifier; it also names the data folders above and is hard to
  change after release (users' settings would be "lost").
- The project has no domain of its own. `io.github.<name>` is the common convention for projects
  hosted on GitHub (it corresponds to the `<name>.github.io` Pages site). The project is hosted in the
  GitHub organisation `gigexpand`, repository `github.com/gigexpand/gigexpand-2` (24 Dec 2026),
  so the identifier matches the organisation. Before the first public release, decide whether to keep it or switch
  to a purchased domain.
- The suffix is `.desktop` rather than `.app` because Tauri warns that identifiers ending in
  `.app` clash with the macOS application bundle extension, and macOS is a planned expansion.
- The Microsoft Store package identity is assigned separately by Partner Center.

## 11. Known limitations (P1-I1)

- The Windows installer is built only in CI (GitHub Actions `windows-latest`); it has not been
  run on a Windows 11 machine yet, and it is unsigned.
- The Windows-specific code (job object, `CREATE_NO_WINDOW`) has been type-checked and linted for
  `x86_64-pc-windows-msvc`, but runs for the first time in CI / on Windows.
- The free-port selection has a small race (port released, then bound by rclone). If another
  program takes the port, the engine exits and the supervisor retries with a new port.
- `Unhealthy` detection kills the engine after about 20 s without answers. Long blocking engine
  operations in later iterations may need a longer threshold.
- The Linux `.deb` installs the sidecar as `/usr/bin/rclone`, which conflicts with a
  distribution `rclone` package. Linux packaging is only a development check for now.
- On machines whose group ID has more than 6 digits, Tauri's `.deb` writer produces an invalid
  `ar` header (seen in the build container, gid 1462306); repack with
  `ar rcD out.deb debian-binary control.tar.gz data.tar.gz` from the bundle's intermediate
  folder. Not relevant for the Windows installers.
- The single-instance plugin focuses the existing window on a second launch; there is no tray
  icon yet (P1-I4).
- `THIRD_PARTY_NOTICES.md` summarises licences; a generated per-package list with full texts is
  still to be added to the installer.
