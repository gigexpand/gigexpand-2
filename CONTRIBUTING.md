# Contributing to GigExpand

Thank you for your interest in GigExpand! This document explains how to build, test and
submit changes.

## Before you start

- Bugs and feature ideas: open a GitHub issue first, so that we can agree on the approach.
- Security problems: **do not** open a public issue. See [`SECURITY.md`](SECURITY.md).
- Be kind and constructive. A code of conduct will be added in Phase 1.

## Contributor Licence Agreement (CLA)

GigExpand is licensed under **GPL-3.0-or-later**. To keep future licensing options open for the
project (for example a dual licence), contributors are asked to sign a simple individual
Contributor Licence Agreement (see [`CLA.md`](CLA.md)).

- The first time you open a pull request, the **CLA Assistant** bot comments with a link.
  Sign once with your GitHub account; it covers all your future contributions.
- You keep the copyright in your contribution.
- We do **not** use the DCO (`Signed-off-by:` lines are not required).

## Development setup

See [`docs/dev/DEVELOPMENT.md`](docs/dev/DEVELOPMENT.md) for prerequisites and details. In short:

```sh
npm ci
engine/build-engine.sh          # or: pwsh engine/build-engine.ps1 (Windows)
npm run tauri dev               # run the app
```

## Checks to run before opening a pull request

All of these run in CI (`.github/workflows/ci.yml`) and must pass:

```sh
# Front end
npm run typecheck
npm run lint
npm test

# Rust back end (from src-tauri/)
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                      # includes engine integration tests if the engine is built
```

The integration tests start the real engine; point them at a binary with
`GIGEXPAND_ENGINE=/path/to/rclone` if you did not build the sidecar.

## Pull requests

- Keep pull requests focused: one change per pull request.
- Add or update tests for behaviour changes.
- Update documentation (`docs/`) when user-visible behaviour changes.
- Write commit messages in the imperative mood ("Add engine health check").
- New dependencies must be compatible with GPL-3.0-or-later and listed in
  [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) if they are shipped in the installer.

## Coding style

- Rust: `rustfmt` defaults, no `clippy` warnings, small modules with unit tests.
- TypeScript/React: strict TypeScript, ESLint config in `eslint.config.js`, functional components.
- Settings in `.editorconfig` (UTF-8, LF line endings, 2 spaces; 4 for Rust).
- User-facing text: plain English, short sentences, no jargon.
