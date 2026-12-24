# Tests

Automated tests live next to the code they test, as each tool expects:

| Kind | Location | Run with |
|---|---|---|
| Rust unit tests (settings, state machine, backoff, redaction, rc client) | `src-tauri/src/**` (`#[cfg(test)]` modules) | `cargo test --lib` in `src-tauri/` |
| Engine integration tests (real rclone: 20 start/stop cycles, crash → auto-restart, hang → restart, rc auth, no leftover processes) | `src-tauri/tests/engine_lifecycle.rs` | `GIGEXPAND_ENGINE=/path/to/rclone cargo test --test engine_lifecycle` |
| UI component tests (Vitest + Testing Library) | `src/**/*.test.ts(x)` | `npm test` |

This folder is reserved for end-to-end tests of the packaged app (planned for later
iterations, for example WebDriver tests of the installed app on Windows).
