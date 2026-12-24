# Third-party notices

GigExpand is licensed under the GNU General Public License v3.0 or later (see `LICENSE`).
It includes or depends on the third-party components below. Each remains under its own licence;
all of them are compatible with GPL-3.0-or-later.

## Components shipped in the installer

| Component | Version | Licence | How it is used |
|---|---|---|---|
| [rclone](https://rclone.org) | 1.76.0 (trimmed build `v1.76.0-gigexpand`, see `engine/`) | MIT – Copyright (C) 2012 Nick Craig-Wood | Storage engine, bundled as a separate program (`rclone.exe`) next to the app |
| [Tauri](https://tauri.app) (tauri, wry, tao and related crates) | 2.13 | MIT OR Apache-2.0 (tao: Apache-2.0) | Desktop app framework |
| [React](https://react.dev), react-dom, scheduler | 19.3 | MIT | User interface |
| [@tauri-apps/api](https://github.com/tauri-apps/tauri) | 2.13 | Apache-2.0 OR MIT | UI ↔ back-end bridge |
| [Lato](https://www.latofonts.com) via @fontsource/lato | 5.3 | SIL Open Font License 1.1 | Brand font |
| [Tokio](https://tokio.rs) | 1.x | MIT | Async runtime (engine supervisor) |
| [reqwest](https://github.com/seanmonstar/reqwest) / hyper | 0.13 / 1.x | MIT OR Apache-2.0 / MIT | Local HTTP calls to the engine's control API |
| [serde](https://serde.rs), serde_json | 1.x | MIT OR Apache-2.0 | Settings and IPC serialisation |
| [tracing](https://github.com/tokio-rs/tracing), tracing-subscriber, tracing-appender | 0.1 / 0.3 / 0.2 | MIT | Logging |
| [regex](https://github.com/rust-lang/regex) | 1.x | MIT OR Apache-2.0 | Log redaction |
| [getrandom](https://github.com/rust-random/getrandom) | 0.3 | MIT OR Apache-2.0 | Random per-session engine password |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61 | MIT OR Apache-2.0 | Windows job object / process flags |
| tauri-plugin-single-instance, tauri-plugin-opener | 2.x | MIT OR Apache-2.0 | Single-instance behaviour; opening the log folder |

### Full dependency inventory (summary)

- **Rust crates** linked into the Windows app (267 crates, from `cargo metadata` for
  `x86_64-pc-windows-msvc`, normal + build dependencies): MIT and/or Apache-2.0 (the large
  majority), Unicode-3.0 (ICU data crates), MPL-2.0 (cssparser, cssparser-macros, selectors,
  dtoa-short, option-ext – file-level copyleft, GPL-compatible), BSD-3-Clause, Zlib, ISC,
  Unlicense OR MIT, 0BSD, CC0-1.0 alternatives.
- **Go modules** compiled into the engine (Windows build with `-tags cmount`): Apache-2.0,
  BSD-3-Clause, BSD-2-Clause, MIT (including `github.com/winfsp/cgofuse`), CC0-1.0
  (`github.com/zeebo/blake3`). The Linux build additionally includes `bazil.org/fuse`
  (BSD-3-Clause / BSD-2-Clause / X11-Lucent). The engine also contains the Go standard
  library and runtime (BSD-3-Clause).

A generated, per-package list with full licence texts will be added to the installer before
the first public release (tracked as an open item; tools: `cargo about`, `go-licenses`,
`license-checker`).

## Components installed or used separately (not shipped in the installer)

| Component | Licence | Notes |
|---|---|---|
| [WinFsp](https://winfsp.dev) | GPLv3 with the WinFsp FLOSS exception | Needed to show the drive letter (from iteration P1-I4). Installed separately / by a guided step. The FLOSS exception allows use by free/open-source software such as GigExpand (plan decision D-08). |
| Microsoft Edge WebView2 Runtime | Microsoft software licence terms | Part of Windows 11; the installer downloads the bootstrapper only if it is missing. |

## Development-only tools (not shipped)

Vite, Vitest, Testing Library, ESLint, TypeScript (MIT / Apache-2.0 / BSD), the Tauri CLI
(MIT OR Apache-2.0), the Go toolchain (BSD-3-Clause) and `sysinfo` (MIT, used by tests).

## rclone licence text

```
Copyright (C) 2012 by Nick Craig-Wood http://www.craig-wood.com/nick/

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```
