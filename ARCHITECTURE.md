# Mutual Wi-Fi Sharing: product and architecture plan

## Product goal

Build four installable applications for Windows, Linux, Android and iOS. Devices can act as a sharing host and a client when the operating system allows it. A host shares chosen files and folders while it is running. Peers can browse, copy, upload, edit, save and, when granted, delete those resources over a local network without cloud storage or a USB cable.

The first editing mode is remote open, edit and save. Simultaneous Google Docs style collaboration is a later feature with a separate conflict and merge design.

## Applications and implementation choices

| App | UI | Host and client integration | Package |
|---|---|---|---|
| Windows | Tauri 2 with React and TypeScript | Rust local service, filesystem picker and Windows protected secrets | Signed MSI or EXE |
| Linux | Tauri 2 with React and TypeScript | Same Rust service and UI, Linux keyring and filesystem integration | AppImage plus DEB |
| Android | Kotlin and Jetpack Compose | Kotlin service and client, Android document picker, Keystore, foreground service while hosting | APK and Play bundle |
| iOS | SwiftUI | Native client and foreground-only host, Keychain and Files document picker. Use a File Provider extension for Files app integration after MVP | Xcode archive / IPA |

Desktop and mobile share the HTTP API, data model and wire protocol. They share product behavior and design tokens. Each platform uses its native file and secret APIs. iOS development, signing and IPA export require macOS with Xcode.

## Local network protocol

All transfers use HTTPS over the local network. Every installation generates a stable device key. An IP address is only a route. It is never the device identity.

1. Host starts explicitly and binds only to user-selected private-network interfaces.
2. Devices discover the service with DNS-SD / mDNS or scan a QR code containing an endpoint, host identity and short-lived pairing challenge.
3. Client verifies the host key fingerprint shown by the owner. A new device request appears on the host.
4. Owner approves that device and chooses a share and its independent permissions.
5. Every request authenticates the device and checks the current share permission and expiry.
6. Transfer data is streamed in bounded chunks. The receiver checks SHA-256 and commits through a temporary file and atomic rename.
7. Revoking a device or stopping the host blocks new requests, invalidates active sessions and safely ends transfers.

Use TLS 1.3 and platform-supported device key storage. Do not invent a cryptographic protocol or trust a hostname/IP alone. Keep a manual address fallback when discovery is unavailable. Do not set up router forwarding or cloud relay by default.

### API surface

- Pairing: POST /v1/pairing/requests, GET /v1/pairing/requests, POST /v1/pairing/requests/{id}/approve
- Devices: GET /v1/devices, DELETE /v1/devices/{id}
- Shares: GET /v1/shares, POST /v1/shares, PATCH /v1/shares/{id}, DELETE /v1/shares/{id}
- Files: GET /v1/shares/{id}/entries?path=..., GET /v1/shares/{id}/content?path=...
- Transfers: POST /v1/transfers, PUT /v1/transfers/{id}/chunks/{index}, POST /v1/transfers/{id}/commit, POST /v1/transfers/{id}/cancel
- Editing: GET /v1/shares/{id}/document?path=... returns content, ETag and version. PUT saves with If-Match for optimistic conflict detection.
- Events: authenticated WebSocket /v1/events reports share changes, device status and transfer progress. It reports file change notifications. It does not imply collaborative multi-cursor editing.

Use opaque resource IDs and relative paths below an authorized share root. Reject traversal, links that escape the root, reserved device paths and writes through unapproved shares. Do not expose local absolute paths, tokens or file contents in logs.

## File handling and editing

Remote copy and paste uses the app's clipboard/file picker integration and a transfer manifest. A paste to a remote folder requires upload permission. Paste to a local destination uses the platform file picker or clipboard. Multiple-file paste creates a transfer per item with a visible overall status.

Text editing starts with UTF-8 .txt, .md, .json, .xml, .py, .java, .js, .ts, .html and .css. Save submits the version read earlier. If its ETag changed, show a conflict and let the user reload, save a separate copy, or explicitly overwrite when modify permission is present. Preserve a local recovery copy before overwrite.

Word, Excel and PDF editing opens an installed compatible editor after download. Saving an edited copy back is a separate, explicit upload. Native in-place integrations can be evaluated later. Photos, video and audio get previews when the operating system supports them.

Live co-editing is outside the first release. A later design must define document operations, reconnect behavior and conflict-free merges before claiming simultaneous collaboration.

## Permission model

Permissions are set separately for every device and share:

- list shows names and basic metadata.
- read downloads and previews content.
- upload creates files and folders.
- modify changes or replaces existing files.
- delete removes files and folders.

Default is no access. Read-only requires explicit approval. Delete is never inferred from write access. Owners can expire or revoke a grant immediately. iOS and Android can only expose locations selected through their document-provider APIs. An app cannot promise unrestricted access to the whole phone.

## MVP acceptance

1. Windows host and Windows/Android clients pair with verified device identity without internet.
2. Selected folders only are visible. Every operation checks the specific permission.
3. Multiple files copy in either direction with progress, cancellation, size limits and integrity checks.
4. A text file can be edited remotely and saved with a clear conflict if another edit won the race.
5. Stop and revoke block later access. Network loss can safely restart a transfer or report that it needs restarting.
6. Linux follows the same API. iOS client follows the same API with Apple file-picker and background limits documented.
7. No public release until path-boundary, permission, authentication, transfer and platform security review is complete.

## Delivery order

1. Freeze and document protocol, identity, permission and conflict rules.
2. Implement and review the Windows host plus a small Windows client.
3. Ship Android client and foreground host, then test real Android hardware.
4. Port the shared wire protocol and product UI to Linux.
5. Build and test the native iOS client on a Mac. Add Files integration only after provider-extension review.
6. Add resumable transfers, richer history and a separately specified live-collaboration mode.

## Existing workspace status

Phase 0 setup, Phase 1 requirements/UX, and the internally reviewed Phase 2 v1 design baseline are complete. Phase 2 artifacts include `docs/PROTOCOL_SPEC.md`, `docs/SECURITY_DESIGN.md`, `docs/THREAT_MODEL.md`, `docs/PHASE2_REVIEW.md`, ADRs in `adr/`, OpenAPI 3.1 + JSON Schemas + fixtures in `protocol/`, and zero-dependency shared protocol types plus a path validator prototype in `crates/shared-protocol`. External specialist review is recommended before implementing platform TLS verifiers and filesystem containment; independent security review and penetration testing remain release gates. No installable desktop or mobile application has been implemented yet.
