# Mutual Wi-Fi Threat Model and Abuse Cases (v1)

- **Status:** Internally reviewed and frozen as a v1 design baseline. Independent implementation/security testing remains a later gate.
- **Scope:** Local Wi-Fi peer-to-peer file sharing (Windows/Linux Tauri host & client, Android native host & client, iOS native client & foreground host).
- **Related documents:** [PROTOCOL_SPEC.md](PROTOCOL_SPEC.md), [SECURITY_DESIGN.md](SECURITY_DESIGN.md), [ADR 0001](../adr/0001-transport-and-device-identity.md)–[ADR 0004](../adr/0004-path-canonicalization-and-share-isolation.md)

## 1. Assets to protect

1. **Owner's unshared local files and OS filesystem** (outside selected share roots).
2. **Confidentiality & integrity of shared files and text edits** (no silent tampering or corruption).
3. **Device identity private keys and active session credentials** (access/refresh tokens, pairing codes).
4. **Access control invariants** (default no access, per-share independent permissions, instant revocation).
5. **Owner privacy** (no exposure of local absolute paths, file contents, or secrets in logs/discovery).
6. **Availability of host device** (disk space, CPU, battery/network not exhausted by peers).

## 2. Trust boundaries and data flow

```mermaid
flowchart LR
  Owner["Owner UI (Trusted Local)"] -->|"Local IPC / In-Process"| LocalAPI["Owner Control Layer"]
  LocalAPI --> Core["Policy, Grant & File Engine"]
  Peer["Paired / Untrusted Peer"] -->|"TLS 1.3 + mTLS (Untrusted Wi-Fi)"| LanAPI["LAN HTTPS Listener (/v1)"]
  LanAPI --> Core
  Core --> DB["SQLite State + Revocation DB"]
  Core --> Keystore["OS Keystore (Private Key & Tokens)"]
  Core --> Stage["Private Staging Dir (Outside Share)"]
  Core --> ShareRoot["Selected Share Root (Handle-Scoped)"]
```

- **Untrusted zones:** Local Wi-Fi network, mDNS announcements, pairing request payloads, peer-supplied filenames/paths/headers, peer-uploaded file bytes.
- **Trusted boundary:** Local OS user session running the Mutual Wi-Fi app (compromised host OS/kernel is outside MVP scope).

## 3. Threat actors

- **Passive LAN eavesdropper** on shared/café/home Wi-Fi.
- **Active LAN attacker (MITM / rogue AP / ARP or mDNS spoofer)** attempting to intercept pairing or impersonate a host.
- **Unauthorized nearby device** attempting brute-force pairing or probing unauthenticated endpoints.
- **Malicious or compromised paired device** attempting privilege escalation, path traversal, symlink escape, overwrite without `modify`, delete without `delete`, or DoS.
- **Stale/revoked device** attempting to reuse old tokens or complete an in-flight transfer after revocation.

## 4. STRIDE analysis

| Category | Threat | Mitigation | Verification (Phase 3 / Phase 8) |
|---|---|---|---|
| **Spoofing** | Attacker spoofs host IP or mDNS TXT record to hijack connection | SPKI SHA-256 pinning verified before sending credentials; IP/hostname ignored for identity; TLS 1.3 only | MITM wrong-fingerprint test aborts before HTTP payload |
| **Spoofing** | Attacker replays stolen bearer token from another device | Bearer tokens bound to mTLS client certificate SPKI; server verifies both match | Cross-cert token replay test returns `401` |
| **Replay** | Attacker replays TLS 1.3 early data containing pairing or write requests | TLS 0-RTT is disabled; application data is accepted only after handshake and device/session checks | TLS configuration test rejects early data |
| **Spoofing** | Attacker brute-forces pairing code | 128-bit QR secret; 60-bit manual code + mandatory fingerprint confirm; 120s TTL; single-use; keystore-keyed HMAC; 5 fails/code & 10/min/IP lockout; constant-time compare | Brute-force & replay test suite |
| **Tampering** | In-flight file/chunk modification or truncated upload | TLS 1.3 AEAD + per-chunk SHA-256 + whole-file SHA-256 + private staging + `fsync` + atomic rename | Corrupted-chunk & truncated-commit tests return `422` |
| **Tampering** | Silent overwrite of concurrent text edit | Strong `ETag` + mandatory `If-Match` (`428` if missing, `412` on mismatch) + revision backup (10 versions) | Race-condition editor test preserves draft |
| **Repudiation** | Disputed approval, delete, or revocation | Structured audit events with UTC timestamp, actor ID, share ID, normalized logical path, outcome, request ID | Audit schema validation & action emission tests |
| **Info Disclosure** | Unshared files exposed via `../`, symlinks, junctions, or ADS | Opaque share IDs; strict cross-platform path validator; component-wise handle resolution; `O_NOFOLLOW` / `FILE_FLAG_OPEN_REPARSE_POINT`; re-verify canonical root | Path traversal, symlink, junction & ADS fuzz/integration tests |
| **Info Disclosure** | Secrets or local paths leak into logs, errors, mDNS, or crash reports | Explicit audit/log denylist; sanitized error messages; `/v1/server/info` exposes zero paths or device lists | Log-redaction scan & secret-grep tests |
| **Info Disclosure** | Host accidentally binds to public Wi-Fi/hotspot/internet | Explicit owner selection of private interface only; no wildcard `0.0.0.0` bind; no UPnP/NAT-PMP port forwarding | Interface-selection & listener-bind tests |
| **DoS** | Disk exhaustion via huge uploads or abandoned chunks | 1 GiB item limit; preflight free-space/quota check (`507`); concurrent transfer limits; staging TTL cleanup (24h) | Disk-full, quota & abandoned-staging tests |
| **DoS** | Connection/JSON/rate flooding against desktop or phone host | 1 MiB JSON cap; pairing & API rate limits (`429`); bounded chunk size (1–8 MiB); WS heartbeat timeout | Fuzzing & load/rate-limit tests |
| **Elevation** | Remote peer tries to approve pairing, create shares, or revoke others | Owner control operations exist **only** on local IPC / in-process API, never on LAN listener | Route-isolation test confirms owner endpoints return `404` on LAN |
| **Elevation** | Peer escalates `upload` to overwrite or `modify` to delete | Independent per-share permission checks at request start **and** commit; `overwrite: true` + `modify` required to replace | Permission matrix negative tests |

## 5. Abuse cases

1. **Wrong fingerprint / Wi-Fi MITM during pairing**
   - *Scenario:* Attacker runs a rogue Wi-Fi proxy advertising the same mDNS name and IP as the laptop.
   - *Outcome:* Host certificate SPKI SHA-256 differs from the QR `fp` (or manual displayed short fingerprint). Client aborts **before** transmitting the pairing code and shows both fingerprints with instructions to confirm with the owner. No "connect anyway" button is offered.

2. **Pairing code replay / shoulder-surfing**
   - *Scenario:* Attacker photographs a pairing code or replays a captured request.
   - *Outcome:* Code expires after 120s and is atomically marked consumed on first valid use. Even if an attacker submits first, the owner sees an unexpected device name & fingerprint on the approval card and rejects it.

3. **Revocation race during a 900 MiB upload**
   - *Scenario:* Owner clicks Revoke while a peer is uploading the final chunk and calling `/commit`.
   - *Outcome:* Revocation and final commit serialize on the same per-device/share operation lock. If revoke wins, commit returns `DEVICE_REVOKED` and the share is untouched. If commit wins, it finishes before the UI reports revoke success. No commit starts after successful revocation.

4. **Symlink / NTFS junction escape inside a shared folder**
   - *Scenario:* Shared folder contains a shortcut/symlink/junction pointing to `C:\Users\alice\.ssh` or `/etc/passwd`.
   - *Outcome:* Component-wise no-follow resolution detects the reparse point / symlink, refuses to traverse it, skips or rejects with `SYMLINK_FORBIDDEN`, and logs `path.rejected` without revealing the host path.

5. **Windows reserved device name / Alternate Data Stream**
   - *Scenario:* Peer attempts to upload `CON.txt`, `NUL`, or `notes.txt:hidden`.
   - *Outcome:* Shared logical path validator rejects the name on **all** OSes with `400 PATH_INVALID`.

6. **Duplicate / overwrite attack without `modify` permission**
   - *Scenario:* Peer with `upload` only (not `modify`) tries to overwrite `report.pdf`.
   - *Outcome:* Rejected with `403 PERMISSION_DENIED` (or `409 CONFLICT_EXISTS` when `overwrite: false`). Original file remains untouched.

7. **Stale edit conflict**
   - *Scenario:* Device A and Device B open `notes.md` at `rev-3`. Device B saves `rev-4`. Device A saves with `If-Match: "rev-3-..."`.
   - *Outcome:* Host rejects Device A with `412 Precondition Failed` without changing `rev-4`. Device A keeps its local draft and offers Reload, Save as a copy, or explicit Replace (if `modify` is granted).

8. **Malicious peer sends gigantic JSON body or deeply nested path**
   - *Scenario:* Peer sends a 50 MiB JSON payload to `/v1/pairing/requests` or a 10 KB path string.
   - *Outcome:* Request rejected early by body-size (`413`) and path-length (`400 PATH_INVALID`) limits before hitting filesystem or database.

9. **Unauthenticated peer probes local owner endpoints**
   - *Scenario:* Peer sends `POST /v1/pairing/requests/{id}/approve` or `POST /v1/shares` over Wi-Fi.
   - *Outcome:* LAN router does not mount those endpoints at all; returns `404 Not Found`.

10. **Host sleeps / Wi-Fi drops mid-transfer**
    - *Scenario:* Mobile host suspends or user leaves Wi-Fi range at 60% upload.
    - *Outcome:* Incomplete data stays strictly in private staging (invisible in the share root). On reconnect, peer resumes missing chunks via `GET /v1/transfers/{id}` if within TTL, or restarts cleanly.

11. **Crash report / log exfiltration**
    - *Scenario:* Error during transfer prints full header/path details into a log file.
    - *Outcome:* Centralized redaction layer + denylist ensures passwords, keys, pairing codes, tokens, file contents, and absolute host paths are never emitted.

## 6. Residual risks and explicit non-goals

- **Compromised host OS / malware with local user privileges:** Can read files directly regardless of Mutual Wi-Fi.
- **Physical access to an unlocked owner device:** Owner approvals rely on local OS lock screen security.
- **Visual short-code collision probability:** Manual fallback displays 80 bits (16 Crockford Base32 chars) for fingerprint confirmation and uses a separate 60-bit one-time pairing code. Full 256-bit SPKI is pinned after the out-of-band fingerprint confirmation and owner approval.
- **Malicious file contents (e.g., malware/macros uploaded into a share):** Mutual Wi-Fi treats files as opaque bytes and does not execute them; OS security tools handle malware scanning.
- **Local network traffic metadata (packet timing/size):** Observable on shared Wi-Fi despite TLS 1.3 encryption.
- **Out of scope for v1:** Cloud relay, internet port forwarding, simultaneous real-time collaborative editing, anonymous public sharing.

## 7. Security review record

The initial internal consistency review found four draft gaps and updated the protocol: provisional first-pairing certificate scope, manual-code entropy/storage, overwrite version preconditions, and event/revocation serialization. These changes remain subject to independent review; this section records no external approval.

| Reviewer | Focus Area | Status | Notes |
|---|---|---|---|
| Codex internal design review | Protocol, TLS/pairing model, path rules, transfers, revocation, events and audit fields | Complete for design baseline | Findings and limits are recorded in [PHASE2_REVIEW.md](PHASE2_REVIEW.md). This is not external certification or a penetration test. |
| Independent security specialist | Platform TLS verifier, filesystem race resistance and implementation behavior | Not performed | Recommended before those security-sensitive Phase 3 code paths are implemented; independent security review and penetration test remain in Phase 8. |
