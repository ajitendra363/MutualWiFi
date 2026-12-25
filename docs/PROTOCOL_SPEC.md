# Mutual Wi-Fi Protocol Specification (v1)

- **Status:** Frozen v1 design baseline after internal review. Platform certificate-verifier and filesystem-containment implementation still need specialist review before those security-sensitive code paths ship.
- **Protocol Version:** `1` (HTTP path prefix `/v1`)
- **Related documents:** [ARCHITECTURE.md](../ARCHITECTURE.md), [SECURITY_DESIGN.md](SECURITY_DESIGN.md), [THREAT_MODEL.md](THREAT_MODEL.md), [UI_SPEC.md](UI_SPEC.md)
- **Machine-readable artifacts:** [protocol/openapi.json](../protocol/openapi.json), [protocol/schemas/](../protocol/schemas/), [protocol/fixtures/](../protocol/fixtures/)

## 1. Versioning and compatibility

- Every peer LAN endpoint is prefixed with `/v1/`.
- Requests and responses carry `X-MutualWiFi-Protocol: 1`.
- Clients may send `X-MutualWiFi-Client: <platform>/<app-version>` (e.g., `windows/0.1.0`, `android/0.1.0`, `linux/0.1.0`, `ios/0.1.0`).
- **Additive changes** (new optional JSON fields, new event types, new error codes) are allowed inside v1. Unknown fields MUST be ignored by clients unless security-critical.
- **Breaking changes** (removed fields, changed semantics, changed crypto/auth invariants) require `/v2/`.
- If a host receives an unsupported protocol version, it responds `426 Upgrade Required` with `error.code = "UNSUPPORTED_PROTOCOL"`.

## 2. Transport and API surface separation

1. **Peer LAN HTTPS API**
   - Listens **only** on user-selected private-network interfaces (RFC 1918 IPv4, link-local IPv4 only when explicitly selected, ULA/link-local IPv6).
   - Never binds automatically to public interfaces, VPNs, or `0.0.0.0` / `::` wildcard listeners.
   - Strictly **TLS 1.3 only**. See [SECURITY_DESIGN.md](SECURITY_DESIGN.md) and [ADR 0001](../adr/0001-transport-and-device-identity.md).
2. **Local Owner Control API**
   - Never exposed on the LAN listener.
   - Desktop uses Tauri IPC; mobile uses in-process service APIs. See [ADR 0002](../adr/0002-local-control-vs-lan-api-boundary.md).
   - Pairing approval/rejection, share CRUD, permission grant/revoke, device revocation, host start/stop, interface selection, and audit log viewing exist only on the local owner surface.
3. **TLS early data:** TLS 1.3 0-RTT is disabled. Clients send no application request, pairing code, credential, or file operation before the handshake completes.

## 3. Discovery and QR payload

- **mDNS / DNS-SD service type:** `_mutualwifi._tcp.local.`
- **TXT records (untrusted hints — never identity):**
  - `v=1` (protocol version)
  - `name=<friendly host name>` (UTF-8, max 64 chars, sanitized before display)
  - `fp=<short SPKI SHA-256 fingerprint>` (display hint only)
  - `pair=1` or `pair=0` (whether pairing mode is currently active)
- **Manual fallback:** Users may enter a local address and a 12-character Crockford Base32 pairing code (60 random bits) when mDNS is blocked (e.g., AP isolation or restrictive router settings). The peer must confirm the host's 80-bit short fingerprint on both screens before sending the code.
- **QR payload URI format** (see `protocol/schemas/qr-payload.schema.json`):
  ```text
  mutualwifi://pair?v=1&fp=<base64url-spki-sha256>&code=<one-time-token>&ep=<url-encoded-host:port>[,<ep2>]&exp=<unix-seconds>&name=<url-encoded-display-name>
  ```
  - `fp` is the full 32-byte SPKI SHA-256 digest encoded as unpadded base64url (43 chars).
  - `code` is a 128-bit CSPRNG one-time pairing secret encoded as unpadded base64url (22 chars).
  - `ep` lists one or more private-network candidate `host:port` endpoints.
  - `exp` is a UTC Unix timestamp in seconds (default `now + 120`).
  - `name` is strictly an untrusted display label.

## 4. Common headers and error envelope

### Request headers
- `X-Request-Id`: optional client-supplied correlation ID (UUID v4 or 16–64 `[A-Za-z0-9_-]`); server generates one if absent and always echoes it back.
- `X-MutualWiFi-Protocol: 1`
- `Authorization: Bearer <access-token>` (required on all authenticated peer endpoints in addition to mTLS client certificate).
- `If-Match: "<etag>"` (required on `PUT /v1/shares/{id}/document`).
- `X-Chunk-SHA256: <64-char-lowercase-hex>` (required on `PUT /v1/transfers/{id}/chunks/{index}`).

### Standard error envelope (`application/json`)

See `protocol/schemas/error.schema.json`:

```json
{
  "error": {
    "code": "PERMISSION_DENIED",
    "message": "You do not have permission to edit files in this folder.",
    "retryable": false,
    "request_id": "req_01jabc1234567890",
    "details": {}
  }
}
```

- `message` is safe for direct UI display (plain English, zero host paths, zero stack traces, zero tokens).
- `details` contains only structured, non-sensitive hints (e.g., `expected_etag`, `max_bytes`, `retry_after_seconds`).

### Canonical error codes

| Code | HTTP | Retryable | Meaning |
|---|---|---|---|
| `INVALID_REQUEST` | 400 | false | Malformed JSON, missing/invalid field, or unsupported query param |
| `PATH_INVALID` | 400 | false | Logical path violated canonicalization rules |
| `SYMLINK_FORBIDDEN` | 403 | false | Path traverses or targets a symlink, junction, or reparse point |
| `UNAUTHENTICATED` | 401 | false | Missing, invalid, or expired session/mTLS identity |
| `DEVICE_REVOKED` | 401 | false | Device pairing was revoked by the owner |
| `PERMISSION_DENIED` | 403 | false | Device lacks required permission for this share |
| `PAIRING_CODE_INVALID` | 403 | false | Pairing code is wrong or already consumed |
| `PAIRING_CODE_EXPIRED` | 410 | false | Pairing code TTL elapsed |
| `PAIRING_NOT_FOUND` | 404 | false | Unknown pairing request ID |
| `RESOURCE_NOT_FOUND` | 404 | false | Share, file, transfer, or revision not found |
| `CONFLICT_EXISTS` | 409 | false | Target already exists and `overwrite` was not allowed |
| `PRECONDITION_FAILED` | 412 | false | `If-Match` / `expected_etag` did not match current version |
| `PRECONDITION_REQUIRED` | 428 | false | Required `If-Match` header missing |
| `FILE_TOO_LARGE` | 413 | false | Exceeds item or text-edit size limit |
| `INTEGRITY_MISMATCH` | 422 | true | Chunk or whole-file SHA-256 verification failed |
| `QUOTA_OR_DISK_FULL` | 507 | false | Insufficient host storage or share quota exceeded |
| `RATE_LIMITED` | 429 | true | Too many attempts; inspect `Retry-After` / `details.retry_after_seconds` |
| `HOST_STOPPING` | 503 | true | Host is shutting down or temporarily unavailable |
| `UNSUPPORTED_PROTOCOL` | 426 | false | Incompatible protocol version |
| `INTERNAL_ERROR` | 500 | true | Unexpected sanitized server failure |

## 5. Default limits (v1)

| Limit | Default | Configurable? | Notes |
|---|---|---|---|
| Max transfer item size | `1 GiB` (`1,073,741,824` bytes) | Owner setting (up after validation) | Matches `README.md` |
| Default chunk size | `4 MiB` (`4,194,304` bytes) | Negotiated `1 MiB`–`8 MiB` | Last chunk may be smaller |
| Max concurrent transfers per device | `4` | Host setting | Prevents single-peer exhaustion |
| Max concurrent transfers global | `8` | Host setting | Protects disk/Wi-Fi |
| Max JSON request body | `1 MiB` | Fixed | Excludes document save body |
| Max text editor document size | `10 MiB` (`10,485,760` bytes) | Fixed in MVP | UTF-8 only |
| Max retained revisions per file | `10` | Owner setting | Latest committed revisions |
| Max relative path length | `1024` UTF-8 bytes | Fixed | Enforced on all OSes |
| Max path segment length | `255` UTF-8 bytes | Fixed | Enforced on all OSes |
| Directory listing page size | `200` (max `1000`) | Client query | Cursor-based pagination |
| Pairing code TTL | `120` seconds | Fixed (`60`–`300`s) | Single-use atomic consume |
| Pairing verify max failures | `5` per code / `10` per IP per min | Fixed | Triggers cooldown |
| Pairing request TTL (pending owner approval) | `120` seconds | Fixed | Auto-expires if ignored |
| Access token TTL | `900` seconds (15 min) | Fixed | Bound to device SPKI |
| Refresh token TTL | `604,800` seconds (7 days) | Owner setting | Rotated on every refresh |
| Staging TTL (abandoned uploads) | `86,400` seconds (24 hours) | Host setting | Cleaned on sweep / startup |
| WebSocket heartbeat interval | `30` seconds | Fixed | Disconnect after 2 missed pongs |
| Rate limit (general authenticated API) | `120` req/s burst `240` per device | Host setting | Protects mobile hosts |

## 6. Permissions model

Permissions are granted independently per `(device_id, share_id)` pair. Default is **no access** (zero flags).

- `list`: view folder structure and entry metadata (never file contents).
- `read`: download file contents and preview supported files (does not imply `upload` or `modify`).
- `upload`: create new files and folders (does **not** allow overwriting existing files).
- `modify`: replace/overwrite existing files, save remote document edits, and rename entries (still requires explicit `overwrite: true` / `If-Match` where applicable).
- `delete`: delete files and folders (never implied by `upload` or `modify`).

Every endpoint checks the current grant from persistent storage **at request time** and again before **commit/rename/delete** to close revocation races.

## 7. Endpoint summary

### A. Peer LAN HTTPS API (defined in `protocol/openapi.json`)

| Method | Path | Auth | Required Permission | Purpose |
|---|---|---|---|---|
| `GET` | `/v1/health` | None | — | Minimal liveness (`status`, `protocol_version`) |
| `GET` | `/v1/server/info` | None | — | Host display hint, `protocol_version`, `pairing_active`, `spki_fingerprint` (no paths/devices) |
| `POST` | `/v1/pairing/requests` | TLS 1.3 + provisional client cert | Pairing code | Submit pairing request with one-time code & device name; provisional identity is accepted only while pairing mode is active |
| `GET` | `/v1/pairing/requests/{id}` | TLS 1.3 + same provisional client cert | — | Poll own status and retrieve initial tokens once only after owner approval |
| `DELETE` | `/v1/pairing/requests/{id}` | TLS 1.3 + same provisional client cert | — | Cancel own pending pairing request |
| `POST` | `/v1/sessions/refresh` | mTLS + refresh token | — | Rotate refresh token and issue new access token |
| `POST` | `/v1/sessions/logout` | mTLS + access token | — | Invalidate current session tokens |
| `GET` | `/v1/shares` | mTLS + access token | Any active grant | List shares granted to the calling device (opaque IDs, friendly names, effective permissions) |
| `GET` | `/v1/shares/{id}/entries?path=&cursor=&limit=` | mTLS + access token | `list` | List entries in a folder |
| `POST` | `/v1/shares/{id}/directories` | mTLS + access token | `upload` | Create a new folder |
| `POST` | `/v1/shares/{id}/entries/rename` | mTLS + access token | `modify` | Rename/move within the **same** share; overwriting a destination requires its current `expected_etag` |
| `DELETE` | `/v1/shares/{id}/entries?path=` | mTLS + access token | `delete` | Delete a file or folder (requires explicit confirmation flag in body/query) |
| `GET` | `/v1/shares/{id}/content?path=` | mTLS + access token | `read` | Stream file download (supports HTTP `Range` for resume) |
| `POST` | `/v1/transfers` | mTLS + access token | `upload` (or `modify` if `overwrite: true`) | Initialize a chunked upload transfer |
| `GET` | `/v1/transfers` | mTLS + access token | — | List calling device's active/recent transfers |
| `GET` | `/v1/transfers/{id}` | mTLS + access token | — | Query transfer status and received chunk indices (for resume) |
| `PUT` | `/v1/transfers/{id}/chunks/{index}` | mTLS + access token | `upload`/`modify` | Upload a single chunk with `X-Chunk-SHA256` |
| `POST` | `/v1/transfers/{id}/commit` | mTLS + access token | `upload`/`modify` | Verify SHA-256, re-check grant, atomic commit |
| `POST` | `/v1/transfers/{id}/cancel` | mTLS + access token | — | Cancel transfer and delete staging data |
| `GET` | `/v1/shares/{id}/document?path=` | mTLS + access token | `read` | Fetch editable UTF-8 text file, version, and strong `ETag` |
| `PUT` | `/v1/shares/{id}/document?path=` | mTLS + access token | `modify` | Save edited text file with required `If-Match` |
| `GET` | `/v1/shares/{id}/revisions?path=` | mTLS + access token | `read` | List retained revisions for a file |
| `POST` | `/v1/shares/{id}/revisions/{revision_id}/restore` | mTLS + access token | `modify` + required `If-Match` | Restore a previous revision (creates a new head revision; does not delete history) |
| `GET` | `/v1/events` (WebSocket) | mTLS + access token | — | Authenticated event stream for share changes, revocations, transfer status, and file updates |

> **Note on `ARCHITECTURE.md` harmony:** Document endpoints use query parameter `?path=...` rather than `/files/{path}/document` to avoid encoded-slash ambiguity across HTTP stacks.

### B. Local Owner Control API (NOT exposed over LAN)

- `pairing.list_requests`
- `pairing.approve_request` (starts from zero permissions; owner explicitly toggles `list`, `read`, `upload`, `modify`, `delete`)
- `pairing.reject_request`
- `devices.list`, `devices.get`, `devices.revoke`
- `shares.list`, `shares.create`, `shares.update`, `shares.delete`
- `grants.set`, `grants.remove`
- `host.start`, `host.stop`, `host.list_interfaces`
- `revisions.list`, `revisions.restore`
- `audit.list`

## 8. Path canonicalization and safety rules

All logical paths MUST satisfy [ADR 0004](../adr/0004-path-canonicalization-and-share-isolation.md) and pass `protocol/fixtures/path-vectors.json`:

1. Relative only; empty string `""` denotes the share root (allowed only for directory listing, never for file content/edit/delete).
2. UTF-8, NFC normalized; reject invalid UTF-8 and unpaired surrogates.
3. `/` separator only; reject `\`.
4. Reject leading `/`, trailing `/`, consecutive `//`, and segments equal to `.` or `..`.
5. Reject NUL (`0x00`), ASCII control chars (`0x01`–`0x1F`, `0x7F`), and Windows forbidden chars (`<`, `>`, `:`, `"`, `|`, `?`, `*`). Note: rejecting `:` also blocks drive letters (`C:`) and NTFS Alternate Data Streams (`file.txt:stream`).
6. Reject segments ending with space (` `) or dot (`.`).
7. Reject Windows reserved device names (case-insensitive, with or without extension): `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`.
8. Max segment length: `255` UTF-8 bytes; max total path length: `1024` UTF-8 bytes.
9. Host resolution must step component-by-component from the pinned share root handle, refuse symlinks/junctions/reparse points (`SYMLINK_FORBIDDEN`), and re-verify containment before every filesystem operation.

## 8A. First-pairing identity and code rules

- During pairing mode only, TLS 1.3 accepts an unapproved client certificate as a **provisional identity** after the TLS implementation validates its encoding and proof of private-key possession. The certificate is not trusted for authorization merely because the TLS handshake succeeded.
- Before owner approval, that connection may call only pairing request creation, its own status polling, and cancellation. It cannot refresh sessions, list shares, transfer data, subscribe to events, or call local-owner operations. With pairing mode off, an unknown certificate is rejected at the TLS handshake.
- A 128-bit QR secret is transported in the QR payload. The manual fallback uses 12 random Crockford Base32 characters (60 bits). Both are one-use, expire after 120 seconds, and are invalidated when a new pairing code is generated.
- The host stores an HMAC-SHA-256 of each code under an OS-keystore-protected host secret, compares in constant time, consumes atomically, permits at most five failures per code, and rate-limits source IP attempts. Codes and QR payloads are never logged.
- On approval, the host pins the full client SPKI fingerprint and grants only the owner's selected per-share permissions. Only then can the client obtain session tokens.

## 9. Transfer format, staging, and atomic commit

1. **Initialize (`POST /v1/transfers`):**
   - Request specifies `share_id`, `path`, `size_bytes`, `sha256`, optional `chunk_size_bytes`, `overwrite` (default `false`), conditional `expected_etag`, and `client_transfer_id` (for idempotency).
   - Server checks permissions (`upload` for new file; `modify` + `overwrite: true` for replacing existing), checks size limit (`1 GiB`), checks available disk space + quota (returns `507 QUOTA_OR_DISK_FULL` early), and allocates a private staging file outside the share root.
   - Server responds with `transfer_id`, accepted `chunk_size_bytes`, `total_chunks`, `expires_at`, and `received_chunks` (empty on fresh transfer).
2. **Upload chunks (`PUT /v1/transfers/{id}/chunks/{index}`):**
   - Body is `application/octet-stream`.
   - `X-Chunk-SHA256` header is verified while streaming. Mismatch returns `422 INTEGRITY_MISMATCH` without marking the chunk received.
   - Exact length must equal `chunk_size_bytes` (or remaining bytes for the final chunk).
   - Idempotent: re-uploading an already-received chunk with the same SHA-256 succeeds (`200 OK`) so clients can safely retry after network drops.
   - Permission and revocation state are checked on every chunk.
3. **Resume:**
   - After a disconnect, client calls `GET /v1/transfers/{id}` to inspect `received_chunks` and uploads only missing indices until `expires_at`.
   - If the transfer expired or host restarted without persistent staging, server returns `404` and client restarts safely from scratch.
4. **Commit (`POST /v1/transfers/{id}/commit`):**
   - Re-checks active device status, session, and required share permission.
   - Confirms all chunks `0..total_chunks-1` are received and total byte size matches.
   - Verifies whole-file SHA-256 against the declared `sha256`.
   - If target exists:
     - If `overwrite` is `false` -> `409 CONFLICT_EXISTS`.
     - If `expected_etag` is missing -> `428 PRECONDITION_REQUIRED`. Every overwrite must name the exact version the client observed.
     - If `expected_etag` does not match the current target -> `412 PRECONDITION_FAILED` and the target remains untouched.
     - Saves previous target into revision storage (respecting max 10 retained revisions).
   - Acquires the same per-device/share operation lock used by permission revocation. Under that lock it re-checks device/session/grant, target identity and `expected_etag`, flushes the staging file, then performs an atomic same-volume rename and records the committed result. It releases the lock only after the commit outcome is durable. If revocation acquired the lock first, commit fails; if commit acquired it first, the owner does not see revocation success until that commit is done. Stage in an owner-private location on the same volume as the share when required by the platform's atomic rename semantics.
   - Emits `file.updated` / `file.created` WebSocket event and records an audit event.
5. **Downloads (`GET /v1/shares/{id}/content?path=`):**
   - Returns `ETag`, `Content-Length`, `X-Content-SHA256` (when available), and supports standard single-range `Range: bytes=start-end` (`206 Partial Content`) for resume.
   - Client downloads to a local temporary file, verifies SHA-256, then atomically commits.

## 10. Remote text editing and conflict handling

- Supported MVP extensions (UTF-8): `.txt`, `.md`, `.json`, `.xml`, `.py`, `.java`, `.js`, `.ts`, `.html`, `.css`.
- Max size: `10 MiB` (larger files must be downloaded instead of opened in the text editor).
- **Strong ETag format:** `"rev-<monotonic_id>-<sha256_prefix_16>"` (always double-quoted). Changes on every committed write or restore.
- **Read (`GET /v1/shares/{id}/document?path=`):** returns `{ share_id, path, version, etag, size_bytes, modified_at, encoding: "utf-8", content }`.
- **Save (`PUT /v1/shares/{id}/document?path=`):**
  - Requires `modify` permission and `If-Match` header matching the current ETag.
  - Missing `If-Match` -> `428 Precondition Required`.
  - Mismatch -> `412 Precondition Failed` with `{ current_version, current_etag, modified_at }` in `error.details`. Target file is untouched.
  - Valid match -> validates UTF-8, writes to staging file, preserves previous version in revision history (keep latest 10), `fsync` + atomic rename, returns new `version`, `etag`, `modified_at`, `sha256`.
- Rename over an existing destination requires `modify`, `overwrite: true`, and the destination's current strong `expected_etag`. Restoring a revision requires `If-Match` for the current head version. Missing or stale conditions return `428` or `412`; neither operation silently clobbers a concurrent change.
- **File watcher notifications:** WebSocket `file.updated` tells open editors that the remote file changed. It does NOT perform collaborative CRDT merging.

## 11. WebSocket event protocol (`/v1/events`)

- Authenticated with mTLS + bearer access token at upgrade time.
- Events are filtered against the device's current grants at send time. A device never receives paths, names, revisions, or transfer metadata for a share it cannot currently list/read; grant removal closes or narrows the stream before another share event is sent.
- Server checks device revocation and access token expiry before sending any event and immediately sends a close frame (`4001` revoked, `4002` session expired, `4003` host stopping) and closes the socket.
- Envelope schema (`protocol/schemas/ws-event.schema.json`):
  ```json
  {
    "event_id": "evt_01jabc...",
    "type": "file.updated",
    "occurred_at": "2026-12-25T14:00:00Z",
    "share_id": "shr_01j...",
    "payload": {
      "path": "notes/todo.md",
      "version": 4,
      "etag": "\"rev-4-9f86d081884c7d65\""
    }
  }
  ```
- Event types (v1): `share.updated`, `share.removed`, `grant.updated`, `device.revoked`, `transfer.progress`, `transfer.completed`, `transfer.failed`, `file.created`, `file.updated`, `file.deleted`, `host.stopping`, `ping`/`pong`.

## 12. Audit event fields and redaction denylist

See `protocol/schemas/audit-event.schema.json`. Every security-relevant event records:

- `event_id` (opaque ID)
- `timestamp` (UTC RFC 3339)
- `request_id` (correlation ID)
- `action` (enum, e.g., `pairing.requested`, `pairing.approved`, `pairing.rejected`, `device.revoked`, `share.created`, `share.removed`, `grant.updated`, `file.read`, `file.uploaded`, `file.modified`, `file.deleted`, `transfer.committed`, `transfer.failed`, `auth.failed`, `path.rejected`)
- `actor_type` (`owner`, `paired_device`, `unauthenticated_peer`, `system`)
- `actor_device_id` (opaque ID or `null`)
- `target_share_id` (opaque ID or `null`)
- `target_logical_path` (normalized relative path only, or `null`)
- `outcome` (`allowed`, `denied`, `failed`, `completed`, `cancelled`)
- `reason_code` (canonical error code or `null`)
- `bytes_transferred` (integer or `null`)

### Strict never-log denylist

The following MUST NEVER appear in audit events, application logs, telemetry, or crash reports:
- Passwords or passphrases
- Private keys or key material
- Pairing codes or QR secret tokens
- Access tokens, refresh tokens, `Authorization` headers, or session cookies
- Raw file contents or text editor drafts
- Local absolute filesystem paths (e.g., `C:\Users\...`, `/home/...`)
- Unsanitized peer display strings containing control characters or log-injection newlines

## 13. Security review findings to resolve before freeze

The internal consistency pass identified and addressed these design gaps:

- First pairing now explicitly allows a provisional client certificate only during pairing mode and only on pairing request/status/cancel routes. It is not trusted until owner approval; unknown identities cannot reach file or session endpoints.
- Manual fallback uses 60 bits and stores an HMAC under an OS-protected host secret rather than a plain fast hash of a low-entropy code.
- Replacing an existing target always requires `expected_etag`; omitted version is `428`, mismatch is `412`.
- WebSocket events are scoped to current grants, and revocation/commit use a shared serialization rule with a stated revocation linearization point.
- TLS 1.3 early data (0-RTT) is disabled to prevent replay of pairing and state-changing requests.

These are draft design decisions, not an independent security sign-off. A security-focused reviewer must still examine certificate verifier behavior on every platform, operation-lock implementation, filesystem race resistance, and the threat model before the spec is frozen.
