# ADR 0002: Separation of local owner control API and peer LAN API

- Status: Accepted for the internally reviewed v1 design baseline
- Date: 2026-12-25
- Phase: Phase 2 (Protocol and security design)

## Context

A Mutual Wi-Fi host handles two fundamentally different callers:
1. The **resource owner** operating the app locally (choosing folders, starting/stopping the listener, approving/rejecting pairing requests, granting/revoking device permissions, reading audit activity).
2. **Remote peers** connecting over the local Wi-Fi network to request pairing, browse granted shares, transfer files, and edit documents.

If owner administration endpoints are exposed on the same network listener as peer endpoints, any bug in token scoping, role checking, or CSRF/replay protection could allow a remote peer to approve itself, expose arbitrary folders, or revoke other devices.

## Decision

1. **Owner and local administrator operations are never exposed on the peer LAN HTTPS listener.**
   - On Windows and Linux desktop, owner actions use Tauri IPC commands bound strictly to the local desktop process.
   - On Android and iOS, owner actions invoke in-process native service APIs behind the local UI.
2. The LAN HTTPS listener exposes only:
   - Unauthenticated minimal discovery/health endpoints (`/v1/health`, `/v1/server/info`) with zero filesystem paths or peer data.
   - Rate-limited pairing initiation and status polling (`/v1/pairing/requests`, `/v1/pairing/requests/{id}`).
   - Authenticated, grant-checked peer endpoints (`/v1/sessions/*`, `/v1/shares/*`, `/v1/transfers/*`, `/v1/events`).
3. Pairing approval, share creation/modification/deletion, device revocation, interface selection, and audit log viewing are strictly local-control operations.
4. Both layers share the same core domain models, validation rules, and error codes defined in `docs/PROTOCOL_SPEC.md` and `protocol/openapi.json`.

## Alternatives considered

- **Single HTTP listener with admin bearer token:** Increases LAN attack surface and risks accidental token leakage or privilege escalation.
- **Separate loopback HTTP admin port:** Vulnerable to local browser/process probing unless guarded by strong IPC auth; native IPC / in-process calls are simpler and safer.

## Consequences

- `protocol/openapi.json` documents the peer-facing LAN API surface and marks local-only owner commands separately as `x-surface: local-owner`.
- Automated tests can assert that owner routes return `404 Not Found` on the LAN listener.
