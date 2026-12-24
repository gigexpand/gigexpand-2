# GigExpand

## About this guide

This guide explains how to install, set up and use **GigExpand** on Windows 11.

> [!IMPORTANT]
> **Pre-release edition (v0.4)**
> GigExpand is being built. This edition describes the **planned behaviour of v1.0**, so that the guide grows with the product. Screen names, button labels and default values are indicative and will be confirmed as each feature is built. Each section shows when its feature becomes available.

### How to read the availability tags

Each feature section starts with a line such as *Available from: P1-I2*. That is the iteration in the project plan where the feature is built:

| Stage | Iterations | Who can use it |
|---|---|---|
| Internal alpha (M1) | P1-I1 to P1-I4 | Project team only |
| Core feature-complete (M2) | P2-I1 to P2-I4 | Project team only |
| Closed beta | P4-I2 | Up to 100 invited testers |
| Public v1.0 (M4) | P4-I4 | Everyone, via the Microsoft Store |

## 1. What GigExpand does

GigExpand joins the free space in your cloud accounts into **one drive** on your PC. It starts with Google Drive and Microsoft OneDrive. For example, if Google has 10 GB free and OneDrive has 4 GB free, you see one drive with **14 GB free**.

Behind the scenes, GigExpand decides which account each file goes to:

- **Files up to 256 MB** (documents, photos, most music) are stored **whole** in one account. You can still see and open them in that provider's own website or app.
- **Files larger than 256 MB** (videos, disk images, large archives) are **split into 256 MB parts** that can go to different accounts. The drive shows them as one normal file. Split files can only be opened through GigExpand.

![How files are stored: a large video is split across both accounts; a small document is stored whole.](fig/split.png){w=13}

## 2. Before you start

### 2.1 What you need

| Item | Requirement |
|---|---|
| Computer | Windows 11, 64-bit |
| Internet | A broadband connection is recommended |
| Accounts | At least one personal Google account and/or Microsoft account |
| Disk space | About 100 MB for the app, plus space for the local cache (you can change the size) |
| Permissions | Administrator approval once, to install the WinFsp driver |

### 2.2 Six things to know first

1. **GigExpand can't create extra space.** It adds up the free space you already have. Google's free space is shared with Gmail and Google Photos.
2. **It's an internet drive.** Opening a file for the first time downloads it, so speed depends on your connection. Recently used files are cached and open quickly.
3. **Split files depend on every account that holds a part.** If one of those accounts is closed or disconnected, those files can't be opened. Protect important folders (Section 8).
4. **Use one PC at a time.** v1.0 is designed for one active PC per set of accounts.
5. **Google Docs, Sheets and Slides** appear as read-only copies. Open them in the browser to edit.
6. **Personal accounts work best.** Work or school accounts may be blocked by your organisation's administrator.

## 3. Installing GigExpand

*Available from: P4-I1 (installer); P4-I4 (Microsoft Store)*

### 3.1 From the Microsoft Store (recommended)

1. Open the **Microsoft Store** and search for **GigExpand**.
2. Click **Get** (or **Install**).
3. Start GigExpand from the Start menu.

### 3.2 From GitHub Releases

1. Go to the project's **Releases** page on GitHub and download the latest installer.
2. Run the installer. If Windows SmartScreen shows a warning, check that the publisher is **Ajay Bharat Uniyal** before continuing.

### 3.3 The WinFsp driver

GigExpand uses the free **WinFsp** driver to create the drive letter. On first launch, GigExpand checks for WinFsp. If it's missing, it offers to install it: click **Install WinFsp** and approve the Windows prompt. You only do this once.

![Setup, step 1: GigExpand checks for the WinFsp driver (wireframe, indicative)](fig/wf-01-onboarding-driver.png){w=14}

## 4. First-time setup

*Available from: P1-I2 (accounts), P1-I4 (drive), P3-I2 (protection prompt)*

When you open GigExpand for the first time, a short setup guides you through four steps: **Check driver**, **Add accounts**, **Choose drive** and **Protect folders**. A progress line at the top shows where you are, and **Back** lets you change an earlier step.

![Setup, step 2: add your cloud accounts (wireframe, indicative)](fig/wf-02-onboarding-accounts.png){w=14}

### 4.1 Connect a Google account

1. Click **Add account**, then **Google Drive**.
2. Your web browser opens Google's sign-in page. Sign in and choose the account.
3. Google shows what GigExpand is asking for. **In the beta**, this is access to see, edit, create and delete **all** your Google Drive files, so that your existing files appear in the combined drive. **In the public version**, it's access only to **the Drive files you use with GigExpand**: your other Google files stay untouched but don't appear in the drive (to include them, see 4.5). Click **Continue** or **Allow**.
4. Return to GigExpand. The account appears with its free space.

> [!WARNING]
> **"Google hasn't verified this app"**
> During the beta you may see this screen, because Google's verification of new apps takes time. If you trust this release, click **Advanced** and then **Go to GigExpand**. Google limits unverified apps to 100 users, which is why the beta is invitation-only.

### 4.2 Connect a Microsoft account

1. Click **Add account**, then **OneDrive**.
2. Sign in on Microsoft's page and review the permissions (access to your OneDrive files, and staying signed in).
3. Click **Accept**, then return to GigExpand.

> [!NOTE]
> **"Unverified" on the Microsoft page**
> GigExpand is published by an individual developer, and Microsoft only verifies publishers that are organisations. The label doesn't stop personal accounts from connecting.

### 4.3 Choose your drive letter

Pick a free drive letter (default **G:** if it's free; only free letters are listed) and the drive name shown in File Explorer (default: **GigExpand**). Leave **Connect the drive when I sign in to Windows** switched on to have the drive ready automatically. This step also shows where the **local cache** is kept and how much disk space it may use; click **Change** to move it to another drive.

![Setup, step 3: choose the drive letter and name (wireframe, indicative)](fig/wf-03-onboarding-drive.png){w=14}

### 4.4 Protect important folders (optional)

GigExpand asks whether you want to **protect** any folders. Files in a protected folder are stored on **two accounts**, so they survive if one account is lost. Protection is **off by default** because it uses twice the space. You can choose folders now, or later in **Protected folders**. Click **Finish** to complete the setup, or **Skip for now**.

![Setup, step 4: protect important folders (wireframe, indicative)](fig/wf-04-onboarding-protect.png){w=14}

### 4.5 Advanced: show all your existing Google files (your own Google client)

*Available from: P4-I3 (public version). Beta testers already see all their existing files.*

By default, the public version of GigExpand uses a limited Google permission: it sees only files created or opened with GigExpand. This keeps the app free, because Google charges developers a yearly fee for a security review before an app may access all Drive files for the public. To include all your existing Google files, you can create your **own free Google client**. It takes about 10–15 minutes and needs no payment.

The steps below are indicative, because Google's screens change from time to time:

1. Go to the **Google Cloud console** (console.cloud.google.com) and sign in with your Google account.
2. Create a new project, for example "My GigExpand".
3. Enable the **Google Drive API** (**APIs & Services → Library → Google Drive API → Enable**).
4. Set up the **OAuth consent screen**: choose **External**, enter an app name and your email address, and add yourself as a user.
5. **Publish** the app (**Publishing status → Publish app**). This avoids having to sign in again every 7 days. When you sign in later, Google shows its "unverified app" screen. That's expected, because the app is your own.
6. Create credentials: **Create credentials → OAuth client ID**, with application type **Desktop app**. Copy the **Client ID** and **Client secret**.
7. In GigExpand, open **Settings → Google → Use my own Google client**, paste the two values, then click **Reconnect** for your Google account.

> [!CAUTION]
> **Keep your client details private**
> Your client ID and secret belong to your Google project. Don't share them. If you delete the project, GigExpand asks you to reconnect the account.

## 5. The dashboard

*Available from: P1-I3*

The dashboard is GigExpand's home screen. The menu on the left leads to **Dashboard**, **Accounts**, **Transfers**, **Protected folders**, **Settings** and **Help**; the box at the bottom left always shows whether the drive is connected.

![The dashboard (wireframe, indicative)](fig/wf-05-dashboard.png){w=15}

| Area | What it shows |
|---|---|
| Combined space | Total, used and free space across all connected accounts |
| Accounts | Each account's space, with a status light: green (connected), amber (needs attention), red (disconnected) |
| Protection | How much space protected folders use (shown as "uses 2×") |
| Activity | Current uploads and downloads; opens the Transfer centre |
| Warnings | Low space, accounts that need reconnecting, or files that need attention |

## 6. Using your GigExpand drive

*Available from: P1-I4 (browse, open, save); P2-I2 (splitting); P2-I3 (cache, offline)*

### 6.1 Everyday use

Open **File Explorer** and select your GigExpand drive. You can:

- **open and edit** files directly in any app;
- **copy or drag** files and folders in and out;
- **create, rename, move and delete** files and folders;
- **stream** videos and music without downloading them first.

Files that already existed in your accounts appear automatically: OneDrive files always, and Google files in the beta or with your own Google client (Section 4.5). Folders with the same name in different accounts are shown as one folder.

### 6.2 Where do new files go?

You don't need to choose. By default, each new file or part goes to the account with the **most free space**. You can change this in **Settings → Placement** (Section 10).

To see where a file is stored, right-click it in GigExpand's file view and choose **Where is my file?**. For split files, this shows every part and its account.

### 6.3 Large files

Files larger than 256 MB are split automatically. Before a large copy, GigExpand checks that you have enough **combined cloud space** and enough **local disk space** for the cache while the file uploads. If not, it warns you.

### 6.4 Deleting files

Deleting a file from the drive deletes it from your cloud account. Where the provider supports it, deleted files go to that provider's trash or recycle bin first. (The exact behaviour is being confirmed in P0-I2 and will be stated here.)

### 6.5 Offline use

Only files in the local cache can be opened without internet. To keep a folder always available, right-click it and choose **Keep offline**. (Feasibility is being confirmed in Phase 0.)

### 6.6 Google Docs, Sheets and Slides

These appear as exported copies (for example `.docx`, `.xlsx`) marked **read-only**. Use **Open in browser** to edit the original in Google.

## 7. Transfer centre

*Available from: P2-I4*

The Transfer centre lists uploads and downloads with their progress. You can **pause**, **resume**, **retry** or **cancel** transfers. When a file has been safely uploaded, its status changes to **Saved to cloud**, with the account it went to. Failed transfers are retried automatically; **Retry failed** retries them at once. Windows notifications tell you when large transfers finish or if something fails.

![The Transfer centre (wireframe, indicative)](fig/wf-06-transfers.png){w=15}

> [!TIP]
> **Before you shut down**
> Check the tray icon. If it shows uploads in progress, wait for them to finish before switching off your PC. GigExpand resumes unfinished uploads the next time it starts.

## 8. Protected folders

*Available from: P3-I2*

A protected folder keeps each of its files on **two different accounts**.

1. In GigExpand, open **Protected folders**.
2. Click **Add folder** and choose the folder.
3. Wait for the initial copy to finish. The folder shows a shield icon when it's fully protected.

Protected files use twice the space. The dashboard shows how much space protection uses. To stop protecting a folder, select it and choose **Remove protection**. The second copy is deleted and the files remain.

## 9. Managing accounts

*Available from: P1-I2 (connect, rename, reconnect); P3-I3 (safe removal, rebalancing)*

| Task | How |
|---|---|
| Rename an account | **Accounts** → select the account → **Rename** (for example "Personal Google") |
| Reconnect an account | When an account shows amber or red, click **Reconnect** and sign in again. This is needed after a password change or if access was revoked |
| Add another account | **Accounts** → **Add account** |
| Remove an account safely | **Accounts** → select → **Remove**. GigExpand first offers to **move your data** to your other accounts (if there's space), then disconnects the account |
| Rebalance | **Accounts** → **Rebalance** spreads data more evenly. It runs in the background with a bandwidth limit |

> [!CAUTION]
> **Don't close a cloud account without removing it here first**
> If you delete or abandon a cloud account without using **Remove** in GigExpand, any split files with parts in that account become unreadable.

## 10. Settings

*Available from: P1-I1 onwards; items added as features are built*

| Setting | What it does | Default |
|---|---|---|
| Drive letter & name | The letter and name shown in File Explorer | Chosen at setup |
| Start with Windows | Start GigExpand and connect the drive at sign-in | On |
| Placement policy | Most free space; fill accounts in order; per-folder rules | Most free space |
| Account reserve | Space to keep free in each account (for example for Gmail) | Set in P2-I1 |
| Cache location & size | Where cached files are kept and how much disk they may use | Set in P0-I3 |
| Bandwidth limits | Cap upload and download speeds | No limit |
| Split size (advanced) | Size above which files are split, and the size of each part | 256 MB |
| Notifications | Which events show Windows notifications | Important events |
| Crash reports | Send anonymous crash reports to help fix bugs | Off (opt-in) |

![Settings, Storage tab (wireframe, indicative)](fig/wf-07-settings.png){w=15}

### 10.1 What the current build shows (P1-I1)

The current development build (P1-I1) has one window. It shows the **storage engine** status (a green light and **Running** when all is well), the engine version, its local control address, how long it has been running and how many times it has been restarted. **Start**, **Stop** and **Restart** control the engine; if the engine stops unexpectedly, GigExpand restarts it by itself. A small settings form holds the drive letter and name, the split size and the cache, and shows the folder where the logs are kept. Accounts, the dashboard and the drive letter follow in P1-I2 to P1-I4.

![The P1-I1 development build with the engine running](fig/p1-i1-app-running.png){w=12}

## 11. Privacy & security

- **No servers.** GigExpand has no servers of its own. Files go directly between your PC and Google or Microsoft.
- **No passwords stored.** You sign in on the provider's own page. GigExpand receives a revocable access token.
- **Encrypted on your PC.** Tokens are stored encrypted, with the key protected by Windows Credential Manager.
- **You stay in control.** You can revoke access at any time in your Google Account (**Security → Your connections to third-party apps & services**) or your Microsoft account (**Privacy → Apps and services**).
- **Open source.** The code is public under GPL-3.0, so anyone can check what it does.

The full details are in the **GigExpand Privacy Policy**, published on the project website and in the app under **Help → Privacy Policy**.

## 12. Limitations

| Limitation | What it means for you |
|---|---|
| Total space | Never more than the combined free space of your accounts |
| Internet speed | Not as fast as a local SSD; first opens download the file |
| Split files | Files over 256 MB need all their accounts and open only through GigExpand |
| Google daily upload limit | Google allows about 750 GB of uploads per day; larger uploads continue the next day |
| Changes made elsewhere | Changes made on provider websites appear after a short delay |
| One PC at a time | No file locking between PCs in v1.0 |
| Google Docs, Sheets, Slides | Read-only exported copies |
| File-system features | No NTFS permissions or links; don't install programs or run databases on the drive |
| Sharing | Split files can't be shared via a provider link |
| Beta cap | While Google verification is pending, at most 100 users can connect Google accounts |
| Free space comes in pieces | Each part of a split file must fit in one account, so a nearly full account may not take a part; the dashboard shows the space you can really use |
| Editing large files | Changing part of a large file uploads the whole file again; keep often-edited large files (mail archives, virtual machine disks) elsewhere |
| Existing Google files (public version) | Shown only with your own Google client (Section 4.5); otherwise only files created or opened with GigExpand |

## 13. Troubleshooting

| Problem | Likely cause | What to do |
|---|---|---|
| The drive letter doesn't appear | WinFsp not installed, or the letter is in use | Open GigExpand; install WinFsp if prompted, or pick another letter in Settings |
| An account shows amber or red | Access expired or was revoked | Click **Reconnect** and sign in again |
| "Not enough space" when copying | Combined cloud space or local cache space is too low | Free space in your accounts or on your PC, or add another account |
| A file opens slowly | It's being downloaded for the first time | Wait for the download; use **Keep offline** for files you use often |
| A split file won't open | An account holding one of its parts is disconnected | Reconnect the account shown in **Where is my file?** |
| A change made on Google's website isn't shown | Changes are checked periodically | Wait a minute, or click **Refresh** in GigExpand |
| Google refuses the sign-in (user cap or blocked app) | The beta user limit is reached, or a work account policy applies | Use a personal account, or wait for the public release |

## 14. Frequently asked questions

#### Is GigExpand free?

Yes. It's free and open-source software (GPL-3.0).

#### Can Google or Microsoft see that I use GigExpand?

They can see that the app has access to your account, as with any connected app. GigExpand itself doesn't collect data about you.

#### What happens if I uninstall GigExpand?

Your files stay in your cloud accounts. Files up to 256 MB remain normal files you can open in the provider's website. Split files need GigExpand, or the open-source rclone tool, to be joined again.

#### Why can't I see my existing Google Drive files?

The public version uses a limited Google permission, so it sees only files created or opened with GigExpand. Your other files are safe and unchanged. To see them in the drive, connect with your own Google client (Section 4.5).

#### Can I use several Google accounts?

Technically yes, but some providers' terms restrict creating extra free accounts just to get more storage. Please respect each provider's terms.

#### Will more providers be supported?

Yes. Dropbox, Box, pCloud, MEGA and others are planned after v1.0.

## 15. Getting help

- Check **Troubleshooting** (Section 13) first.
- Report problems or ideas on the project's **GitHub Issues** page.
- Contact the publisher: **getgigexpand@gmail.com**.
- During the beta, use **Help → Send feedback** in the app.

## Glossary

| Term | Meaning |
|---|---|
| Account | One cloud storage account, for example your Google Drive |
| Cache | Local copies of recently used files that make the drive fast |
| Protected folder | A folder whose files are stored on two accounts |
| Split file | A file over 256 MB stored as parts in one or more accounts |
| WinFsp | The free driver that lets GigExpand appear as a drive letter |
| OAuth | The secure "sign in with Google/Microsoft" method; your password isn't shared |

## Revision history

| Version | Date | Changes |
|---|---|---|
| 0.1 | 24 Dec 2026 | First pre-release edition, written at the planning stage. Describes the planned v1.0 behaviour. |
| 0.2 | 24 Dec 2026 | Google permission in beta vs public version (4.1); new 4.5 'own Google client'; limitation, FAQ and Privacy Policy reference added. |
| 0.3 | 24 Dec 2026 | Product renamed from MyCloud Unify to **SpaceIt**; default drive name is now **SpaceIt**. No change in behaviour. |
| 0.4 | 24 Dec 2026 | Product renamed from SpaceIt to **GigExpand**. Aligned to the P0-I3 wireframes (setup steps, dashboard, Transfer centre, Settings, with pictures); default drive letter G:; new 10.1 on the P1-I1 build; two new limitations from the proof of concept. |
