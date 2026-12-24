# GigExpand

## About these records

An **Architecture Decision Record (ADR)** is a short note that records one design decision, why it was made and what it means. ADRs are never rewritten: when a decision changes, a new ADR supersedes the old one. This document collects the ADRs from iteration **P0-I3** (planned 21 Jan – 3 Feb 2027, completed 24 Dec 2026) and **P1-I1** (planned 4 – 17 Feb 2027, completed 24 Dec 2026). The repository keeps the same text in `docs/ARCHITECTURE_DECISIONS.md`.

<!-- table: widths=1.8,7.6,2.4,2.4,2.4; status=3 -->
| ADR | Title | Date | Status | Plan link |
|---|---|---|---|---|
| 0001 | Record architecture decisions | 24 Dec 2026 | Accepted | D-17 |
| 0002 | Engine: trimmed rclone v1.76.0 build | 24 Dec 2026 | Accepted | D-02 |
| 0003 | App controls the engine through the rc API | 24 Dec 2026 | Accepted | D-02, D-07 |
| 0004 | Desktop framework: Tauri 2, Rust and React | 24 Dec 2026 | Accepted | D-06 |
| 0005 | Chunk size 256 MiB and chunker hash md5 | 24 Dec 2026 | Accepted | D-04, D-13 |
| 0006 | Union policies and account health handling | 24 Dec 2026 | Accepted | D-03 |
| 0007 | Drive cache (VFS) settings | 24 Dec 2026 | Accepted | D-05 |
| 0008 | Protected folders: app-managed mirror | 24 Dec 2026 | Accepted | D-15 |
| 0009 | Settings and logging | 24 Dec 2026 | Accepted | D-19 |
| 0010 | Engine addressing rules | 24 Dec 2026 | Accepted | – |

## ADR-0001 Record architecture decisions

**Context.** The project is long (about 38 weeks to v1.0) and documentation is a Definition of Done item. Decisions made in the PoC must survive into later phases.

**Decision.** Every significant technical decision is recorded as an ADR with context, decision, consequences and evidence. ADRs are numbered, dated and never edited after acceptance; a change is a new ADR that supersedes the old one.

**Consequences.** Reviewers and new contributors can see why the code is the way it is. The Plan's decision log (D-n) keeps the product-level decisions; ADRs keep the technical detail.

## ADR-0002 Engine: trimmed rclone v1.76.0 build

**Context.** D-02 selects rclone as the storage engine. The full rclone build pulls in 70+ provider back-ends and could not even be built from the package mirror (one optional back-end's module wasn't available). A larger binary also means a larger attack surface and installer.

**Decision.** GigExpand ships its **own build of rclone v1.76.0** from `engine/main.go`, which imports only the back-ends and commands the product uses: local, union, chunker, crypt, alias, memory, drive, onedrive; and the commands about, check, config, copy(to), delete(file), hashsum, ls/lsf/lsjson, md5sum/sha1sum, mkdir, mount (cmount), move(to), purge, rcd, rmdir, size, version. The version string is stamped as `v1.76.0-gigexpand`. Windows builds use the `cmount` build tag so that `mount` uses WinFsp.

**Consequences.** The Windows engine is about 27 MB. Adding a provider in P5-I1 means adding one import line and rebuilding. Upstream rclone updates are taken by changing `go.mod` and re-running the PoC regression scripts. Builds are not yet byte-for-byte reproducible (noted for P4-I1).

**Evidence.** Engine builds for Linux and Windows; T-15 (Windows build runs, mount reports missing WinFsp).

## ADR-0003 App controls the engine through the rc API

**Context.** The desktop app must start, monitor and stop the engine and, later, configure accounts, mounts and transfers.

**Decision.** The app starts `rclone rcd` bound to **127.0.0.1** on a free port, with a user name and a **random 192-bit password per engine session** passed through environment variables (never on the command line or in logs). All control goes through the rc HTTP API. A single supervisor task owns the process: states Stopped → Starting → Running ⇄ Unhealthy → Stopping, and Crashed; health checks (`core/version` while starting, `rc/noop` every 5 s with a 3 s timeout; 4 failures = crash); automatic restart with back-off 1 s … 60 s, giving up after 10 consecutive failures; graceful stop with `core/quit`, then kill after 10 s. On Windows the engine runs in a job object that Windows kills with the app, and without a console window.

**Consequences.** No engine process can outlive the app. Other local programs cannot control the engine without the session password. A small window exists between choosing a port and the engine binding it; if another program takes it, the supervisor retries on a new port.

**Evidence.** T-14 (authentication enforced, every needed call works); P1-I1 tests: 20 start/stop cycles, crash → restart, frozen engine → replaced, no leftover processes.

## ADR-0004 Desktop framework: Tauri 2, Rust and React

**Context.** D-06 chose Tauri 2. P1-I1 confirmed the versions available and working.

**Decision.** Tauri **2.13** with a **Rust** back end (minimum Rust 1.92) and a **React + TypeScript** user interface built with Vite. The engine is bundled as a Tauri *sidecar* (`binaries/rclone-<target-triple>`). App identifier **`io.github.gigexpand.desktop`** (an identifier ending in `.app` clashes with macOS app bundles, which matter for P5-I3). The single-instance plugin prevents two copies of the app from running.

**Consequences.** Windows installers (NSIS and MSI) are built by CI on Windows runners; they cannot be built on the Linux development machine. The identifier is part of the settings path and must not change after release.

## ADR-0005 Chunk size 256 MiB and chunker hash md5

**Context.** D-13 set the split threshold equal to the chunk size, default 256 MB, to be tuned in P0.

**Decision.** Keep **256 MiB** (268,435,456 bytes). Use chunker **hash type md5**.

**Consequences.** Files up to exactly 256 MiB stay whole, normal files; larger files get an MD5 in their metadata. 256 MiB halves the number of objects (and API calls) compared with 128 MiB at no measurable speed cost. Changing the chunk size later is safe for existing files, but it also changes the split threshold, so the app never changes it silently. With Google and OneDrive together, whole files have no common checksum through the union; the integrity scan uses provider hashes per account.

**Evidence.** T-02, T-03, T-10 (8 / 4 / 2 objects per GiB; 278–285 MiB/s locally for all three sizes), T-11, T-13. To be re-confirmed with real cloud speeds (T-18).

## ADR-0006 Union policies and account health handling

**Context.** The union decides where new files and chunks go and how an unavailable account is handled. T-08 and T-09 showed that a missing or full account is not handled gracefully by the engine alone.

**Decision.** Create policy **mfs**, action policy **epall**, search policy **ff**; `min_free_space` = chunk size + the user's account reserve. The **app** monitors each account separately (rc `operations/about` per account, every few minutes and after errors). A failing account is marked **no-create** (`:nc`) in the union so new data goes elsewhere, and the dashboard shows it as needing attention. Before large copies the app checks free space per account in chunk-size pieces. A cleanup task removes stale temporary chunk objects.

**Consequences.** Writes continue while one account is down; users are told which files can't be opened. The combined "about" call is not used for the dashboard when an account is down; totals are summed by the app from per-account figures.

**Evidence.** T-08 (silent listing, write failures, `:nc` restores writes), T-09 (0-byte temp chunks, no retry after disk full), T-14 (per-account and union totals).

## ADR-0007 Drive cache (VFS) settings

**Decision.** `--vfs-cache-mode full`, write-back delay 5 s, cache size chosen at set-up (default 10 GB), cache folder on a local disk under the user's app-data folder (changeable). Read-ahead and bandwidth limits are tuned in P2-I3 with real cloud numbers.

**Consequences.** Applications see local-disk behaviour for open files; the app must check local free space before large copies (L2). An edit to a large file re-uploads the whole file (new limitation L21).

**Evidence.** T-02, T-04 (0 mismatches in all cache modes), T-06, T-07.

## ADR-0008 Protected folders: app-managed mirror

**Context.** Section 4.3 of the Plan left the mechanism open: a second union writing to all accounts, or app-managed mirroring.

**Decision.** **App-managed mirror (design P2).** Each protected folder has a primary copy (normal placement) and a mirror on a different account. After a file in a protected folder is closed and its upload has finished, and periodically, the app syncs the folder to the mirror (sync semantics, so removed chunks are removed too). Reads use a union whose search policy prefers the **newest** copy.

**Consequences.** Protection survives the loss of either account. There is a short window after each edit during which only one copy is current; the dashboard shows "protecting…" until the mirror is in step. Protected data uses twice the space (L17).

**Evidence.** T-12: design P1 keeps two copies for renames and deletes but loses the second copy on every edit; design P2 restores two identical copies after every change.

## ADR-0009 Settings and logging

**Decision.** Settings are a JSON file `settings.json` in the app's config folder (`%APPDATA%\io.github.gigexpand.desktop\` on Windows), schema version 1 with a migration hook, validated on load, written atomically (temporary file + rename). Defaults: drive letter G, drive name "GigExpand", chunk size 256 MiB, cache in the app's cache folder, cache limit 10 GB, start the engine on launch. Logs use a daily rolling file in the app's log folder plus standard error; the engine writes its own log (10 MB × 5 files). Secrets (rc password, tokens) are **redacted** before anything is logged.

**Consequences.** Support can ask users for the log folder (Settings shows its location) without exposing secrets. No data leaves the PC (D-19).

**Evidence.** P1-I1 unit tests (defaults, validation, migration, atomic write, redaction); live run: the rc password appeared in no log and on no command line.

## ADR-0010 Engine addressing rules

**Context.** T-24 found that when a split file's chunks are on several accounts, engine commands that use the **file itself** as the root fail or leave chunks behind (a union behaviour in rclone v1.76.0). T-15 found that one-letter remote names are read as drive letters on Windows.

**Decision.** The app always addresses files as **folder root + relative path** (rc `fs` = `gx:` and `remote` = path), never as a file-rooted remote. Engine remote names always have at least two characters (for example `acct-01` and `gx`). A unit test enforces both rules. The union behaviour is reported to the rclone project.

**Consequences.** The bug cannot affect users through the app or the drive (the drive always uses folder roots).

## Revision history

| Version | Date | Changes |
|---|---|---|
| 1.0 | 24 Dec 2026 | ADR-0001 to ADR-0010 from iterations P0-I3 and P1-I1, based on the PoC Test & Report v1.0 and the P1-I1 implementation. |
