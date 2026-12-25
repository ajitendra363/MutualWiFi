# ADR 0001: Transport security and device identity

- Status: Accepted for the internally reviewed v1 design baseline; implementation review required for platform verifiers
- Date: 2026-12-25
- Phase: Phase 2 (Protocol and security design)

## Context

Mutual Wi-Fi transfers personal files over local Wi-Fi networks that may be shared, untrusted, or reassigned DHCP IP addresses. Users must be able to pair and transfer without internet access, public certificate authorities, or typing IP/token/certificate details.

## Decision

1. All peer-to-peer LAN traffic uses HTTPS over **TLS 1.3 only**. TLS 1.0, 1.1, and 1.2 are disabled.
2. Each installation generates a persistent **ECDSA P-256** keypair and self-signed X.509 certificate stored in the OS protected keystore (Windows DPAPI / Credential Manager, Linux Secret Service keyring, Android Keystore, iOS Keychain).
3. Device identity is the **SHA-256 digest of the SubjectPublicKeyInfo (SPKI) DER bytes** of the device key. IP addresses and hostnames are treated strictly as network routes, never as identity.
4. During first pairing, clients verify the host SPKI fingerprint out-of-band (via QR code or manual confirmation of the human-readable fingerprint code) before sending pairing credentials. Trust-on-first-use without confirmation is disallowed.
5. During pairing mode only, the host accepts an unknown client certificate as a provisional identity after TLS proves possession of its private key; that connection is restricted to pairing request/status/cancel routes and is not an approved device. Owner approval pins the full client SPKI fingerprint.
6. After pairing, clients and hosts authenticate every connection using **mutual TLS (mTLS)** pinned to the peer's approved SPKI fingerprint, combined with **short-lived opaque session tokens** (15-minute TTL) stored server-side for instant revocation and expiry enforcement.
7. No custom cryptography is allowed. Implementations use vetted libraries: `rustls` (Rust desktop), platform TLS 1.3 + Android Keystore (Android), and `URLSession`/`Network.framework` + Keychain (iOS).

## Alternatives considered

- **Ed25519 everywhere:** Cleaner modern signature scheme, but hardware-backed key storage and native TLS certificate APIs on Android Keystore (API 29) and iOS Keychain have broader, more reliable support for ECDSA P-256. P-256 keeps all four platforms aligned on one algorithm.
- **Public CA / mDNS `.local` certificates:** Impossible without internet access and external PKI control.
- **Bearer tokens without mTLS:** Easier to prototype, but leaks more easily on copy/replay and lacks transport-bound device identity.

## Consequences

- Cross-platform certificate generation and pinning must share identical SPKI SHA-256 calculation rules (covered by fixtures in `protocol/fixtures/`).
- Changing an installation's keypair invalidates existing pairings and requires explicit re-pairing.
- Desktop and mobile implementations must explicitly disable default hostname/IP CA validation *only* inside a custom verifier that strictly enforces SPKI pin matching and TLS 1.3.
