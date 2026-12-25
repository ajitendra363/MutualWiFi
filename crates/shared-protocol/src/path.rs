//! Strict cross-platform logical path validation rules.
//!
//! Enforces the grammar defined in `docs/PROTOCOL_SPEC.md` section 8 and
//! `adr/0004-path-canonicalization-and-share-isolation.md`.
//!
//! Note: Unicode NFC normalization will be added once the audited
//! `unicode-normalization` dependency is approved in Phase 3. Filesystem
//! containment (no-follow, reparse-point checks, and handle-scoped walking)
//! is performed by the host service in addition to these checks.

use crate::{MAX_LOGICAL_PATH_BYTES, MAX_PATH_SEGMENT_BYTES};

/// Reason a logical relative path was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    EmptyNotAllowed,
    TooLong,
    SegmentTooLong,
    LeadingSlash,
    TrailingSlash,
    EmptySegment,
    DotSegment,
    ParentTraversal,
    BackslashSeparator,
    ControlCharacter,
    ForbiddenCharacter,
    TrailingDotOrSpace,
    WindowsReservedName,
}

/// Validates a logical path relative to a share root.
///
/// When `allow_empty` is `true`, `""` is accepted to represent the share root
/// (used only for directory listings).
pub fn validate_relative_path(path: &str, allow_empty: bool) -> Result<(), PathError> {
    if path.is_empty() {
        return if allow_empty {
            Ok(())
        } else {
            Err(PathError::EmptyNotAllowed)
        };
    }

    if path.len() > MAX_LOGICAL_PATH_BYTES {
        return Err(PathError::TooLong);
    }

    if path.starts_with('/') {
        return Err(PathError::LeadingSlash);
    }

    if path.ends_with('/') {
        return Err(PathError::TrailingSlash);
    }

    if path.contains('\\') {
        return Err(PathError::BackslashSeparator);
    }

    for segment in path.split('/') {
        validate_segment(segment)?;
    }

    Ok(())
}

fn validate_segment(segment: &str) -> Result<(), PathError> {
    if segment.is_empty() {
        return Err(PathError::EmptySegment);
    }

    if segment.len() > MAX_PATH_SEGMENT_BYTES {
        return Err(PathError::SegmentTooLong);
    }

    if segment == "." {
        return Err(PathError::DotSegment);
    }

    if segment == ".." {
        return Err(PathError::ParentTraversal);
    }

    if segment.ends_with('.') || segment.ends_with(' ') {
        return Err(PathError::TrailingDotOrSpace);
    }

    for ch in segment.chars() {
        let code = ch as u32;
        if code <= 0x1F || code == 0x7F {
            return Err(PathError::ControlCharacter);
        }
        if matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
            return Err(PathError::ForbiddenCharacter);
        }
    }

    if is_windows_reserved_name(segment) {
        return Err(PathError::WindowsReservedName);
    }

    Ok(())
}

fn is_windows_reserved_name(segment: &str) -> bool {
    let base = segment.split('.').next().unwrap_or(segment);
    matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_relative_paths() {
        assert_eq!(validate_relative_path("", true), Ok(()));
        assert_eq!(
            validate_relative_path("", false),
            Err(PathError::EmptyNotAllowed)
        );

        for path in [
            "notes.txt",
            "docs/2026/project-plan.md",
            "photos/IMG_001.JPG",
            "code/main.rs",
            "folder/sub.folder/file_v2.tar.gz",
            "archive/con_notes.txt",
            "archive/my.con",
            "café/résumé.txt",
        ] {
            assert_eq!(validate_relative_path(path, false), Ok(()), "path={path}");
        }
    }

    #[test]
    fn rejects_invalid_paths_matching_shared_vectors() {
        let cases = [
            ("/etc/passwd", PathError::LeadingSlash),
            ("docs/", PathError::TrailingSlash),
            ("docs//file.txt", PathError::EmptySegment),
            ("../secret.txt", PathError::ParentTraversal),
            ("docs/../secret.txt", PathError::ParentTraversal),
            ("docs/./file.txt", PathError::DotSegment),
            (".", PathError::DotSegment),
            ("..", PathError::ParentTraversal),
            ("docs\\file.txt", PathError::BackslashSeparator),
            ("C:file.txt", PathError::ForbiddenCharacter),
            ("C:/Windows/System32", PathError::ForbiddenCharacter),
            ("notes.txt:ads_stream", PathError::ForbiddenCharacter),
            ("CON", PathError::WindowsReservedName),
            ("con.txt", PathError::WindowsReservedName),
            ("docs/NUL.md", PathError::WindowsReservedName),
            ("PRN", PathError::WindowsReservedName),
            ("AUX.json", PathError::WindowsReservedName),
            ("COM1", PathError::WindowsReservedName),
            ("LPT9.log", PathError::WindowsReservedName),
            ("bad?.txt", PathError::ForbiddenCharacter),
            ("bad*.txt", PathError::ForbiddenCharacter),
            ("bad<name>.txt", PathError::ForbiddenCharacter),
            ("bad|name.txt", PathError::ForbiddenCharacter),
            ("bad\"name.txt", PathError::ForbiddenCharacter),
            ("trailing.", PathError::TrailingDotOrSpace),
            ("trailing ", PathError::TrailingDotOrSpace),
            ("dir /file.txt", PathError::TrailingDotOrSpace),
            ("file\0name.txt", PathError::ControlCharacter),
            ("line\nbreak.txt", PathError::ControlCharacter),
        ];

        for (path, expected) in cases {
            assert_eq!(
                validate_relative_path(path, false),
                Err(expected),
                "path={path:?}"
            );
        }
    }

    #[test]
    fn rejects_oversized_paths_and_segments() {
        let long_seg = "a".repeat(MAX_PATH_SEGMENT_BYTES + 1);
        assert_eq!(
            validate_relative_path(&long_seg, false),
            Err(PathError::SegmentTooLong)
        );

        let long_path = format!(
            "{}/{}/{}/{}/{}",
            "a".repeat(220),
            "b".repeat(220),
            "c".repeat(220),
            "d".repeat(220),
            "e".repeat(220)
        );
        assert_eq!(
            validate_relative_path(&long_path, false),
            Err(PathError::TooLong)
        );
    }
}
