# GigExpand

> [!WARNING]
> **Draft v0.3: not yet in force**
> This is a working draft, prepared at the planning stage. It is not legal advice. Before publication it must be: (1) reviewed in P0-I1, ideally by a legal adviser familiar with your country's data-protection law; (2) updated with the effective date (the publisher details below were added on 24 Dec 2026); (3) checked against the final app behaviour. Text in square brackets is a placeholder.

## Privacy Policy

**Effective date:** [date of publication] · **Version:** 0.3 (draft) · **Applies to:** the GigExpand desktop app for Windows and its website

GigExpand ("the app") is a free, open-source Windows app that combines storage from your cloud accounts, such as Google Drive and Microsoft OneDrive, into one drive on your PC. It is published by **Ajay Bharat Uniyal**, an individual developer ("we", "us").

### Summary

- **We do not run servers for the app, and we do not receive your files or your account data.** Your files travel directly between your PC and your cloud provider.
- **We do not collect analytics, sell data or show ads.**
- The data the app needs (sign-in tokens, file lists, cached files and settings) is **stored only on your PC**, under your control.
- **Crash reporting is off unless you turn it on.**
- You can disconnect the app from your accounts, and delete everything it stored locally, at any time.

## 1. Who is responsible

The app and this policy are provided by **Ajay Bharat Uniyal** (individual publisher). Contact: **getgigexpand@gmail.com**.

Because the app processes your data on your own device, and we never receive it, we do not act as the controller of your cloud files or account data when you use the app. We are responsible for the limited data described in Section 6 (support emails and optional crash reports) and for the design of the app.

## 2. Data the app accesses in your cloud accounts

When you connect an account, you sign in on the provider's own page, and the provider asks you to approve specific permissions. **The app never sees your password.** The provider gives the app an access token, which you can revoke at any time.

| Provider | Permissions requested | Why |
|---|---|---|
| Google Drive (beta and own-client mode) | See, edit, create and delete all your Google Drive files (`drive` scope) | To show your existing files in the combined drive and to store new files |
| Google Drive (public version, default) | See, edit, create and delete only the Drive files you use with this app (`drive.file` scope) | To store and manage files created through the app |
| Google (all modes) | Basic account information: email address [to be confirmed in P0-I1] | To label the account in the app so you can tell accounts apart |
| Microsoft OneDrive | Read and write your files (`Files.ReadWrite`); stay signed in (`offline_access`); basic profile (`User.Read`) [final list confirmed in P0-I1] | To show and store files, keep the connection working and label the account |

Using these permissions, the app reads and writes **file contents, file and folder names, sizes, dates and checksums**, and your **storage quota** (used and free space). It does this only to provide the features you use: the combined drive, the dashboard, splitting, protected folders and transfers.

## 3. Data stored on your PC

| Data | Purpose | Where | Kept until |
|---|---|---|---|
| Access and refresh tokens | Keep your accounts connected | Encrypted app configuration; the encryption key is protected by Windows Credential Manager | You remove the account or uninstall the app |
| File list (metadata) cache | Show the drive quickly | App data folder on your PC | Refreshed automatically; deleted on uninstall |
| File content cache | Fast opening, editing, streaming and offline use | The cache folder you choose | Removed automatically by the cache-size and age settings; you can clear it in Settings |
| Split-file metadata | Reassemble files larger than 256 MB | Small metadata files stored **in your cloud accounts** alongside the parts | You delete the file |
| Settings | Your preferences | App data folder | You reset the app or uninstall it |
| Diagnostic logs | Troubleshooting | App data folder; rotated automatically [retention to be set, for example 14 days] | Overwritten by rotation; deleted on uninstall |

Logs may contain file and folder names. They stay on your PC and are **never sent automatically**. You may choose to attach them to a support request.

## 4. Information from Google APIs: Limited Use

GigExpand's use and transfer to any other app of information received from Google APIs will adhere to the **Google API Services User Data Policy**, including the **Limited Use** requirements. In particular:

- Google user data is used **only to provide and improve the user-facing features** of the app described in this policy.
- Google user data is **not transferred** to anyone, except as needed to provide those features, to comply with the law, or with your explicit consent. Because the app runs on your PC, the data is not transferred to us.
- Google user data is **not used for advertising**, **not sold**, and **not used to develop, improve or train generalised artificial-intelligence or machine-learning models**.
- **No person reads your Google data**, unless you explicitly ask for it (for example by sending us a log file for support), or unless it is needed for security purposes or to comply with the law.

The same commitments apply to data from Microsoft and any other provider.

## 5. Data shared with third parties

We do not share or sell your data. The app does communicate with these services:

- **Your cloud providers** (Google, Microsoft) receive your files and requests, because that is where your files are stored. Their own privacy policies apply.
- **Update checks.** The app checks for new versions through the Microsoft Store or GitHub Releases. These services can see your IP address and the app version, as with any download.
- **Our website** is hosted on GitHub Pages. GitHub may log visits; the GitHub Privacy Statement applies.

## 6. Data we may receive

- **Support requests.** If you email **getgigexpand@gmail.com** or open a GitHub issue, we receive what you send (for example your email address, message and any attachments). We use it only to answer you, and we delete support emails [within 12 months] after the request is resolved. GitHub issues are public, so please don't post personal data there.
- **Crash reports (opt-in only).** If you turn on crash reporting, the app sends technical details when it crashes: app version, Windows version, and error and stack information. **It doesn't send file contents, file names or account details.** [Crash-reporting service to be decided; named here before the feature is released.] You can turn it off at any time in Settings.

## 7. Security

Tokens are encrypted on your PC. All communication with cloud providers uses encrypted HTTPS connections. The app's source code is public (GPL-3.0), so it can be independently reviewed. No method of storage or transmission is completely secure, but we design the app to minimise data and keep it on your device.

## 8. Your choices and rights

- **Disconnect an account:** in the app, choose **Accounts → Remove**. You can also revoke access in your Google Account (**Security → Your connections to third-party apps & services**) or your Microsoft account (**Privacy → Apps and services**).
- **Delete local data:** clear the cache in Settings, or uninstall the app. Uninstalling removes the app's settings, tokens, logs and cache.
- **Your files remain yours:** removing the app doesn't delete files from your cloud accounts.
- **Data-protection rights:** depending on where you live (for example under the GDPR or UK GDPR), you may have rights to access, correct, delete or object to the processing of personal data we hold about you. That is normally limited to support emails and optional crash reports. To exercise them, contact **getgigexpand@gmail.com**. You may also complain to your local data-protection authority.

## 9. Children

The app is not directed at children under 13 (or the minimum age in your country). It relies on the age rules of your Google and Microsoft accounts.

## 10. Changes to this policy

If we change how the app handles data, we will update this policy, change the effective date and describe the change in the release notes. Significant changes will also be shown in the app before they take effect.

## 11. Contact

**Ajay Bharat Uniyal** · **getgigexpand@gmail.com** · Project page: `github.com/gigexpand/gigexpand-2`

## Revision history

| Version | Date | Changes |
|---|---|---|
| 0.1 | 24 Dec 2026 | First draft at the planning stage. To be reviewed in P0-I1 and published before any external user connects an account. |
| 0.2 | 24 Dec 2026 | Product name changed from MyCloud Unify to **SpaceIt**; project page address updated. No change in data handling. |
| 0.3 | 24 Dec 2026 | Product name changed from SpaceIt to **GigExpand**; project page address updated. No change in data handling. |
