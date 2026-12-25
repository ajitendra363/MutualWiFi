# UI and user-flow specification

## Design direction

Use one product identity on all platforms, then use the platform's normal controls and navigation. Keep screens quiet and task-focused. Important status and the main action appear before advanced options.

- Product name: Mutual Wi-Fi
- Voice: plain English in first release, short labels and direct action descriptions
- Brand colors: midnight navy #14253E, deep slate #20344D, mint #54E0BB, surface #F1F5F8, text #17283D
- Use mint for the active state and main safe action. Use red only for destructive actions.
- Minimum touch target: 44 by 44 points. Desktop controls support keyboard navigation.
- Never show a raw token or private key. Show the host fingerprint only at first pairing and in a details screen.
- Every waiting, empty, error, success, offline and permission-denied state gets a visible explanation and next action.

## Flow A: host shares a folder

1. Owner opens Home and sees Sharing off.
2. Owner taps Share a folder and selects a directory with the native picker.
3. App shows the folder name and who can connect. Owner chooses Start sharing.
4. App shows a QR code plus a human-readable connection code. It shows the selected network and a Stop sharing action.
5. A peer requests pairing. The host shows the peer name, identity fingerprint and requested folder/permission.
6. Owner approves or rejects. Approval screen starts from No access and offers separate List, Download, Upload, Edit and Delete controls.
7. Dashboard shows approved peers and current transfer status.
8. Stop sharing closes the listener and reports active transfers before stopping them. Shared source files stay in place.

## Flow B: peer pairs and browses

1. Peer taps Scan QR or enters a local address/code.
2. App verifies the host fingerprint. First connection requires the peer to compare/confirm the displayed fingerprint.
3. Peer sends a pairing request with a device name.
4. Peer sees Waiting for approval. Host sees a request card with Approve and Reject.
5. After approval, peer sees only granted folders.
6. Peer can select one or more files and choose Download. Upload is shown only when Upload permission is granted.
7. A revoked peer sees Access removed and cannot use a stale session.

## Flow C: copy and paste

1. In the remote file list, user selects one or more files and presses Ctrl+C or chooses Copy.
2. App records the selected remote resource IDs and displays a copy count.
3. User navigates to a local or remote destination and presses Ctrl+V or chooses Paste.
4. For remote paste, app checks Upload for new files. Replacing an existing file needs Modify and a clear confirmation. Deletion is never part of paste.
5. A transfer queue shows item names, progress, cancel, retry and results.
6. Incomplete transfers remain temporary and are cleaned up. Completed content appears only after integrity verification.

## Flow D: remote text edit and save

1. User selects a supported text/code file and chooses Edit.
2. App downloads the file into an app-managed working copy with its source version and ETag.
3. Editor shows a file name, dirty-state marker and Save action. The source device remains unchanged while typing.
4. Save requires Modify permission and submits If-Match with the original ETag.
5. If unchanged, the host atomically saves a new version. App confirms the new version and timestamp.
6. If the file changed remotely, app preserves the user's draft and offers Reload, Save as a copy, or Replace when Modify is granted.
7. The owner can inspect and restore a retained version.

## Flow E: create or remove a share

- Create: native picker, friendly share name, access duration, device selection, permission toggles and review.
- Edit: change path/name/duration/grants with a clear summary before saving.
- Remove: explain that future requests stop. Ask confirmation. Do not delete the owner's original files.
- Device revoke: show the device name and last seen time. Confirm that its active sessions and transfers will be stopped.

## Error and recovery states

- Wrong fingerprint: stop before sending credentials. Show both short fingerprints and how the owner can confirm the expected one.
- Expired or already-used pairing code: explain that the code expired and offer a fresh request.
- Host offline or interface changed: preserve the selected files and report that the host must reconnect. Never trust a changed identity because an IP changed.
- Connection drops during transfer: preserve a safe transfer checkpoint when available. Otherwise keep the source, remove or mark the incomplete temporary destination, and offer Retry.
- Destination already exists: never silently overwrite. Offer a new name or ask for Modify permission and a separate replace confirmation.
- Disk full, quota or file-size limit: cancel safely, name the affected item and explain that the original file remains unchanged.
- Permission removed during an operation: stop future chunks and commit. Tell the client access was revoked without showing private host paths.
- Host stops: show which transfers ended and leave originals and committed files in place.
- Host busy or port unavailable: offer another private interface or port for owner review. Do not fall back to a public interface.

## Screen-by-screen action and state map

Every screen has a visible next action in its empty, waiting, success and failure states. Keep permission-gated controls hidden or disabled with a short explanation.

| Screen | Main user action | Success state | Empty / waiting state | Error state and next action |
|---|---|---|---|---|
| Desktop Home | Start sharing or connect to a device | Sharing card shows selected network, folder count and connected devices | Sharing off explains that nothing is available until a folder is selected; no devices offers Pair a device | Host start failure names the issue and offers retry or network settings |
| Select folder | Pick a folder with the native picker | Selected folder name and location summary appear for confirmation | Picker cancellation returns to Home without changing shares | Unavailable or unreadable folder explains the issue and offers another folder |
| Share settings | Choose devices, duration and permissions, then start | Share appears in the dashboard with granted access summary | No devices explains that the share can be prepared while waiting for pairing | Invalid grant or host failure preserves the draft and offers correction or retry |
| Pairing request | Owner reviews device and requested access; approve or reject | Device appears with only the explicitly granted permissions | No pending requests says new requests will appear here | Expired request explains expiry and lets the peer request again |
| Connect / fingerprint | Scan QR or enter connection code; compare fingerprint | Verified host opens a pairing request flow | Camera unavailable offers manual code entry; waiting screen says approval is pending | Fingerprint mismatch stops connection and tells user to verify with the owner; never offer trust-on-IP |
| Device list / details | Inspect access or revoke a device | Updated access summary or a revoked confirmation is shown | No approved devices offers pairing guidance | Revoke failure keeps the prior state visible and offers retry; stale sessions are not reported as revoked |
| Remote file browser | Navigate, select, copy, download or upload | Breadcrumb and file list update; transfer queue confirms queued items | Empty folder explains it contains no visible items; no granted folders explains access is awaiting owner | Network loss preserves selection and offers reconnect; access removal explains that owner approval is needed |
| Transfer queue | Monitor, cancel or retry a transfer | Completed items show destination and integrity-checked completion | No transfers says files will appear here after an action | Failure names the item and reason, preserves the source, and offers retry when safe |
| Text editor | Edit and save with the shown version | Saved state shows updated version and time | Loading state identifies the file and can be cancelled | Version conflict keeps the draft and offers Reload, Save as a copy, or permitted Replace |
| Android / iOS Home | Scan/connect or share a folder | Shows nearby approved devices and current host state | No devices or shares gives one direct next action | Permission denial explains the needed system permission and links to the relevant setting when available |
| Mobile document picker | Select a folder or file through the OS picker | Selected location and granted duration are summarized | Picker cancellation leaves the app unchanged | Expired or revoked URI access asks user to select the location again |
| Mobile files / transfers | Browse, select, transfer or cancel | Results and progress are announced and visible | Empty folder or queue explains the next action | Network/background interruption reports whether retry is safe and preserves local drafts |
| Settings / activity | Review network, accessibility, and recent actions | Changes show a saved confirmation; activity shows a human-readable result | No activity explains that sharing actions will appear here | Invalid or unavailable setting retains the previous value and shows how to recover |

### iOS Files integration decision

The iOS MVP browses selected locations inside Mutual Wi-Fi using the native document picker and security-scoped bookmarks. A Files app network location / File Provider extension is deferred until a separate prototype validates provider lifecycle, background behavior and review requirements. This keeps the first iOS client aligned with documented iOS limits.

### Permission roles

| Role | Can do | Cannot do by default |
|---|---|---|
| Resource owner | Select local roots, start/stop host, approve devices, grant/revoke per-share permissions, inspect activity | Expose unselected roots or grant access implicitly |
| Paired device | Browse and operate only within its explicit per-share grants | Access other shares, elevate its own grants, or continue after revocation |
| Temporary guest | Use a specifically invited, time-limited grant if enabled later | Pair indefinitely or receive access to other devices/shares |
| Local administrator | Change local host/network settings and manage local app state | Bypass the resource owner's per-share approval model |

## Windows desktop wireframe

```text
┌─────────────────────────────────────────────────────────────────┐
│ Mutual Wi-Fi                 Help   Settings                    │
├──────────────┬──────────────────────────────────────────────────┤
│ Home         │  Your sharing space                 ● Sharing off │
│ My devices   │  Keep selected folders available on your network │
│ Transfers    │                                                  │
│ Activity     │  [ Share a folder ]  [ Connect to a device ]      │
│ Settings     │                                                  │
│              │  Devices                                          │
│              │  No approved devices yet         [ Pair a device ]│
│              │                                                  │
│              │  Recent activity                                  │
│              │  Transfers, share edits and access approvals      │
└──────────────┴──────────────────────────────────────────────────┘
```

Remote browser state replaces the main content with a breadcrumb, search field, selection count, file table/list, Copy, Paste, Download and permission-gated actions. Keep the current device and owner visible.

Editor wireframe: breadcrumb and file name at top, Save plus version indicator, large accessible editor, and a conflict banner which preserves the unsaved draft.

## Android wireframe

```text
┌──────────────────────────────────┐
│ Mutual Wi-Fi          Profile    │
├──────────────────────────────────┤
│ Sharing on                       │
│ Pixel 8 · Home Wi-Fi             │
│ [ Scan to connect ]              │
│ [ Share a folder ]               │
├──────────────────────────────────┤
│ Shared by nearby devices         │
│ Laptop · 3 folders           ›   │
│ Work PC · 1 folder           ›   │
├──────────────────────────────────┤
│ Transfers          Activity       │
└──────────────────────────────────┘
```

On mobile, use a bottom navigation bar: Home, Files, Transfers, Settings. Show foreground-service status and a persistent Android notification while the user actively hosts. Use the system document picker and show the specific selected locations.

## iOS wireframe

Use the same content order as Android with native navigation bars, SF Symbols and the Files document picker. Clearly label when iOS background rules pause hosting or transfers. Keep a future File Provider screen separate from the initial app-internal Files view.

## Linux wireframe

Use the desktop screen layout and keyboard behavior from Windows. Use GTK-native picker dialogs and the Linux keyring. Provide a menu-bar/tray indicator only when the desktop environment supports it.

## Permission and confirmation copy

- List: “See file and folder names.”
- Read: “Open or download files.”
- Upload: “Add new files.”
- Modify: “Replace or save changes to existing files.”
- Delete: “Remove files from the shared folder.”
- Stop: “Stop now? Connected devices will lose access. Files on this computer will stay as they are.”
- Edit conflict: “This file changed after you opened it. Your draft is saved here. Reload, save a separate copy, or replace the latest version if you have permission.”

## Accessibility and responsive rules

- Meet WCAG 2.2 AA contrast for web-based content and equivalent platform guidance for native controls.
- Pair each icon with a text label. Do not convey connection state by color alone.
- Tab/Shift+Tab and arrow keys navigate desktop file lists. Enter opens, Space selects and Ctrl+C/Ctrl+V copy/paste within the app.
- Provide accessible names, focus order, live transfer announcements and reduced-motion support.
- Respect system text scaling. At 320-point mobile width, stack cards and keep primary actions visible.
- Screen-reader users hear filename, type, size, selected state and available actions.

## UX review checklist

- [ ] Five-second check: a first-time user can find Share a folder.
- [ ] Pairing code and fingerprint explain where to verify them.
- [ ] No-access and empty states explain the next step.
- [ ] Read/write/delete labels explain their effect in ordinary words.
- [ ] Remote edit never hides an unresolved conflict or loses a draft.
- [ ] Stop, revoke and delete describe consequences before confirmation.
- [ ] Desktop keyboard and screen-reader review passes.
- [ ] Android and iOS large-text and screen-reader review passes.
