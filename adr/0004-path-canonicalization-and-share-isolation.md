# ADR 0004: Path canonicalization and share root isolation

- Status: Accepted for the internally reviewed v1 design baseline; filesystem implementation review required
- Date: 2026-12-25
- Phase: Phase 2 (Protocol and security design)

## Context

Mutual Wi-Fi supports Windows, Linux, Android (SAF), and iOS (security-scoped bookmarks). A malicious or buggy peer could send path traversal sequences (`../`), Windows reserved device names (`CON`, `NUL`), NTFS Alternate Data Streams (`file.txt:stream`), mixed separators, Unicode confusables, or exploit symlinks/junctions inside a shared folder to read or overwrite files outside the granted root.

## Decision

1. **Opaque share IDs:** Clients never send or receive local absolute host paths. Every resource is addressed by an opaque `share_id` plus a relative logical path.
2. **Strict logical path grammar:**
   - UTF-8, NFC-normalized, forward slash `/` separators only (reject `\`). Implementations MUST reject non-NFC input before filesystem lookup; a later shared normalization dependency cannot silently rewrite a user-selected filename.
   - Reject leading or trailing `/`, empty segments (`//`), `.`, `..`, NUL (`\0`), and ASCII control characters (`0x00`–`0x1F`, `0x7F`).
   - Reject Windows drive prefixes (`C:`), colon (`:`) anywhere in a segment (blocks Alternate Data Streams), wildcard/invalid Windows characters (`<`, `>`, `"`, `|`, `?`, `*`).
   - Reject segments ending with a space or dot (`.`).
   - Reject Windows reserved device names case-insensitively with or without extensions (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, e.g., `con.txt`).
   - Enforce max segment length (255 UTF-8 bytes) and max relative path length (1024 UTF-8 bytes).
   - Apply the same strict subset across **all** host OSes so files created on Linux/Android cannot break Windows clients or hosts.
3. **Host filesystem containment (defense in depth):**
   - Resolve relative path components **step by step** from the pinned share root directory handle (never string concatenation + naive `starts_with`).
   - Reject symbolic links, Windows directory junctions, and reparse points anywhere along the resolved path or target (`O_NOFOLLOW` on Unix, `FILE_FLAG_OPEN_REPARSE_POINT` and reparse-attribute check on Windows).
   - Verify canonical resolved path still resides strictly beneath the canonical share root before every open, read, write, rename, or delete.
   - Check permissions and share grant status immediately before filesystem access (avoid stale check races).
   - On Android SAF and iOS bookmarks, resolve strictly through the granted document tree URI / security-scoped bookmark; reject any document ID outside the granted root.

## Alternatives considered

- **Allowing OS-native relaxed rules on Linux:** Creates cross-platform interoperability bugs and weakens defense against clients copying files to Windows peers.
- **String-only `canonicalize().starts_with(root)`:** Vulnerable to prefix bugs (`/share` vs `/share-secret`), symlink TOCTOU races, and Windows junction edge cases unless combined with component-wise / no-follow handle checks.

## Consequences

- Shared validation rules are implemented once in `crates/shared-protocol` and tested against cross-platform vectors in `protocol/fixtures/path-vectors.json`.
- Legitimate files containing reserved Windows characters or symlinks pointing outside a share are intentionally skipped during listing or rejected with explicit error codes (`PATH_INVALID`, `SYMLINK_FORBIDDEN`).
