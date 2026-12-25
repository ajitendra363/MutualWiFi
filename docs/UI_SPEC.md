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
