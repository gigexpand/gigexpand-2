# GigExpand engine (trimmed rclone build)

GigExpand uses [rclone](https://rclone.org) (MIT licence) as its storage engine (plan decision
D-02). The app starts it as a background process (`rclone rcd`) and controls it only through
rclone's local Remote-Control (rc) API.

This folder contains a **trimmed build** of rclone: a tiny `main.go` that links only the
backends and commands GigExpand needs, plus the pinned module versions.

| File | Purpose |
|---|---|
| `main.go` | Imports the selected rclone backends and commands and calls `cmd.Main()` |
| `go.mod`, `go.sum` | Pinned rclone version (`github.com/rclone/rclone v1.76.0`) and all dependencies with checksums |
| `VERSION` | Version pin read by the build scripts and CI (`RCLONE_VERSION`, `ENGINE_VERSION`, `GO_VERSION`) |
| `build-engine.sh` | Build on Linux/macOS (or cross-compile for Windows) |
| `build-engine.ps1` | Build on Windows (PowerShell 5.1 or 7) |

## What is included

- **Backends:** `drive` (Google Drive), `onedrive`, `union` (combining accounts), `chunker`
  (splitting large files), `crypt`, `alias`, `local`, `memory` (tests).
- **Commands:** `rcd` (the rc server the app talks to), `mount` and `cmount` (drive letter via
  WinFsp on Windows), `config`, `version`, and the basic file commands (`copy`, `move`, `ls*`,
  `size`, `about`, `check`, hash sums, …) used for diagnostics and tests.

Everything else (about 60 other storage providers, `serve`, `bisync`, the web GUI, …) is left out.

## Why a trimmed build

- **Smaller download and install:** the trimmed binary is about 35 MB on Linux and 28 MB on
  Windows (stripped), much smaller than a full rclone build with every backend.
- **Fewer dependencies:** fewer third-party Go modules to review, licence-check and keep
  patched; a smaller attack surface in a process that holds cloud tokens.
- **Reproducible and buildable:** a full build pulls in every optional backend's SDK. While
  preparing this build, one optional upstream backend's dependencies could not even be fetched
  from the Go module proxy available to us, which blocked a full build. Backends GigExpand does
  not use should never be able to break our build.
- **Clear support scope:** only the providers GigExpand supports (Google Drive, OneDrive; more
  in Phase 5) can be configured through the engine.

Adding a provider later means adding one import line to `main.go`, running `go mod tidy`, and
listing any new licences in `THIRD_PARTY_NOTICES.md`.

## Building

The app expects the engine as a Tauri *sidecar* named
`src-tauri/binaries/rclone-<rust-target-triple>[.exe]`, for example
`rclone-x86_64-pc-windows-msvc.exe` or `rclone-x86_64-unknown-linux-gnu`. The scripts build and
place it there. Requirements: Go (version in `VERSION`/`go.mod`), and `rustc` on the PATH if no
`--target` is given (used to find the host triple).

```sh
engine/build-engine.sh                                   # host target
engine/build-engine.sh --target x86_64-pc-windows-msvc   # cross-compile the Windows engine
engine/build-engine.sh --prebuilt /path/to/rclone        # install an existing binary
```

```powershell
pwsh engine/build-engine.ps1                             # host target (Windows)
pwsh engine/build-engine.ps1 -Prebuilt C:\path\rclone.exe
```

Build flags (same in both scripts and in CI):

```
go build -trimpath -ldflags "-s -w -X github.com/rclone/rclone/fs.Version=v1.76.0-gigexpand"
```

On Windows the build adds `-tags cmount` with `CGO_ENABLED=0`: rclone's `cmount` uses cgofuse,
which loads the WinFsp DLL at run time, so no C compiler or WinFsp SDK is needed to build.
The `version` output shows `v1.76.0-gigexpand` so that logs make it obvious which build runs.

## Updating rclone

1. Change the version in `go.mod` (`go get github.com/rclone/rclone@vX.Y.Z && go mod tidy`).
2. Update `RCLONE_VERSION` and `ENGINE_VERSION` in `VERSION` (the scripts refuse to build if
   `VERSION` and `go.mod` disagree).
3. Run the engine integration tests (`cargo test --test engine_lifecycle` in `src-tauri/`).
4. Review the rclone changelog for rc API changes and new dependency licences.
