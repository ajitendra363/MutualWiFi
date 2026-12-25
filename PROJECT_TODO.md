# Mutual Wi-Fi Sharing: start se release tak TODO

Har task complete hone par checkbox tick karo. Agla phase tab shuru karo jab us phase ka exit check pass ho.

## Phase 0: Project setup

- [x] Product ka pehla version decide karo: local network only, no cloud, host start/stop user ke control mein.
- [x] MVP mein Windows host aur Windows/Android client rakho. Linux aur iOS ko baad ke phases mein ship karo.
- [x] Git repository banao. Branch abhi `main` hai. Remote hosting, branch protection aur pull-request checks repo host choose hone par set karne hain.
- [x] App identifier, product name, versioning aur release signing-key storage policy likho. Store identifiers provisional hain.
- [x] Windows, Linux, Android test devices aur supported OS minimum versions decide karo.
- [x] Git, Node LTS, Android Studio, bundled JDK aur Android SDK install/locate ho gaye. Android SDK mein platform android-37.0, build-tools 36.0.0 aur adb available hain.
- [x] Rust stable toolchain install ho gaya. Cargo aur rustc version user ke PowerShell mein verify hue.
- [x] Visual Studio Community 2026 mein MSVC C++ x64/x86 tools aur Native Desktop workload already installed hain. Build Tools dobara download karne ki zarurat nahi.
- [ ] iOS build ke liye Mac, Xcode aur Apple signing account arrange karo. Windows host par local Xcode setup possible nahi hai.
- [x] Starter CI scaffold check workflow add hua. Formatting, lint, unit tests, dependency scan aur artifact archive code ke baad configure karne hain.

**Exit check:** clean checkout se har contributor development environment chala sake aur CI basic checks pass kare.

**Status:** Phase 0 complete. GitHub Actions ne Windows aur Ubuntu checks pass kiye. `main` branch par dono checks required hain. Repository abhi public hai, kyunki GitHub Free private repositories par branch protection enable nahi karta.

## Phase 1: Requirements aur UX

- [x] Roles likho: resource owner, paired device, temporary guest, local administrator.
- [x] Har operation ke liye permissions final karo: list, read, upload, modify, delete. Default no access rakho.
- [x] Pairing, approval, folder grant, transfer, remote edit, conflict, revoke aur server-stop flows draw karo.
- [x] Error flows define karo: wrong fingerprint, expired code, network drop, disk full, file exists, permission revoke.
- [x] Desktop aur phone ke wireframes banao. Ordinary user ko IP, token ya certificate details type na karne padhein.
- [x] Accessibility: keyboard-only desktop use, screen-reader labels, text scaling aur color contrast include karo.
- [x] Decide karo ki Files app integration iOS MVP mein chahiye ya iOS app ke andar browse karna pehle kaafi hai.

**Exit check:** har screen ka user action, success state aur error state documented ho. **Passed:** `docs/UI_SPEC.md` mein desktop/mobile screen-state map, roles, permission wording, recovery paths aur iOS Files integration decision documented hain.

**Status:** Phase 1 documentation complete. Actual keyboard/screen-reader/device-scale review needs a runnable UI prototype and is tracked with UI implementation; it is not claimed as a completed usability test.

## Aaj ka setup progress

- [x] Git repository `main` branch par initialize hui.
- [x] Product decisions, minimum OS, app IDs, package formats aur signing-key policy README mein record hue.
- [x] Workspace folders scaffold hue.
- [x] Starter GitHub Actions scaffold check add hua. Isme abhi Rust/npm test jobs nahi hain.
- [x] Phase 1 ke user flows, error states, permissions, desktop/mobile wireframes aur accessibility rules docs/UI_SPEC.md mein likhe gaye.
- [x] Rust stable toolchain install hua. Rust workspace formatting aur offline compile check pass hue.
- [x] Android SDK aur JDK available hain. Android Studio bundled JDK 25, SDK platform android-37.0, build-tools 36.0.0 aur adb mili.
- [x] Git remote set karke branch protection aur CI ka pehla live run enable karo.
- [ ] UX checklist ko actual prototype par review karo (UI prototype banne ke baad).

Phase 0 aur Phase 1 documentation complete hain. Local Windows/Android development setup, Rust workspace aur hosted CI ready hain. iOS ke liye Mac/Xcode Phase 7 ki dependency hai. Phase 1 UX checklist ka hands-on review UI prototype banne ke baad hoga.

## Phase 2: Protocol aur security design

- [x] Ek shared API specification banao. Request/response JSON, errors, limits aur versioning define karo. (`docs/PROTOCOL_SPEC.md`, `protocol/openapi.json`, `protocol/schemas/`, `protocol/fixtures/`)
- [x] Device identity aur pairing ka vetted design choose karo. Custom cryptography mat banao. (`docs/SECURITY_DESIGN.md`, `adr/0001-transport-and-device-identity.md`)
- [x] TLS 1.3, certificate identity verification aur fingerprint-confirmed first pairing ka internal design review complete karo. (`docs/PHASE2_REVIEW.md`; platform implementation review remains a Phase 3 gate.)
- [x] Pairing codes short-lived, one-use, high-entropy aur rate-limited rakho. (Defined in `docs/PROTOCOL_SPEC.md` and `docs/SECURITY_DESIGN.md`.)
- [x] Session expiry, refresh, credential storage aur instant revocation define karo. (`docs/SECURITY_DESIGN.md`)
- [x] Path rules define karo. Traversal, symlink/reparse-point escape, reserved names aur share root escape reject karo. (`adr/0004-path-canonicalization-and-share-isolation.md`, `protocol/fixtures/path-vectors.json`, `crates/shared-protocol/src/path.rs`)
- [x] Transfer format define karo: chunks, SHA-256, limits, temporary staging, atomic commit, retry aur resume. (`docs/PROTOCOL_SPEC.md`, `adr/0003-chunked-transfers-and-optimistic-locking.md`)
- [x] Editing ke liye ETag/version aur `If-Match` save rule define karo. (`docs/PROTOCOL_SPEC.md`, `protocol/schemas/document.schema.json`)
- [x] Audit fields define karo. Password, private key, token aur file contents log na hon. (`protocol/schemas/audit-event.schema.json`, `protocol/fixtures/api-vectors.json`)
- [x] Threat model aur abuse cases ka internal review complete karo. (`docs/THREAT_MODEL.md`, `docs/PHASE2_REVIEW.md`; independent security testing remains in Phase 8.)

**Exit check:** protocol spec aur threat model internal review ke baad v1 design baseline ke roop mein freeze hon. **Passed.** Mobile/desktop implementation isi spec ko follow kare; platform certificate verifier aur filesystem containment code Phase 3 review/test gate se guzrenge.

**Status:** Phase 2 complete as an internally reviewed design baseline. This is not external certification or penetration testing. The zero-dependency Rust path validator is a prototype: Unicode NFC enforcement and OS handle-anchored filesystem resolution remain Phase 3 implementation work; independent security review and penetration testing remain Phase 8 release gates.

## Phase 3: Shared foundation

- [ ] Security-focused engineer se provisional TLS client-certificate verifier, cross-platform pinning aur path containment implementation plan review karao before those security-sensitive code paths ship.
- [ ] SQLite schema aur migrations banao: devices, pairing, shares, grants, transfers, revisions aur audit events.
- [ ] Implement shared NFC path validation and handle-anchored, no-follow filesystem containment on each host platform.
- [ ] Common API error model aur request IDs banao.
- [ ] Host lifecycle banao: explicit start/stop, health check, clean shutdown, safe active-transfer cancellation.
- [ ] Interface listing aur selected private interface binding banao. Public interfaces par automatic bind na ho.
- [ ] Discovery add karo: mDNS/DNS-SD aur manual address/QR fallback.
- [ ] Pairing request/approve/reject aur per-device credential issuance implement karo.
- [ ] Har read/write request par permission dobara check karo.
- [ ] Logs se secrets hatao. Config aur credential files ko OS ACL/key store se protect karo.

**Exit check:** automated local tests unknown devices ko reject karein, approved test device ko sirf granted resource tak access de aur revoke ke baad access band ho.

## Phase 4: Windows MVP

- [ ] Tauri 2 + React + TypeScript desktop shell aur Rust local service banao.
- [ ] Dashboard: server start/stop, connection state, selected Wi-Fi interface, device requests.
- [ ] Windows native folder/file picker se selected resource grant karo.
- [ ] Device approve/reject screen aur har folder ke separate permission toggles banao.
- [ ] File browser: folder navigate, search, multi-select, copy, paste, upload, download, rename aur create folder.
- [ ] Delete button tabhi active ho jab explicit delete permission ho. Confirmation dikhao.
- [ ] Transfer queue mein progress, speed, cancel, retry aur failure reason dikhao.
- [ ] Remote text editor `.txt`, `.md`, `.json`, `.xml`, `.py`, `.java`, `.js`, `.ts`, `.html`, `.css` se shuru karo.
- [ ] Save par ETag bhejo. Conflict aaye toh reload, new copy, ya explicitly allowed overwrite options dikhao.
- [ ] File watcher se remote changes refresh karo. Watcher event ko live collaborative editing na kaho.
- [ ] Windows signing aur installer pipeline banao.

**Exit check:** clean Windows install par host/client, bidirectional multi-file copy, edit/save, conflict, revoke aur stop flows pass hon.

## Phase 5: Android app

- [ ] Kotlin + Jetpack Compose app banao.
- [ ] QR scan aur manual connection fallback add karo.
- [ ] Device identity Android Keystore mein rakho. Device owner pairing approve kare.
- [ ] Android document picker aur SAF URI permission se selected folders/files share karo.
- [ ] Foreground service tabhi chalao jab Android host active ho. Persistent notification aur stop action rakho.
- [ ] App ke andar folder browser, multi-select, upload/download aur transfer queue banao.
- [ ] Text edit/save, version conflict aur local recovery copy add karo.
- [ ] Android storage/background restrictions device matrix par document karo.
- [ ] Signed APK build karo aur real phones par test karo.

**Exit check:** Android aur Windows bina internet, same reachable LAN par pair karke authorized files dono taraf transfer kar sakein.

## Phase 6: Linux desktop

- [ ] Same Tauri UI aur API ko Linux par build karo.
- [ ] Native file picker, keyring integration aur network interface detection implement karo.
- [ ] AppImage aur DEB package banao. RPM ki demand ho toh alag packaging job add karo.
- [ ] Supported distro/version matrix banao.

**Exit check:** Windows/Linux cross-transfer, permission, conflict aur update tests pass hon.

## Phase 7: iOS app

- [ ] Mac/Xcode par SwiftUI client banao.
- [ ] Keychain mein device identity protect karo.
- [ ] Files document picker aur security-scoped bookmarks use karo.
- [ ] Foreground transfer aur iOS background rules handle karo. Unlimited background host promise na karo.
- [ ] Agar Files app mein network location chahiye toh File Provider extension ka separate prototype banao.
- [ ] Apple signing, privacy manifest, permissions copy aur device testing complete karo.

**Exit check:** iOS aur doosre approved platforms selected Files resources ke saath cross-transfer kar sakein.

## Phase 8: Quality aur security gate

- [ ] Unit, API, UI, cross-platform integration aur upgrade tests automate karo.
- [ ] Path traversal, symlink/junction escape, stale token, replay, brute force aur revoke race test karo.
- [ ] Large file, disk full, interrupted Wi-Fi, duplicate filename aur process crash test karo.
- [ ] Fuzz untrusted API input aur transfer metadata.
- [ ] Dependency/license scan, SBOM, static analysis aur secret scan chalao.
- [ ] Independent security review aur penetration test karao.
- [ ] High/critical issues fix karke retest karo.
- [ ] Backup, version history, restore aur data deletion behavior verify karo.

**Exit check:** open critical/high security issues zero hon aur reviewers written release approval dein.

## Phase 9: Release

- [ ] Windows signed installer, Linux packages aur Android APK/bundle build karo.
- [ ] iOS archive/TestFlight build Mac par sign karo.
- [ ] Version numbers, changelog, supported OS, known limits aur install guide publish karo.
- [ ] Release hashes aur signatures verify karo.
- [ ] Rollback aur update path rehearse karo.
- [ ] Crash reports mein personal paths ya secrets collect na hon.

**Exit check:** har platform ke clean device par install, upgrade, pair, transfer aur uninstall verify ho.

## Phase 10: Later work

- [ ] Resumable chunk transfers aur pause/resume.
- [ ] File revisions aur owner-controlled restore.
- [ ] Real-time simultaneous editing ke liye CRDT/operation-log design aur conflict tests.
- [ ] Optional guest invitations with limited scope and expiry.
- [ ] Optional Files/File Provider and desktop native file-manager integrations.
- [ ] Cloud relay sirf separate opt-in design, privacy review aur threat model ke baad.

## Current starting point

Phase 0, Phase 1 aur Phase 2 complete hain. Phase 2 design baseline aur internal review record `docs/PHASE2_REVIEW.md` mein hain. Phase 3 shuru karo; external specialist review se pehle TLS verifier aur filesystem containment ke production code ko ship mat karo. Architecture decisions ke liye `ARCHITECTURE.md` dekho. Har phase ka code, tests, review aur artifact complete hone ke baad hi us phase ko done mark karo.
