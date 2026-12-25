# Mutual Wi-Fi Security Design (v1)

- **Status:** Frozen v1 design baseline after internal review; implementation review topics are listed in section 8.
- **Related documents:** [PROTOCOL_SPEC.md](PROTOCOL_SPEC.md), [THREAT_MODEL.md](THREAT_MODEL.md), [ADR 0001](../adr/0001-transport-and-device-identity.md), [ADR 0002](../adr/0002-local-control-vs-lan-api-boundary.md)

## 1. Core principles

1. **No custom cryptography:** Use only vetted, widely deployed cryptographic primitives and TLS libraries.
2. **Deny by default:** No access is granted to any device or folder until the resource owner explicitly approves the pairing and enables individual permissions (`list`, `read`, `upload`, `modify`, `delete`).
3. **Identity != IP address:** Device identity is bound to an asymmetric keypair fingerprint, never an IP address, hostname, or mDNS name.
4. **Least exposure:** Host binds only to owner-selected private-network interfaces. Owner administration commands are never exposed on the LAN listener.
5. **Fail closed:** Any mismatch in fingerprint, TLS version, certificate pin, ETag, checksum, path validation, or permission state aborts the operation safely.
6. **No TLS early data:** TLS 1.3 0-RTT is disabled. Pairing codes, credentials, and every state-changing request are sent only after the full handshake because early data can be replayed.

## 2. Cryptographic primitives and vetted libraries

| Responsibility | Algorithm / Standard | Desktop (Rust) | Android (Kotlin) | iOS (Swift) |
|---|---|---|---|---|
| Transport security | TLS 1.3 only (AEAD suites: `TLS_AES_256_GCM_SHA384`, `TLS_AES_128_GCM_SHA256`, `TLS_CHACHA20_POLY1305_SHA256`) | `rustls` (TLS 1.3 only config) | Platform `SSLContext` / Conscrypt TLS 1.3 | `Network.framework` / `URLSession` TLS 1.3 |
| Device identity keypair | ECDSA P-256 (`secp256r1`) | `rcgen` + `ring` / `aws-lc-rs` | Android Keystore (`KeyProperties.KEY_ALGORITHM_EC`, `secp256r1`) | Keychain / Secure Enclave (`kSecAttrKeyTypeECSECPrimeRandom`, 256-bit) |
| Hashing / fingerprints / integrity | SHA-256 | `sha2` / `ring` | `java.security.MessageDigest("SHA-256")` | `CryptoKit.SHA256` |
| Randomness | OS CSPRNG | `getrandom` / `rand_core::OsRng` | `java.security.SecureRandom` | `SecRandomCopyBytes` |
| Constant-time compare | Constant-time equality | `subtle::ConstantTimeEq` | `MessageDigest.isEqual` | Constant-time byte comparison |
| Session tokens | 256-bit opaque CSPRNG tokens (stored server-side as SHA-256 hash) | OS CSPRNG + `sha2` | `SecureRandom` + SHA-256 | `SecRandomCopyBytes` + `CryptoKit.SHA256` |

> **Dependency gate:** Exact crate/package versions will be pinned, license-checked, and audited (e.g., `cargo-audit` / `cargo-deny`) when added in Phase 3+.

## 3. Device identity and certificate format

- Each installation generates one persistent ECDSA P-256 keypair on first run and wraps it in a self-signed X.509v3 certificate (`CN=mutualwifi-device`, validity window renewed automatically without changing the underlying keypair, `KeyUsage: digitalSignature`, `ExtendedKeyUsage: serverAuth, clientAuth`).
- **Canonical device fingerprint:**
  - Full cryptographic identity: `SHA-256(SubjectPublicKeyInfo DER bytes)` (32 bytes).
  - Wire format (`spki_fingerprint`): unpadded base64url (43 ASCII chars).
  - Human-readable short verification code (displayed during first pairing and in Device Details): first 10 bytes (80 bits) encoded in **Crockford Base32** grouped as `XXXX-XXXX-XXXX-XXXX` (16 chars, omitting ambiguous `I`, `L`, `O`, `U`).
  - **Rule:** Visual short codes are strictly for human out-of-band confirmation alongside the full cryptographic comparison on the wire. A client always pins and verifies the full 256-bit SPKI digest.
- **No hostname/IP trust:** Because local DHCP leases change IP addresses frequently, the custom TLS certificate verifier ignores IP/DNS SAN mismatch *only after* verifying that the peer certificate's SPKI SHA-256 matches the pinned fingerprint and TLS 1.3 handshake succeeded.

## 4. TLS 1.3 handshake and fingerprint-confirmed first pairing

### First pairing (untrusted peer -> approved device)

1. Owner enables pairing on the host (`host.start` + pairing mode). Host generates a **one-time pairing secret** and displays:
   - QR code containing `fp` (full SPKI SHA-256), `code` (128-bit CSPRNG secret), candidate private endpoints `ep`, expiry `exp` (`now + 120s`), and display hint `name`.
   - Human-readable manual fallback: local endpoint + 12-character Crockford Base32 pairing code (60 random bits) + host short fingerprint (`XXXX-XXXX-XXXX-XXXX`).
2. Peer connects over **TLS 1.3** presenting its own device client certificate. During the short pairing window, the host's TLS client-certificate verifier validates the certificate encoding and the TLS `CertificateVerify` proof of private-key possession, but does not treat an unknown self-signed certificate as an approved device. This is a narrowly scoped provisional identity.
3. During the TLS handshake, peer verifies the host certificate's **full 256-bit SPKI SHA-256**:
   - **QR path:** Must match `fp` from the QR code exactly. Any mismatch immediately aborts the connection **before** sending the pairing code or any HTTP payload.
   - **Manual code path:** Client pauses before sending credentials, displays the host's short fingerprint (`XXXX-XXXX-XXXX-XXXX`), and requires explicit user confirmation that it matches the fingerprint shown on the host screen.
4. While pairing mode is active, an unknown provisional certificate can call only `POST /v1/pairing/requests` and its own request status/cancel routes. It cannot access shares, transfer files, open WebSockets, or call owner operations. If pairing mode is off, unknown certificates are rejected during the TLS handshake. This exception is necessary because the host cannot already pin a device before its first pairing.
5. Peer submits `POST /v1/pairing/requests` with the pairing code and friendly device name.
6. Host verifies:
   - Rate limits not exceeded (max 5 failed attempts per code, 10 per source IP per minute, exponential cooldown).
   - Code exists, is unexpired, unused, and matches in **constant time**.
   - Code is **atomically marked consumed** on valid match (single-use; replay fails).
7. Host records a pending pairing request bound to the caller's mTLS **client SPKI fingerprint** and shows the owner: peer device name, peer short fingerprint, and zero pre-selected permissions.
8. Owner explicitly approves or rejects via the **local owner control API**.
9. On approval, host stores the peer's full SPKI fingerprint as `approved` and grants only the toggled permissions per share. The certificate becomes trusted only at this transition.
10. Peer retrieves initial `access_token` + `refresh_token` over the same TLS connection identity via `GET /v1/pairing/requests/{id}` (one-time delivery; cleared once claimed).

### Subsequent requests (approved device)

- Every connection uses **mutual TLS (mTLS)** with TLS 1.3.
- Host pins the client certificate's SPKI SHA-256 to the approved `devices` table and rejects unknown/revoked fingerprints immediately.
- Client pins the host certificate's SPKI SHA-256 and refuses to connect if the host key changed—even if the IP address is identical.
- Every HTTP request also carries `Authorization: Bearer <access_token>` verified to match the **same** mTLS client `device_id` (prevents stolen bearer tokens from working on another device).

## 5. Pairing code security requirements

| Property | QR Code Secret | Manual Fallback Code |
|---|---|---|
| Entropy | 128 bits (CSPRNG) | 60 bits (12 Crockford Base32 chars) + mandatory fingerprint verification |
| Lifetime (TTL) | 120 seconds | 120 seconds |
| Usage | Single-use (atomic DB consume) | Single-use (atomic DB consume) |
| Storage on host | SHA-256 hash only, wiped after expiry/consume | HMAC-SHA-256 under a host secret protected by the OS keystore; wiped after expiry/consume |
| Comparison | Constant-time equality | Constant-time equality |
| Rate limiting | 5 failures invalidates the code; 10 failures/min/IP triggers 5-min cooldown | Same — plus regenerating a new code invalidates the previous code |
| Logging | NEVER logged | NEVER logged |

## 6. Session expiry, refresh, and instant revocation

- **Access token:**
  - 256-bit opaque CSPRNG token; host stores only `SHA-256(token)`.
  - TTL: **15 minutes** (`900` seconds).
  - Bound to `(device_id, session_id)` and checked against the mTLS client certificate SPKI on every request.
- **Refresh token:**
  - 256-bit opaque CSPRNG token; host stores only `SHA-256(token)` with token-family ID.
  - TTL: **7 days** (idle/absolute, owner-configurable).
  - **Rotation on every refresh:** `POST /v1/sessions/refresh` revokes the used refresh token and issues a fresh pair.
  - **Lost response:** If the client cannot determine whether a refresh succeeded, it must not replay the old refresh token as a new request. A consumed-token response is treated as session uncertainty; the client signs in again through pairing rather than weakening reuse detection.
  - **Reuse detection:** If a previously rotated refresh token is replayed, the host immediately revokes the entire session family and emits a high-priority `auth.failed` audit event.
- **Instant revocation (`devices.revoke` / `grants.remove` / `host.stop`):**
  1. Revocation and final commit take the same per-device/share operation lock. Whichever acquires it first defines the order; a commit that starts after revocation cannot pass its authorization check.
  2. Under that lock, one SQLite transaction marks the device revoked or removes the grant and revokes matching session/refresh tokens; it commits before reporting success.
  3. The in-memory revocation cache updates synchronously. Active WebSocket connections for the affected device/share receive close frame `4001` and are terminated.
  4. Matching transfers are cancelled and staging data is removed. A commit already serialized before revocation may finish before the owner sees revocation success; after success, no new commit can occur. This gives revocation a clear linearization point instead of relying on a racy database check followed by rename.
  5. Re-enabling a revoked device requires a **brand-new pairing flow**; old credentials and tokens can never be reactivated.

## 7. Credential and key storage by platform

| Platform | Private Key & Cert Storage | Session Tokens & Local DB Secret | File / Directory ACLs |
|---|---|---|---|
| Windows | DPAPI-protected store / CNG Software or TPM KSP (when available) | Windows Credential Manager (`CredWriteW`) / DPAPI | Current-user ACL only (`%LOCALAPPDATA%\MutualWiFi`) |
| Linux | Secret Service / libsecret keyring (fallback: owner-only encrypted file with explicit warning if no keyring exists) | Secret Service / libsecret keyring | `0700` dirs, `0600` files under `$XDG_DATA_HOME/mutualwifi` |
| Android | Android Keystore (hardware-backed StrongBox/TEE when available, non-exportable) | Keystore-wrapped EncryptedSharedPreferences / Tink AEAD | App-private internal storage |
| iOS | iOS Keychain (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`, non-iCloud-synced) | Keychain items (`kSecAttrSynchronizable = false`) | App sandbox container |

- Private keys, pairing secrets, and tokens MUST never be written to Git, plaintext JSON configs, crash dumps, or logs.

## 8. Follow-up specialist review topics

Internal Phase 2 review is complete. Before implementing these platform-specific security paths, have a security-focused engineer inspect:

- ECDSA P-256 certificate creation and pinned verifier behavior across Rust, Android, and iOS.
- Provisional client-certificate handling during the pairing window and proof-of-possession verification.
- Manual-code entropy, keyed storage, rate-limit behavior, refresh rotation, and lost-response recovery.
- Windows/Linux/mobile path containment, reparse-point or symlink races, same-volume atomic commit, and revoke/commit serialization.
- WebSocket authorization filtering, audit redaction, and platform-specific TLS 0-RTT disablement.

## 9. Internal design review disposition

The internal review is complete for the Phase 2 design baseline. External specialist review remains recommended before implementing platform certificate verifiers, filesystem containment, and revocation/commit locking. This document is not a penetration test or implementation certification.
