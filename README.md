# Mutual Wi-Fi Sharing

Cross-platform local file sharing for Windows, Linux, Android and iOS.

## Product decisions

- First MVP target: Windows desktop host plus Windows and Android clients.
- Later platform targets: Linux desktop and iOS. iOS packaging needs a Mac and Xcode.
- Local-network transfers work without internet or cloud.
- The owner starts and stops sharing. Only selected folders are shared.
- New peers need pairing and owner approval. Each device and folder has independent permissions.
- First editor mode opens a remote text file and saves a new version with conflict detection. Simultaneous co-editing is a later project.
- Initial file permissions are list, read, upload, modify and delete. Each is separately granted. No access is the default.
- Windows minimum target: Windows 10 22H2. Android minimum: Android 10 / API 29. Linux baseline: Ubuntu 22.04. iOS baseline: iOS 16.
- Preliminary app IDs: app.mutualwifi.desktop, app.mutualwifi.android and app.mutualwifi.ios. Confirm store naming before public release.
- User-visible package names: Windows MSI/EXE, Linux AppImage and DEB, Android APK/bundle, iOS signed IPA/archive.
- Signing keys stay outside Git and are supplied only through a protected local store or CI secret store.
- Initial transfer size limit: 1 GiB per item. Raise it after streaming, quota and failure recovery are validated.
- Initial version history: keep the latest 10 committed revisions per file, configurable by the owner.

## Workspace map

- docs/UI_SPEC.md: user flows, screen layouts and accessibility.
- docs/PROTOCOL_SPEC.md: v1 LAN HTTPS API, limits, path rules, transfer format, editing and audit fields (draft).
- docs/SECURITY_DESIGN.md: TLS 1.3, ECDSA P-256 identity, pairing, sessions, revocation and OS key storage (draft).
- docs/THREAT_MODEL.md: STRIDE analysis, abuse cases and review checklist (draft).
- ARCHITECTURE.md: platform direction, protocol outline and roadmap.
- PROJECT_TODO.md: phase checklist and exit criteria.
- protocol/: OpenAPI 3.1 spec, JSON Schemas, compatibility fixtures and validator script.
- crates/: shared Rust workspace crates.
- apps/desktop/: Tauri desktop application.
- apps/android/: native Android application.
- apps/ios/: native iOS application and later File Provider extension.
- adr/: architecture decision records.

## Setup status

Phase 0 setup is complete. Git, Node/npm, Rust stable, Visual Studio C++ tools, Android Studio, its JDK and Android SDK are available. The project is connected to GitHub and hosted CI passes on Windows and Linux. The `main` branch requires both CI jobs. The repository is public because GitHub Free does not provide branch protection for private repositories. A Mac/Xcode environment is needed for the later iOS build phase.

Phase 1 requirements, roles, permissions, screen actions, success and error states, platform wireframes, accessibility rules and the iOS Files integration decision are documented in docs/UI_SPEC.md. Hands-on keyboard, screen-reader and text-scaling review remains for when a runnable UI prototype exists.

Phase 2 protocol and security design drafts are set up across `docs/PROTOCOL_SPEC.md`, `docs/SECURITY_DESIGN.md`, `docs/THREAT_MODEL.md`, `adr/`, `protocol/` (OpenAPI 3.1, JSON Schemas, fixtures, validator), and `crates/shared-protocol`. Independent security review and formal freeze remain open before starting Phase 3 implementation.

See PROJECT_TODO.md for current completion status and the next setup actions.
