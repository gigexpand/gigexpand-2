<p align="center"><img src="docs/brand/gigexpand-logo.png" alt="GigExpand" width="480"></p>

# GigExpand

**All your free cloud space. One drive.**

GigExpand is a free, open-source Windows 11 app that joins the free storage in your cloud accounts (starting with **Google Drive** and **Microsoft OneDrive**) into **one drive letter in File Explorer**. You sign in to each account once. You then see one combined total and use the space like a local drive. Large files are split automatically so that they can use free space from more than one account.

> [!IMPORTANT]
> **Project status: Phase 1, Foundation (P1-I1 complete, 24 December 2026)**
> The proof of concept is done (M0: Conditional Go) and the app skeleton runs: it starts, monitors and stops the storage engine. There is no end-user build yet – accounts, the dashboard and the drive letter arrive in the next iterations. Sections marked *planned* describe v1.0 and will change as the project moves ahead.

## Why GigExpand?

Most people have a few gigabytes free in several cloud accounts: 15 GB with Google, 5 GB with Microsoft, and so on. Each one alone is small, and juggling them is tedious. GigExpand adds them up and hides the juggling:

- **One drive, one total.** A single drive letter (for example `M:`) and a dashboard showing used and free space across all accounts.
- **Sign in once.** Each account is connected through the provider's own secure sign-in page. GigExpand never sees your passwords.
- **Works with every app.** Open, save, copy and stream files from Word, media players or any other program, just like a local drive.
- **Big files welcome.** Files larger than 256 MB are split into chunks that can be spread across accounts, so a file can be bigger than the free space in any single account.
- **Your existing files are included.** Existing OneDrive files always appear. For Google, existing files appear in the beta; in the public version they appear if you connect with your own free Google client ID (an advanced option, described in the User Guide). Otherwise, Google shows only the files you create through GigExpand.
- **No servers, no middleman.** Everything runs on your PC, and your files go straight between your PC and your cloud provider.

## Key features (planned for v1.0)

| Feature | What it does | Planned in |
|---|---|---|
| Account connection | Connect Google and Microsoft accounts once; automatic reconnect prompts | P1-I2 |
| Combined dashboard | Total, used and free space across all accounts; low-space warnings | P1-I3 |
| Virtual drive | A drive letter in File Explorer showing files from all accounts in one tree | P1-I4 |
| Smart placement | New files go to the account with the most free space (configurable) | P2-I1 |
| Large-file splitting | Files larger than 256 MB are split across accounts and checksum-verified | P2-I2 |
| Cache & offline | A local cache for speed; 'keep offline' for chosen folders | P2-I3 |
| Transfer centre | Upload and download progress; pause, resume and retry; notifications | P2-I4 |
| Protected folders | Opt-in: keep chosen folders on two accounts for extra safety | P3-I2 |
| Safe account removal | Move data off an account before removing it | P3-I3 |
| Own Google client (advanced) | Connect Google with your own free client ID, so that all your existing Google files appear | P4-I3 |

## How it works

GigExpand is a small desktop app built with **Tauri** on top of the proven open-source storage engine **rclone**:

- **union** combines your accounts into one storage pool and decides where new data goes;
- **chunker** splits files larger than 256 MB into chunks spread across accounts;
- **mount**, using the **WinFsp** driver, presents everything as a normal Windows drive letter, with a local cache so it feels fast.

The full design is in the *Approach & Phased Delivery Plan* (see Documentation).

## Important limitations

Please read these before relying on GigExpand for important data:

- **Space is limited to the free space you already have.** GigExpand adds it up but can't create more.
- **Split files (larger than 256 MB) need every account that holds a part of them**, and can only be opened through GigExpand. Use **protected folders** for files you can't afford to lose.
- **Speed depends on your internet connection.** A file downloads the first time you open it.
- **Existing Google files in the public version:** by default, the public version sees only Google files created or opened with GigExpand. Use the own-client option to see everything. OneDrive isn't affected.
- **Google Docs, Sheets and Slides** appear as read-only exported copies.
- **Early sign-in warnings.** While the project is new, Google and Microsoft sign-in pages may show the app as *unverified*, and Google limits the beta to 100 users.
- The drive is meant for documents and media, not for installing programs or running databases.

The User Guide has the full list.

## System requirements (planned)

| Item | Requirement |
|---|---|
| Operating system | Windows 11 (64-bit) |
| Driver | WinFsp (free; the installer offers to set it up) |
| Disk space | About 100 MB for the app, plus space for the local cache (adjustable; default set in P0-I3) |
| Internet | A broadband connection is recommended |
| Accounts | At least one personal Google or Microsoft account |

## Getting started (users)

*Available from the closed beta (Phase 4).* Installation and first-time setup are described step by step in the **User Guide**. In short:

1. Install GigExpand from the Microsoft Store (or GitHub Releases) and allow it to install WinFsp if asked.
2. Open GigExpand and click **Add account**. Sign in to Google or Microsoft in your browser.
3. Choose a drive letter, and decide whether to protect any folders.
4. Open File Explorer: your combined drive is ready.

## Building from source (developers)

Toolchain confirmed in Iteration P1-I1:

| Tool | Purpose |
|---|---|
| Rust (stable, 1.92 or later) | Tauri back end |
| Node.js 22 LTS + npm | TypeScript / React user interface |
| Tauri 2 CLI (installed by `npm ci`) | Desktop app build and packaging |
| Go 1.27 | Builds the bundled storage engine (rclone v1.76.0, trimmed) |
| WinFsp | Drive mounting on Windows (needed from P1-I4) |

Build and run (details in `docs/dev/DEVELOPMENT.md`):

```
git clone https://github.com/gigexpand/gigexpand-2.git
cd gigexpand-2
engine/build-engine.sh                      # build the storage engine (Windows: pwsh engine/build-engine.ps1)
npm ci
npm run tauri dev                           # run the app in development mode
npm test && (cd src-tauri && cargo test)    # run the tests
npm run tauri build -- --bundles nsis,msi   # build the Windows installers
```

## Project structure

| Path | Contents |
|---|---|
| `src/` | User interface (TypeScript / React) |
| `src-tauri/` | Rust back end: engine supervisor, settings, logging, commands (credentials and Windows integration from P1-I2) |
| `engine/` | Trimmed rclone v1.76.0 build (`main.go`), version pin and build scripts |
| `docs/` | User Guide, Privacy Policy, ADRs, PoC report, developer notes (`docs/dev/`) |
| `tests/` | End-to-end tests of the packaged app (unit and integration tests sit next to the code) |
| `.github/workflows/` | CI: engine build, tests on Linux and Windows, Windows test installer |

## Roadmap

| Milestone | Target (indicative) | Meaning | Status |
|---|---|---|---|
| M0 – Go / No-Go | Week 6 (early Feb 2027) | Proof of concept passed; design frozen | Done 24 Dec 2026 – Conditional Go |
| M1 – Internal alpha | Week 14 (end Mar 2027) | Connect accounts, see combined space, use the drive | Planned |
| M2 – Core feature-complete | Week 22 (end May 2027) | Splitting, placement, cache, transfer centre | Planned |
| M3 – Beta-ready | Week 30 (late Jul 2027) | Data protection, security hardening | Planned |
| M4 – v1.0 public launch | Week 38 (mid-Sep 2027) | Microsoft Store release | Planned |
| Expansion | Week 39 onward (from Sep 2027) | More providers, native Explorer integration, macOS and Linux | Planned |

## Documentation

| Document | Description |
|---|---|
| `docs/Approach-and-Phased-Plan.pdf` | Approach, decisions, risks and phased delivery plan (v3.0) |
| `docs/USER_GUIDE.md` | How to install and use GigExpand (living document) |
| `docs/Use-Case-Tracker.xlsx` | Backlog of use-cases mapped to iterations |
| `docs/POC_REPORT.md` | Proof-of-concept test plan, results and recommended engine defaults (v1.0) |
| `docs/PRIVACY.md` | Privacy Policy (draft v0.3; published on the project website before the beta) |
| `docs/compliance/COMPLIANCE_CHECKLIST.md` | Compliance & Cost Checklist (v1.2, signed off in P0-I1) |
| `docs/ARCHITECTURE_DECISIONS.md` | Architecture Decision Records ADR-0001 to 0010 |
| `docs/dev/DEVELOPMENT.md` | Developer guide: build, test, package, engine supervisor |
| `docs/brand/` | Logo and colours |

## Contributing

Contributions are welcome. Please read `CONTRIBUTING.md`; contributors sign the Contributor Licence Agreement (`CLA.md`, draft) through CLA Assistant.

- Report bugs and suggest features through GitHub Issues.
- Contributors are asked to sign a simple **Contributor Licence Agreement (CLA)** the first time they open a pull request. It keeps future licensing options open for the project.
- Please read `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md` (to be added in Phase 1).
- Security issues: please report privately as described in `SECURITY.md` (to be added), not in public issues.

## Privacy & security

- GigExpand has **no servers** and collects **no personal data**. Your files travel directly between your PC and your cloud provider.
- Sign-in uses **OAuth 2.0** on the provider's own page. Access tokens are stored encrypted on your PC, with the key protected by **Windows Credential Manager**.
- You can revoke access at any time from your Google or Microsoft account settings.
- Crash reporting, if added, will be **opt-in**.

Read the full **Privacy Policy** in `docs/PRIVACY.md` (draft v0.3). It will be published on the project website before any external user connects an account.

## Licence

GigExpand is free software, licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**. See `LICENSE`.

Third-party components:

| Component | Licence |
|---|---|
| rclone | MIT |
| WinFsp | GPLv3 with FLOSS exception |
| Tauri | MIT / Apache-2.0 |
| React | MIT |

## Trademarks & disclaimer

GigExpand is an independent project. It is **not affiliated with, endorsed by or sponsored by** Google, Microsoft or any other cloud provider. Google Drive is a trademark of Google LLC. Microsoft, OneDrive and Windows are trademarks of the Microsoft group of companies. The software is provided "as is", without warranty, as described in the licence.

## Contact

Publisher: **Ajay Bharat Uniyal** (individual) · Support: **getgigexpand@gmail.com** · Project: `github.com/gigexpand/gigexpand-2`

## Revision history

| Version | Date | Changes |
|---|---|---|
| 1.0 | 24 Dec 2026 | First version, written at the planning stage (Phase 0). Describes the planned v1.0 product. |
| 1.1 | 24 Dec 2026 | Google access model for the public version (OD-8): own-client option, updated limitations; links to the Privacy Policy and the Compliance & Cost Checklist. |
| 1.2 | 24 Dec 2026 | Product renamed from MyCloud Unify to **SpaceIt** (logo, repository name, texts). Project start 24 Dec 2026: roadmap shows indicative months. |
| 1.3 | 24 Dec 2026 | Product renamed from SpaceIt to **GigExpand**. Status: P0 complete, M0 Conditional Go, P1-I1 complete; real build commands, project structure and documentation list; roadmap status column. |
