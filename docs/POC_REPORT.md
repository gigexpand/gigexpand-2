# GigExpand

## About this report

This is the test plan, results and report of the **technical proof of concept (PoC)**, iteration **P0-I2** of Project Andromeda (Plan v3.0). The PoC tests the core engine design – rclone **chunker** on top of **union**, used through the **VFS** layer that the drive letter is built on (decisions D-03, D-04, D-05, D-13) – and the behaviours the desktop app will rely on.

<!-- table: widths=4.4,12.2 -->
| Item | Entry |
|---|---|
| Iteration | P0-I2 – Technical proof of concept |
| Planned dates | 7 Jan 2027 – 20 Jan 2027 (weeks 3–4) |
| Executed | 24 Dec 2026 (see `results/env.json` for the run environment) |
| Status | **Closed with results as they stood**: testing was stopped on the product owner's instruction on 24 Dec 2026. Tests that had not been executed by then are recorded as **Not executed** |
| Engine | rclone **v1.76.0-gigexpand** (trimmed build: local, union, chunker, crypt, alias, memory, drive, onedrive) – Linux and Windows x64 builds |
| Evidence | Folder `PoC` in the project folder: `scripts/` (reproducible, `run_all.sh`), `results/results.json`, `results/perf.csv`, `results/env.json`, `results/logs/` |

> [!IMPORTANT]
> **Read this first: what the PoC proves and what it doesn't**
> - Cloud accounts were **simulated** by size-limited local storage areas (one per "account"), because the build environment has no internet access to Google or Microsoft and no Windows 11 machine.
> - The kernel drive layer (FUSE on Linux, **WinFsp** on Windows) could not be mounted on the PoC machine (no access to `/dev/fuse`). Drive-level behaviour was tested one layer down, in rclone's **VFS** layer, which is the code the drive letter calls. These tests are marked **Partial** where the drive layer matters.
> - All speeds are **local** and show engine overhead only. They are **not** cloud speeds.
> - Tests that need real accounts or Windows 11 are listed as **Not executed** with the steps to run them (Section 8).

## 1. Summary

**Verdict: the core design works.** Files are split, spread across accounts, merged back into one view and read back **bit-identical** at every size tested, from 1 KiB to **20 GiB**. Existing files from all accounts appear in one tree, rename/move/delete leave no orphaned parts, random reads across chunk boundaries are correct, the chunk size can be changed safely, and the app can drive the engine through its remote-control API on Linux and (under Wine) on Windows.

**Five problems must be designed around.** They don't stop the project, but each needs app-side handling that wasn't fully planned: a **missing account is silent** and blocks new writes (T-08), a **full account** leaves empty part files and isn't retried on another account (T-09), the simple **protected-folder design loses its second copy on edit** (T-12), one **file-addressing mode is broken** for spread split files (T-24), and editing a large file **re-uploads the whole file** (T-06).

**M0 recommendation: Conditional Go** (Section 9).

<!-- table: widths=3.2,2.0,11.4; status=0 -->
| Result | Tests | Which |
|---|---|---|
| Pass | 8 | T-01, T-02, T-03, T-05, T-10, T-11, T-13, T-15 |
| Partial | 5 | T-04, T-06, T-07, T-12, T-14 – correct at the engine/VFS level; the Windows drive layer or a part of the design still open |
| Fail | 3 | T-08, T-09, T-24 – real engine behaviours that need app-side handling |
| Not executed | 8 | T-16 to T-23 – need real accounts, Windows 11 or a FUSE-enabled machine |
| **Total** | **24** | |

## 2. Scope and approach

### 2.1 What P0-I2 set out to prove

From the Plan (P0-I2): rclone chunker → union (Google Drive + OneDrive) mounted via WinFsp; test matrix: existing files, 1 KB–20 GB uploads, random read/seek, rename/move/delete, Office editing, video streaming, one account disconnected, expired token; chunk-size candidates 128/256/512 MB; protected-folder mechanism; behaviour when the chunk size changes. The test matrix below adds account-full behaviour, checksums, the remote-control API and a Windows-build smoke test, because the app depends on them.

### 2.2 Test set-up

<!-- table: widths=4.4,12.2 -->
| Item | Set-up |
|---|---|
| Machine | Intel Xeon 2.6 GHz, 16 cores, 62 GiB RAM; Ubuntu 24.04.5 LTS, kernel 6.18 |
| Simulated accounts | Three accounts **A, B, C**, each a separate size-limited file system (tmpfs) inside an unprivileged namespace, so free space, "disk full" and per-account placement are real. Small set: A 1.5 GB, B 500 MB, C 1 GB. Large set: A 15 GB, B 5 GB, C 10 GB (same ratio as Google 15 GB / OneDrive 5 GB) |
| Engine configuration | `acctA`, `acctB`, `acctC` (local) → `u` = union (create policy **mfs**, action **epall**, search **ff**) → `gx` = chunker (chunk size **256 MiB**, hash **md5**) |
| Drive layer | rclone VFS with `--vfs-cache-mode full`, driven by a small harness (`vfsprobe`) built from the same rclone v1.76.0 source |
| Account failure | Account made unavailable by removing all permissions on its storage (every call to it fails, like a network or sign-in failure) |
| Windows | The Windows x64 engine run under Wine 9 (proves the build and its logic, not WinFsp or Windows file-system behaviour) |
| Integrity | SHA-256 of the source compared with read-back, for every test file |

## 3. Test results

<!-- table: widths=1.4,5.4,1.8,8.0; status=2; size=8.5 -->
| ID | Test | Result | Key result |
|---|---|---|---|
| T-01 | Existing files in accounts appear merged | Pass | All pre-existing files listed once and read back identical; a folder present on A, B and C is merged. Same path on two accounts: the first account wins and the other copy is hidden. A user file named like a chunk (`*.rclone_chunk.001`) is hidden |
| T-02 | Write + read-back 1 KiB … 20 GiB (copy and VFS) | Pass | Every size identical by SHA-256 through both paths, including exactly 256 MiB and 256 MiB + 1 byte, 1 GiB, 5 GiB and **20 GiB**; delete leaves nothing behind |
| T-03 | Split rule and chunk placement | Pass | Files ≤ 256 MiB stored whole as normal files; 256 MiB + 1 byte → 2 chunks + metadata. `mfs` balances **free space**, not chunk count, so one file's chunks often go to the biggest account |
| T-04 | Random read / seek on a split file | Partial | 3,023 random ranges (20 across chunk boundaries) in four cache modes: **0 mismatches**. Drive layer (WinFsp) not tested |
| T-05 | Rename, move, delete of split files | Pass | Via the rc API and the VFS: content identical, every chunk stays on its account (server-side rename), no orphans after delete or purge |
| T-06 | Office-style editing (VFS) | Partial | In-place writes, truncate, extend and the Office save pattern (temp file + renames) all correct; a file growing past 256 MiB is re-split correctly. **Every edit re-uploads the whole file.** Real Office on WinFsp not tested |
| T-07 | Streaming: time to first byte and throughput | Partial | Local only: 6.9 ms / 531 MiB/s cold, 0.6 ms / 927 MiB/s warm (cache full). Shows low engine overhead; cloud latency will dominate |
| T-08 | One account disconnected, then recovery | **Fail** | Reads of unaffected files work and affected reads fail cleanly (no wrong data). But the listing gives **no error**: files whose data is on the missing account **silently disappear**, the combined "about" call fails, and **new writes fail** while the account is down. Marking the account "no create" (`:nc`) restores writes; everything recovers after the account returns |
| T-09 | Account full | **Fail** | A 2,000 MB file larger than any account was spread over A, B and C and read back identical. But a failed over-capacity copy **leaves 0-byte temporary chunk files**, union does **not retry** another account after "disk full", and free space is usable only in pieces of up to one chunk per account |
| T-10 | Chunk size 128 / 256 / 512 MiB | Pass | All correct; local speed differences negligible (278–285 MiB/s write). Objects per GiB: 8 / 4 / 2 (+1 metadata per file), a proxy for API calls |
| T-11 | Chunk size changed for existing files | Pass | Old files stay readable; new files use the new size; renames keep old chunks; rewrites re-split cleanly. The split **threshold** changes too |
| T-12 | Protected-folder mechanism | Partial | Design P1 (second union writing to all accounts): reads survive loss of either account, renames/deletes act on both copies, but **an edit keeps only one copy**. Design P2 (app-managed mirror) restores two identical copies after every change and is **recommended** |
| T-13 | Checksum (hash) options for split files | Pass | `md5` gives split files an MD5 and keeps small files as normal files. A corrupted chunk is detected **only** by a check that downloads the data |
| T-14 | Remote-control API as the app uses it | Partial | Authentication enforced (HTTP 401 without or with a wrong password); version, noop, config create/get/delete, async jobs, stats, listing all work; union "about" total = sum of accounts. `mount/mount` could not succeed (no FUSE on the PoC machine) |
| T-15 | Windows engine under Wine | Pass | Version, split upload/read-back, rc daemon and rc calls work on the Windows build; mount without WinFsp fails with a message naming WinFsp (the app can detect it). One-letter remote names are treated as drive letters |
| T-16 | Expired or revoked sign-in token | Not executed | Needs real Google and Microsoft accounts |
| T-17 | Provider rate limiting | Not executed | Needs real accounts |
| T-18 | Real cloud speeds | Not executed | Needs real accounts and a typical home connection |
| T-19 | WinFsp drive letter on Windows 11 | Not executed | Needs Windows 11 with WinFsp |
| T-20 | Microsoft Office on the drive | Not executed | Needs Windows 11 and Office |
| T-21 | File Explorer behaviour | Not executed | Needs Windows 11 |
| T-22 | Existing Google files: `drive.file` vs full Drive | Not executed | Needs a real Google account and the project's OAuth client |
| T-23 | Linux kernel (FUSE) mount | Not executed | The PoC machine gives no access to `/dev/fuse` (environment limit, not an engine defect) |
| T-24 | Addressing a split file by its own path | **Fail** | When a split file's chunks are on several accounts, commands that address the **file itself** as the root (`moveto`, `deletefile`, `hashsum` on the file path) fail or leave chunks behind. Folder-based access (drive, rc API with folder + name) works |

## 4. Key measurements

All figures are local (RAM-backed storage) and measure engine overhead only.

<!-- table: widths=5.6,3.4,3.4,4.2 -->
| Measurement | 1 GiB | 5 GiB | 20 GiB |
|---|---|---|---|
| Write through engine (rclone copy) | 3.5 s (290 MiB/s) | 41.5 s (124 MiB/s) | 72.8 s (282 MiB/s) |
| Read back with checksum | 0.9 s (1,106 MiB/s) | 4.5 s (1,136 MiB/s) | 18.0 s (1,141 MiB/s) |
| App write into the drive cache (VFS) | 1.7 s | 8.7 s | 40.4 s |
| Upload from cache finished (incl. 5 s write-back delay) | 9.3 s | 31.3 s | 76.3 s |
| Cold read through the drive (VFS) | 1.9 s | 9.2 s | 40.2 s |

<!-- table: widths=4.6,4.0,4.0,4.0 -->
| Chunk size (4 GiB file, median of 3) | 128 MiB | 256 MiB | 512 MiB |
|---|---|---|---|
| Stored objects per GiB (incl. metadata) | 8.25 | 4.25 | 2.25 |
| Write speed | 285 MiB/s | 280 MiB/s | 278 MiB/s |
| Read speed | 1,103 MiB/s | 1,091 MiB/s | 1,083 MiB/s |
| Cold read through the drive | 511 MiB/s | 515 MiB/s | 484 MiB/s |

<!-- table: widths=6.0,3.5,3.5,3.6 -->
| Streaming a 3 GiB split file | Time to first byte | Throughput | Cache |
|---|---|---|---|
| Cache mode full, first play | 6.9 ms | 531 MiB/s | cold |
| Cache mode full, second play | 0.6 ms | 927 MiB/s | warm |
| Cache mode off | 7.3 ms | 403 MiB/s | – |

## 5. Issues found

<!-- table: widths=1.3,4.6,1.6,9.1; size=8.5 -->
| ID | Issue (test) | Severity | Recommended handling |
|---|---|---|---|
| I-1 | A missing account is **silent** in listings; split files whose metadata is on it disappear from view; new writes fail while it's down; the combined "about" fails (T-08) | High | App health monitor checks each account separately (rc `operations/about` per account) every few minutes and on error; a down account is marked **no-create** (`:nc`) in the union and flagged on the dashboard ("files with parts there can't be opened"); writes continue on the other accounts. Build in **P1-I3** (dashboard status) and **P3-I2** (health monitor); add to Definition of Done for P1-I4 |
| I-2 | Account full: **0-byte temporary chunk files** left after a failed copy; no retry on another account after "disk full"; free space usable only in pieces up to the chunk size (T-09) | High | Before large copies the app checks combined and per-account free space (in chunk-size pieces); union `min_free_space` set to chunk size + account reserve; a cleanup task removes stale `*.rclone_chunk.*_xxxx` temp objects; retry with the next account. **P2-I1** (placement) and **P2-I2** (split); new limitation L20 |
| I-3 | Protected folders with a "write to all accounts" union lose the second copy on every edit (T-12) | Medium | Adopt design **P2: app-managed mirror** – after each close of a file in a protected folder (when the upload queue is empty) and periodically, the app syncs the folder to a second account; reads use a union that prefers the newest copy. Update D-15 mechanism; **P3-I2** |
| I-4 | Commands that address a split file by its own path fail or leave chunks when chunks are spread (T-24) | Medium | The app always calls the engine with a **folder root plus file name** (rc `fs` = `gx:` + `remote`), never file-rooted paths; add a code-review rule and a test. Report the union behaviour to the rclone project (optional small patch) |
| I-5 | Editing part of a large file re-uploads the **whole** file (T-06) | Medium | Documented limitation (new L21); the Transfer centre shows it; recommend keeping frequently edited large files (for example mail archives, VM disks) outside the drive |
| I-6 | With Google + OneDrive together, whole files have **no common checksum** through the union; chunk corruption is found only by a check that downloads data (T-13) | Medium | Use chunker hash **md5** (split files get an MD5); the integrity scan (P3-I2) downloads and verifies split files and uses provider hashes per account for whole files. Re-confirm with real accounts |
| I-7 | Same path on two accounts shows only one file; user files named like chunks are hidden (T-01) | Low | Conflict detection and report (already planned, P3-I1, L8); the app warns about names matching `*.rclone_chunk.###` |
| I-8 | One-letter remote names are read as drive letters on Windows (T-15) | Low | Engine remote names always have 2+ characters (for example `acct-01`, `gx`) |
| I-9 | Changing the chunk size also changes the split threshold (T-11) | Low | Chunk size stays an advanced setting with a clear warning; never changed silently; affects new files only |
| I-10 | Drive-layer tests couldn't run on the PoC machine (T-19 to T-21, T-23) | – | Environment limit. Run the Windows 11 session (Section 8) before M1 |

## 6. Recommended engine defaults

<!-- table: widths=4.6,4.4,7.6 -->
| Setting | Recommended | Evidence |
|---|---|---|
| Chunk size (= split threshold) | **256 MiB** (keep D-13); re-check 128 MiB on real accounts if accounts are small | T-02, T-03, T-10: no speed difference locally; 256 MiB halves API calls vs 128 MiB; smaller chunks pack nearly-full accounts better (T-09) |
| Chunker hash | **md5** | T-13: split files get a checksum; small files stay normal files readable on the provider's website |
| Union create policy | **mfs** (most free space) | T-03, T-09: spreads by free space; works with size-limited accounts |
| Union action / search policy | **epall** / **ff** (later **newest** for protected data) | T-05: renames and deletes act on every copy; T-12 |
| Union min_free_space | chunk size + account reserve (for example 256 MiB + 1 GiB) | T-09: avoids placing on accounts that can't take a chunk |
| VFS cache | mode **full**; write-back 5 s; cache size set by the user (default 10 GB); cache on a local SSD | T-02, T-04, T-06, T-07 |
| Protected folders | **App-managed mirror (design P2)** | T-12 |
| Engine addressing | Folder root + name for every rc call; remote names of 2+ characters | T-24, T-15 |

## 7. Test plan and procedures

Every test is scripted in `PoC/scripts/poc.py` and run by `PoC/scripts/run_all.sh`. Each test records objective, set-up, steps, expected result, actual result, status, evidence file and duration in `results/results.json`. The pass criteria were:

- **Integrity:** SHA-256 of every read equals the source, with no exceptions.
- **Storage layout:** files ≤ chunk size stored whole in exactly one account; larger files stored as ceil(size ÷ chunk size) chunks + 1 metadata object; no orphaned or temporary objects after any operation.
- **Failure behaviour:** a failure returns an error to the caller (never wrong data), is visible to the app, and recovers without data loss.
- **API:** every rc call the app needs returns the documented result with authentication enforced.

## 8. Tests not executed and how to run them

Testing stopped on the product owner's instruction on 24 Dec 2026. The following tests were not executed. They should be run in a **Windows 11 test session with real test accounts** (the `gigexpand.test1` Google and Outlook accounts) before milestone **M1**; the same scripts apply with the `drive` and `onedrive` remotes configured with the project's OAuth client IDs.

<!-- table: widths=1.4,4.8,10.4; size=8.5 -->
| ID | Test | How to run |
|---|---|---|
| T-16 | Expired or revoked token | While the drive is in use, revoke GigExpand's access in the Google and Microsoft account security pages; record engine and rc job errors, the app's reconnect prompt, and recovery after reconnecting |
| T-17 | Provider rate limiting | Bulk upload of many small files and parallel chunk uploads; record HTTP 429 / 403 responses, retries and any `--tpslimit` needed |
| T-18 | Real cloud speeds | Repeat T-02, T-07 and T-10 against Google Drive and OneDrive on a typical home connection; decide the chunk size (D-13) with these numbers |
| T-19 | WinFsp drive letter | Install WinFsp 2.x; start `rclone.exe rcd`, call `mount/mount` with a drive letter; repeat T-02, T-04, T-05 and T-06 through the drive letter with PowerShell; unmount and auto-mount |
| T-20 | Microsoft Office on the drive | Open, edit and save Word and Excel files on the drive; check the stored file with `rclone hashsum`; look for lock and temp-file leftovers |
| T-21 | File Explorer | Browse folders with many photos and videos; measure data downloaded for thumbnails; check that drive properties show the combined total |
| T-22 | Existing Google files | Connect the same account with `drive.file` and with full Drive access; confirm which files are listed and that app-created files and chunks stay visible (RK-16) |
| T-23 | Kernel mount on Linux | Only for development: on a machine with FUSE access, repeat the VFS tests through a real mount |

## 9. M0 recommendation

**Conditional Go.** The core engine design is proven for correctness at the engine level, including the largest file size in the plan (20 GiB). The failures found are behaviours of rclone that the app can handle, not flaws in the approach, and the fixes fit into planned iterations without changing the phase structure.

Conditions:

1. Issues **I-1** and **I-2** are added to the backlog of P1-I3, P2-I1, P2-I2 and P3-I2 as described in Section 5, with the new limitations L20 and L21 in the User Guide.
2. Protected folders use the **app-managed mirror** (I-3), recorded as an update to D-15 and ADR-0008.
3. The **Windows 11 test session** (T-16 to T-22) is completed before M1, and the chunk size is confirmed with real cloud speeds (T-18).
4. The app addresses the engine with folder root + name only (I-4), enforced by a test.

The product owner instructed delivery on 24 Dec 2026 to continue to P1-I1; this report records the recommendation on which that decision rests. The formal M0 decision is recorded in the Plan (OD-11).

## Revision history

| Version | Date | Changes |
|---|---|---|
| 1.0 | 24 Dec 2026 | First issue. Test plan, results of T-01 to T-15 and T-24, tests T-16 to T-23 recorded as not executed (testing stopped on the product owner's instruction), issues, recommended defaults and M0 recommendation. |
