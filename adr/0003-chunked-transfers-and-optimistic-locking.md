# ADR 0003: Chunked SHA-256 transfers and optimistic document locking

- Status: Accepted for the internally reviewed v1 design baseline
- Date: 2026-12-25
- Phase: Phase 2 (Protocol and security design)

## Context

Wi-Fi connections drop frequently, files can be up to 1 GiB in MVP, and multiple paired devices may open the same text file at the same time. Partial writes must never corrupt existing files, and concurrent edits must never silently overwrite each other.

## Decision

1. **Bounded chunked transfers with staging and atomic commit:**
   - Upload transfers begin with `POST /v1/transfers`, returning a `transfer_id`, negotiated `chunk_size_bytes` (default 4 MiB, allowed 1 MiB–8 MiB), and server-side expiry.
   - Chunks are uploaded via idempotent `PUT /v1/transfers/{id}/chunks/{index}` carrying `X-Chunk-SHA256`.
   - Incoming chunks are written to a private staging directory outside the browsable share root so incomplete uploads are never visible or executable inside the share.
   - `POST /v1/transfers/{id}/commit` re-checks active device permissions, verifies total byte count and whole-file SHA-256, checks disk space / quota, flushes (`fsync`), preserves the previous version in revision history when overwriting (latest 10 revisions retained by default), and commits via atomic rename.
   - Overwriting an existing file requires explicit `modify` permission, `overwrite: true`, and a matching `expected_etag`. Missing `expected_etag` returns `428 PRECONDITION_REQUIRED`; a stale one returns `412 PRECONDITION_FAILED`.
2. **Optimistic locking for remote text edits:**
   - Editable UTF-8 text files (`.txt`, `.md`, `.json`, `.xml`, `.py`, `.java`, `.js`, `.ts`, `.html`, `.css`, up to 10 MiB initially) are fetched via `GET /v1/shares/{id}/document?path=...` returning content, `version`, and a strong `ETag`.
   - Saves via `PUT /v1/shares/{id}/document?path=...` require `If-Match`. Missing `If-Match` returns `428 Precondition Required`. Mismatched `ETag` returns `412 Precondition Failed` without modifying the file, allowing the client to preserve the user's draft and offer Reload, Save as a copy, or explicit Replace.
   - Query parameter `?path=...` is used instead of a path segment `/files/{path}/document` to eliminate percent-encoded slash ambiguity across HTTP routers and platforms.
3. **Scope boundary:** File change events over `/v1/events` notify clients to refresh. Real-time simultaneous collaborative editing (CRDT/OT) is explicitly deferred to a later design.

## Alternatives considered

- **Single-request multipart upload:** Fails badly on Wi-Fi drops, increases memory/retry cost, and complicates progress reporting and cancellation.
- **Last-write-wins editing:** Silently destroys user work.
- **Pessimistic file locks:** Deadlocks when mobile clients sleep or lose Wi-Fi connectivity.

## Consequences

- Clients must verify SHA-256 for downloads as well as uploads before displaying completion.
- Staging files must be garbage-collected on cancel, revoke, host shutdown, and TTL expiry.
- Revision storage consumes additional owner disk space and must enforce the configured retention count (default 10) and quota.
