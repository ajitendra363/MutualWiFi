# Phase 2 internal design review

## Disposition

Phase 2 design baseline reviewed and frozen as protocol v1. The review covered the human-readable protocol and security documents, OpenAPI contract, JSON schemas, fixtures, architecture decision records, and the Rust path-validation prototype.

This is an internal design review. It is not an independent security-engineer sign-off, implementation audit, or penetration test. A specialist review is recommended before implementing platform certificate verification and filesystem containment. Phase 8 still requires independent security review and penetration testing before release.

## Findings addressed

1. **First-pair TLS client identity:** An unknown client certificate cannot already be pinned. During pairing mode, a provisional certificate may prove private-key possession, but it can reach only pairing request/status/cancel routes. Owner approval is the point where the full SPKI becomes trusted. TLS 1.3 certificate authentication and the rustls verifier API require this trust decision to be explicit; the platform verifier implementation remains a high-risk follow-up.
2. **Manual pairing code:** Increased the manual fallback to 60 random bits and specified HMAC-SHA-256 keyed with an OS-protected host secret, constant-time comparison, single-use consume, short expiry, and strict rate limiting.
3. **Replay:** Disabled TLS 1.3 0-RTT so pairing and state-changing requests are not accepted as replayable early data.
4. **Concurrent file replacement:** Upload overwrite requires a current `expected_etag`; rename-overwrite requires the destination ETag; revision restore requires `If-Match`. Missing conditions return 428 and stale conditions return 412. HTTP strong comparison semantics follow RFC 9110.
5. **Revocation race:** Revocation and final commit serialize on one per-device/share lock. A commit that wins completes before revocation reports success; a revoke that wins prevents later commit.
6. **Event disclosure:** WebSocket events are filtered using current grants before delivery.
7. **Refresh retry ambiguity:** A client must not replay a consumed refresh token after an uncertain response; it re-pairs rather than weakening token reuse detection.

## Follow-up implementation gates

- Prove the pinned self-signed certificate verifier validates the complete TLS handshake signature and expected curve on each platform. On Apple platforms, verify the design against App Transport Security behavior. Never use a verifier that accepts arbitrary certificates.
- Test the provisional first-pair certificate route scope and rejection behavior with pairing mode off.
- Implement NFC path rejection and handle-anchored no-follow filesystem access. The current Rust validator does not yet implement Unicode NFC or OS filesystem containment.
- Test same-volume atomic replacement, Windows reparse points, revocation/commit ordering, WebSocket grant changes, token refresh races, and rate limits.
- Keep independent security review and penetration testing in Phase 8 before release.

## References

- [RFC 8446, TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446.html) — TLS authentication and early-data replay considerations.
- [rustls client certificate verifier](https://docs.rs/rustls/latest/rustls/server/danger/trait.ClientCertVerifier.html) — verifier responsibilities, including certificate and TLS 1.3 signature verification.
- [RFC 9110, If-Match](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.1) — strong entity-tag comparison for update preconditions.
- [Apple manual server trust authentication](https://developer.apple.com/documentation/foundation/performing-manual-server-trust-authentication) — custom pinning and App Transport Security constraints.
- [Android Network Security Configuration](https://developer.android.com/privacy-and-security/security-config) — custom trust anchors and pinning.
