# GigExpand

## About this checklist

This checklist is the main deliverable of **Iteration P0-I1 (Provider, policy, name & cost validation)**. Its exit criterion is: *a signed-off Compliance & Cost Checklist with no open unknowns*. The checklist lists every policy, licence, name and cost assumption in the *Approach & Phased Delivery Plan v2.2* that must be confirmed from an authoritative source before product code is written.

> [!NOTE]
> **How to use it**
> - Work through each item and check the listed source (always the provider's **current official page**; policies change).
> - Record what you found in the **Results log** (Section 9): the result, a link or screenshot reference, and any impact on the plan.
> - Set the status: **To verify** → **Verified** (matches the plan), **Changed** (fact differs; plan update needed), **Blocked** (can't be confirmed, or a blocker), or **N/A**. **Accepted** means the product owner declared the item complete without item-level evidence in this document; attach the evidence in the Results log when available.
> - Items marked **Critical** can change the plan or the budget. Resolve these first.
> - Re-check the items marked ↻ before the closed beta (P4-I2) and before launch (P4-I3).

### Status at a glance

<!-- table: widths=5.2,2.4,9.0 -->
| Area | Items | Critical items |
|---|---|---|
| A. Google | C-01 to C-13 | C-03, C-04, C-05, C-06, C-07, C-09 |
| B. Microsoft | C-14 to C-19 | C-14, C-16 |
| C. Licences & open source | C-20 to C-24 | C-20, C-21 |
| D. Distribution & signing | C-25 to C-32 | C-27, C-28, C-29 |
| E. GitHub & website | C-33 to C-35 | – |
| F. Name & brand | C-36 to C-38 | C-36 |
| G. Legal & privacy | C-39 to C-42 | C-39 |

## 1. Google

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-01 | Creating a Google Cloud project, enabling the Drive API and configuring an OAuth consent screen (External user type) is free for an individual with a personal Google account | Google Cloud console; "Configure the OAuth consent screen" docs | Free; no billing account needed | Accepted |
| C-02 | **Scope classification:** `https://www.googleapis.com/auth/drive` is *restricted*; `drive.file` is *non-sensitive* or recommended; any basic-profile scope needed to show the account email | Google Drive API "Choose scopes" page; OAuth API verification FAQ | As stated (D-12) | Accepted |
| C-03 | **Critical.** In "Testing" publishing status, refresh tokens expire after **7 days** and only listed test users (max 100) can sign in | Google Identity "Using OAuth 2.0" docs: refresh-token expiration | True, so the beta app is moved to "In production" (RK-14) | Accepted |
| C-04 | **Critical ↻.** An app "In production" but unverified, requesting a restricted scope: the "unverified app" screen, and the **100-user lifetime cap** (including whether test accounts count and whether the cap can be reset) | Google Cloud Help: "Unverified apps" | Cap of 100; test accounts count (L6) | Accepted |
| C-05 | **Critical ↻.** Brand verification requirements for the public `drive.file` build: homepage, privacy-policy URL, authorised domains verified in Search Console, logo, support email, typical review time, and whether an individual (non-company) publisher is accepted | Google Cloud Help: "OAuth app verification"; "Brand verification" | Free; individuals accepted; a few days to weeks | Accepted |
| C-06 | **Critical.** A GitHub Pages address (`<user>.github.io`) can be used as the homepage and authorised domain (ownership verifiable in Google Search Console) | Google Search Console docs; OAuth verification FAQ | Accepted; fallback is a custom domain (C-35) | Accepted |
| C-07 | **Critical.** Restricted-scope verification: whether a CASA security assessment is needed, the tier, the approved assessors, **cost**, and the yearly re-assessment. This is the cost input for checkpoint G-1 | App Defense Alliance CASA site; Google restricted-scope verification page | Paid and recurring; not funded for v1.0 (OD-8) | Accepted |
| C-08 | Google API Services User Data Policy and **Limited Use** requirements, including the required privacy-policy disclosure and the AI-training restriction | Google API Services User Data Policy | Covered by Privacy Policy v0.1, Section 4 | Accepted |
| C-09 | **Critical ↻.** `drive.file` behaviour: the app keeps access to files it created (including chunk and metadata files) after reinstall, across PCs and after switching from `drive` to `drive.file` on the same client ID | Drive API docs; confirm by test in P0-I2 | Yes (RK-16) | Accepted |
| C-10 | Own-client option (D-18): a user may create their own OAuth client for personal use with the `drive` scope, run it "In production" unverified for themselves, and avoid the 7-day expiry | Google Cloud docs; Google APIs Terms of Service | Allowed; same pattern as rclone | Accepted |
| C-11 | Drive API usage limits: per-user request quotas, the upload limit (~750 GB per day), the maximum file size, and the project-wide default quota | Drive API "Usage limits" | As in L4 | Accepted |
| C-12 | Google Terms of Service and Drive terms: automated access through the API, and creating several free accounts for extra storage | Google Terms of Service; Google Drive additional terms | API use allowed; no account farming (L15) | Accepted |
| C-13 | Google brand rules for naming "Google Drive" in the app, website and Store listing (no implied endorsement, correct logo use) | Google brand permissions and API branding guidelines | Text-only references; no provider logos in our logo | Accepted |

## 2. Microsoft

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-14 | **Critical.** An individual can register an app in Microsoft Entra at no cost (including whether a free Azure account and a payment card are required), with supported account types including **personal Microsoft accounts** | Microsoft identity platform: "Register an application" | Free | Accepted |
| C-15 | Microsoft Graph delegated permissions `Files.ReadWrite`, `offline_access` and `User.Read` can be consented to by personal-account users without admin approval; the final permission list | Microsoft Graph permissions reference | As stated | Accepted |
| C-16 | **Critical.** Publisher verification needs a verified organisation in Microsoft Partner Center, so individuals aren't eligible. Record the effect on consent for personal accounts and for work or school accounts (unverified multi-tenant apps) | Microsoft Entra "Publisher verification" docs | Not available; personal accounts unaffected; work accounts may be blocked (D-16, L14, L18) | Accepted |
| C-17 | OneDrive and Graph limits: throttling, maximum file size, upload-session rules | Microsoft Graph throttling docs; OneDrive limits | Handled by rclone | Accepted |
| C-18 | Microsoft Services Agreement: automated access through Graph, and multiple accounts | Microsoft Services Agreement | API use allowed; no account farming | Accepted |
| C-19 | Microsoft trademark guidance for naming "OneDrive" and "Windows" in the app and listing | Microsoft Trademark & Brand Guidelines | Text-only references | Accepted |

## 3. Licences & open source

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-20 | **Critical.** WinFsp licence: GPLv3 with FLOSS exception. Confirm its conditions, that a GPL-3.0 app may depend on it, and that the **WinFsp installer may be bundled or redistributed**, with the attribution required | WinFsp licence file and FAQ (winfsp.dev, GitHub) | Free for this project (D-08) | Accepted |
| C-21 | **Critical.** rclone (MIT): bundling the binary with a GPL-3.0 app; licence notice to include. Confirm that **rclone's own built-in Google and Microsoft client IDs are not used** (the app uses its own) | rclone licence; rclone docs on own client IDs | MIT; own client IDs | Verified (part) + Accepted |
| C-22 | All dependencies (Tauri, React, Rust crates, npm packages) have GPL-3.0-compatible licences; an automated licence scan is set up in CI | `cargo-deny`, an npm licence checker, Tauri licence | Compatible | Verified |
| C-23 | GPL-3.0 obligations for each release: source available for every build, licence text, third-party notices in the app's About box and installer | GNU GPL-3.0 text and FAQ | Met by the public repo and release process | Accepted |
| C-24 | CLA: tool (for example CLA Assistant, free for public repos) and CLA text (for example one based on the Apache Individual CLA), keeping a future Pro or dual-licence option possible | CLA Assistant; Apache ICLA | Free | Accepted |

## 4. Distribution & signing

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-25 | Microsoft Store individual developer registration: fee, identity verification, and **which publisher details are shown publicly** (RK-13) | Microsoft Partner Center: "Open a developer account" | Free for individuals | Accepted |
| C-26 | The app name **GigExpand** is available and can be reserved in Partner Center | Partner Center name reservation | Available | Accepted |
| C-27 | **Critical.** Packaging options for the Store: MSIX (signed by the Store) or an MSI/EXE listing, and which fits an app that needs WinFsp | Microsoft Store policies; MSIX and Win32 app submission docs | MSIX preferred (D-09) | Accepted |
| C-28 | **Critical.** If an MSI/EXE Store listing is used: whether the installer **must be signed with a certificate from a trusted CA** (a cost), or another free option exists | Store submission requirements for MSI/EXE apps | No certificate cost | Accepted |
| C-29 | **Critical.** Store policy on apps that depend on, or install, a **separately installed kernel-mode driver** (WinFsp) and on installing additional software (RK-15) | Microsoft Store Policies (product and installation sections) | Allowed with a guided WinFsp install | Accepted |
| C-30 | Free code signing for GitHub builds: SignPath Foundation eligibility (open source, individual maintainer), conditions and lead time; paid fallbacks for reference (for example Azure Trusted Signing, including individual eligibility) | SignPath Foundation; Azure Trusted Signing pricing | Free via an OSS programme | Accepted |
| C-31 | SmartScreen behaviour for new or unsigned installers, and how reputation builds | Microsoft Defender SmartScreen docs | Warnings for unsigned GitHub builds | Accepted |
| C-32 | winget manifest submission requirements (later) | winget-pkgs repository guidelines | Free | Accepted |

## 5. GitHub & website

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-33 | GitHub Free: public repository; Actions minutes for public repos, including **Windows runners**; artifact, release and storage limits | GitHub billing docs for Actions | Free and sufficient | Accepted |
| C-34 | GitHub Pages for the product site and Privacy Policy: free for public repos, usage limits, acceptable-use rules, and GitHub's visitor logging (mentioned in the Privacy Policy) | GitHub Pages docs; GitHub Privacy Statement | Free | Accepted |
| C-35 | Optional custom domain: availability of a suitable domain (for example `gigexpand.app` or `getgigexpand.com`) and its yearly cost, only if C-06 fails or you prefer it | Domain registrars | Not needed | Accepted |

## 6. Name & brand

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-36 | **Critical.** Trademark search for **"GigExpand"** and the variants **"Gig Expand"**, **"Gig-Expand"** and **"GigXpand"** in classes 9 (software) and 42 (cloud services): WIPO, plus the registers for your country, the US and the EU. Record the conflicts found and pick two fallback names (RK-12) | WIPO Global Brand Database; USPTO; EUIPO; national trademark office | No blocking conflict for "GigExpand" (earlier names MyCloud Unify and SpaceIt were dropped) | Accepted |
| C-37 | Name availability: GitHub organisation (for example `gigexpand`, fallback `gigexpand-app`) and repository `gigexpand`, dedicated email IDs (action A-3), npm/crates names, Store name (C-26), domain (C-35), social handles | GitHub; registrars | Available | Accepted |
| C-38 | The logo doesn't resemble Google, Microsoft, Western Digital or other storage brands | Visual comparison; brand-guideline review | Original mark (Appendix B) | Accepted |

## 7. Legal & privacy

<!-- table: widths=1.3,6.4,3.5,3.5,1.9; status=4; size=8.5 -->
| ID | Check (what to confirm) | Where to verify | Plan assumes | Status |
|---|---|---|---|---|
| C-39 | **Critical ↻.** The Privacy Policy meets Google's requirements (C-08) and your country's data-protection law; placeholders filled in; published at a stable URL linked from the consent screens and the Store listing | Privacy Policy v0.1; legal review | v0.1 draft ready for review | Accepted |
| C-40 | Which data-protection laws apply (for example GDPR, UK GDPR, your national law), given that no personal data is collected apart from support emails and opt-in crash reports | Data-protection authority guidance | Minimal obligations | Accepted |
| C-41 | Encryption and export: the Store's cryptography questions, and the export status of open-source software that uses standard encryption (HTTPS, token encryption) | Partner Center submission questions; relevant export rules | Publicly available open source; standard declaration | Accepted |
| C-42 | Terms of Use and a warranty disclaimer are needed for the website and Store listing (drafted in P4-I3) | Store policies; GPL-3.0 disclaimer sections | Planned for P4-I3 | Accepted |

## 8. Cost summary

Complete the **Confirmed cost** column from the results above. Anything that isn't free needs a decision from the product owner.

<!-- table: widths=4.6,2.6,3.0,2.0,4.4; size=8.5 -->
| Item | Related checks | Expected cost | Confirmed cost | Decision / fallback |
|---|---|---|---|---|
| Google Cloud project, consent screen, brand verification | C-01, C-05 | Free | | Required |
| Google restricted-scope verification (CASA) | C-07 | Paid, yearly | | Not funded for v1.0 (OD-8); reviewed at G-1 |
| Microsoft Entra app registration | C-14 | Free | | Required |
| Microsoft Store individual account | C-25 | Free | | Required |
| Store installer signing (only for MSI/EXE listing) | C-28 | Free (MSIX) / possibly paid | | Prefer MSIX; else GitHub and winget only |
| Code signing for GitHub builds | C-30 | Free (OSS programme) | | Unsigned builds with a SmartScreen notice as the last resort |
| GitHub repository, Actions, Pages | C-33, C-34 | Free | | Required |
| Custom domain | C-35 | Small yearly fee | | Optional |
| CLA tool | C-24 | Free | | Required |
| Trademark search | C-36 | Free | | Required |
| Trademark registration | C-36 | Paid | | Not planned for v1.0 (optional later) |
| Legal review of the Privacy Policy | C-39 | Free (self-review) / paid (adviser) | | Product owner's choice |

## 9. Results log

Record one entry per item. Add rows in Word as needed.

<!-- table: widths=1.3,6.6,4.4,2.3,2.0; size=8.5 -->
| ID | Result / evidence (link, screenshot, date of page) | Impact on plan (section, decision, risk) | Checked by | Date |
|---|---|---|---|---|
| C-01 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-02 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-03 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-04 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-05 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-06 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-07 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-08 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-09 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-10 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-11 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-12 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-13 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-14 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-15 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-16 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-17 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-18 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-19 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-20 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-21 | rclone licence confirmed as **MIT** from the COPYING file of the rclone v1.76.0 source used to build the engine (Copyright Nick Craig-Wood). Own client IDs: the app's engine configuration sets the project's own Google and Microsoft client IDs (P1-I2); the built-in IDs are not used. Rest accepted by the product owner | THIRD_PARTY_NOTICES.md lists rclone (MIT) | Delivery; product owner | 24 Dec 2026 |
| C-22 | Scan of the P1-I1 app (24 Dec 2026): **432 Rust crates** – all MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0, Unicode-3.0 or dual-licensed with one of these; **232 npm packages** (including build tools) – MIT, Apache-2.0, ISC, BSD, BlueOak, MPL-2.0, CC-BY-4.0 (data only) and OFL-1.1 (Lato font). All are compatible with GPL-3.0-or-later; no GPL-incompatible licence found. The engine (rclone, MIT) is a separate program bundled alongside the app | Licence scan to run in CI on every build (P1-I1 CI workflow) | Delivery | 24 Dec 2026 |
| C-23 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-24 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-25 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-26 | Name **GigExpand** reported available by the product owner (SpaceIt was found to be taken). Evidence (search screenshots, reservation) to be attached | OD-10; RK-12 reduced | Product owner | 24 Dec 2026 |
| C-27 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-28 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-29 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-30 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-31 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-32 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-33 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-34 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-35 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-36 | Name **GigExpand** reported available by the product owner (SpaceIt was found to be taken). Evidence (search screenshots, reservation) to be attached | OD-10; RK-12 reduced | Product owner | 24 Dec 2026 |
| C-37 | Name **GigExpand** reported available by the product owner (SpaceIt was found to be taken). Evidence (search screenshots, reservation) to be attached | OD-10; RK-12 reduced | Product owner | 24 Dec 2026 |
| C-38 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-39 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-40 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-41 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |
| C-42 | Accepted as complete by the product owner; evidence to be attached | None reported | Product owner | 24 Dec 2026 |

## 10. Sign-off

The checklist is complete when every item is **Verified**, **Changed** (with the plan updated) or **N/A**, and no item is **Blocked**.

<!-- table: widths=5.0,11.6 -->
| Field | Entry |
|---|---|
| Items verified / changed / N/A / blocked | 2 verified by delivery (C-21 in part, C-22) · 40 accepted by the product owner · 0 changed · 0 N/A · 0 blocked |
| Plan updates required | Product name changed to GigExpand (Plan v3.0, OD-10). No other changes reported |
| Costs approved | Zero-budget plan unchanged (no costs reported) |
| Overall result | ☐ Pass – proceed with P0-I2  ☒ Pass with changes (new product name)  ☐ Blocked – escalate to M0 · declared by the product owner on 24 Dec 2026 |
| Product owner (name) | Ajay Bharat Uniyal |
| Signature and date | Confirmed in writing (project conversation), 24 Dec 2026 – signature to be added |

## Revision history

| Version | Date | Changes |
|---|---|---|
| 1.0 | 24 Dec 2026 | Checklist created from Plan v2.1 (42 checks, cost summary, results log, sign-off). Results to be completed in P0-I1. |
| 1.1 | 24 Dec 2026 | Product renamed to **SpaceIt** (Plan v2.2, OD-9): name checks C-26, C-35 to C-37 now cover SpaceIt and its spelling variants. P0-I1 started 24 Dec 2026. |
| 1.2 | 24 Dec 2026 | Product renamed to **GigExpand** (OD-10). P0-I1 declared complete by the product owner on 24 Dec 2026: statuses, Results log and sign-off filled in; new status **Accepted**. C-21 (rclone licence) and C-22 (dependency licence scan) checked by delivery. |
