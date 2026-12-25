//! Shared, platform-neutral wire protocol definitions and validation rules.
//!
//! This crate intentionally has zero external dependencies during Phase 2 so
//! the workspace stays offline-locked while the protocol and security design
//! are reviewed. Serialization derives (`serde`) and Unicode NFC normalization
//! will be added after Phase 2 sign-off in Phase 3.

pub mod path;

/// Current wire protocol version (`/v1`).
pub const PROTOCOL_VERSION: u16 = 1;

/// Default mDNS / DNS-SD service type on the local network.
pub const MDNS_SERVICE_TYPE: &str = "_mutualwifi._tcp.local.";

/// Maximum file size allowed per transfer item in MVP (1 GiB).
pub const MAX_ITEM_SIZE_BYTES: u64 = 1_073_741_824;

/// Default chunk size for bounded uploads (4 MiB).
pub const DEFAULT_CHUNK_SIZE_BYTES: u64 = 4_194_304;

/// Minimum allowed chunk size for bounded uploads (1 MiB).
pub const MIN_CHUNK_SIZE_BYTES: u64 = 1_048_576;

/// Maximum allowed chunk size for bounded uploads (8 MiB).
pub const MAX_CHUNK_SIZE_BYTES: u64 = 8_388_608;

/// Maximum UTF-8 text file size accepted by the remote editor (10 MiB).
pub const MAX_TEXT_EDIT_BYTES: u64 = 10_485_760;

/// Default number of committed revisions retained per file.
pub const MAX_RETAINED_REVISIONS: u32 = 10;

/// Maximum UTF-8 byte length of a relative logical path.
pub const MAX_LOGICAL_PATH_BYTES: usize = 1024;

/// Maximum UTF-8 byte length of a single logical path segment.
pub const MAX_PATH_SEGMENT_BYTES: usize = 255;

/// Lifetime of a one-time pairing code in seconds.
pub const PAIRING_CODE_TTL_SECONDS: u64 = 120;

/// Lifetime of a short-lived session access token in seconds (15 min).
pub const ACCESS_TOKEN_TTL_SECONDS: u64 = 900;

/// Default lifetime of a rotating refresh token in seconds (7 days).
pub const REFRESH_TOKEN_TTL_SECONDS: u64 = 604_800;

/// Maximum failed attempts before a pairing code is invalidated.
pub const PAIRING_MAX_FAILURES_PER_CODE: u32 = 5;

/// Default TTL for abandoned upload staging data in seconds (24 hours).
pub const STAGING_TTL_SECONDS: u64 = 86_400;

/// Initial UTF-8 file extensions supported by the remote text editor.
pub const EDITABLE_TEXT_EXTENSIONS: &[&str] = &[
    "txt", "md", "json", "xml", "py", "java", "js", "ts", "html", "css",
];

/// Independent per-share permissions granted to a paired device.
///
/// Default is strictly no access (`PermissionSet::none()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PermissionSet {
    pub list: bool,
    pub read: bool,
    pub upload: bool,
    pub modify: bool,
    pub delete: bool,
}

impl PermissionSet {
    /// Returns a permission set with every capability disabled.
    pub const fn none() -> Self {
        Self {
            list: false,
            read: false,
            upload: false,
            modify: false,
            delete: false,
        }
    }

    /// Returns true if at least one permission is granted.
    pub const fn has_any(self) -> bool {
        self.list || self.read || self.upload || self.modify || self.delete
    }
}

/// Supported device platforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
    Android,
    Ios,
}

/// Status of a pairing request lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairingStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
    Cancelled,
}

/// Status of a paired device record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceStatus {
    Approved,
    Revoked,
}

/// Direction of a chunked transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferDirection {
    Upload,
    Download,
}

/// Lifecycle state of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    Pending,
    InProgress,
    Committing,
    Completed,
    Cancelled,
    Failed,
    Expired,
}

/// Canonical error codes shared across HTTP responses and platform clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidRequest,
    PathInvalid,
    SymlinkForbidden,
    Unauthenticated,
    DeviceRevoked,
    PermissionDenied,
    PairingCodeInvalid,
    PairingCodeExpired,
    PairingNotFound,
    ResourceNotFound,
    ConflictExists,
    PreconditionFailed,
    PreconditionRequired,
    FileTooLarge,
    IntegrityMismatch,
    QuotaOrDiskFull,
    RateLimited,
    HostStopping,
    UnsupportedProtocol,
    InternalError,
}

impl ErrorCode {
    /// Returns the wire-protocol string identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::PathInvalid => "PATH_INVALID",
            Self::SymlinkForbidden => "SYMLINK_FORBIDDEN",
            Self::Unauthenticated => "UNAUTHENTICATED",
            Self::DeviceRevoked => "DEVICE_REVOKED",
            Self::PermissionDenied => "PERMISSION_DENIED",
            Self::PairingCodeInvalid => "PAIRING_CODE_INVALID",
            Self::PairingCodeExpired => "PAIRING_CODE_EXPIRED",
            Self::PairingNotFound => "PAIRING_NOT_FOUND",
            Self::ResourceNotFound => "RESOURCE_NOT_FOUND",
            Self::ConflictExists => "CONFLICT_EXISTS",
            Self::PreconditionFailed => "PRECONDITION_FAILED",
            Self::PreconditionRequired => "PRECONDITION_REQUIRED",
            Self::FileTooLarge => "FILE_TOO_LARGE",
            Self::IntegrityMismatch => "INTEGRITY_MISMATCH",
            Self::QuotaOrDiskFull => "QUOTA_OR_DISK_FULL",
            Self::RateLimited => "RATE_LIMITED",
            Self::HostStopping => "HOST_STOPPING",
            Self::UnsupportedProtocol => "UNSUPPORTED_PROTOCOL",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }

    /// Returns the HTTP status code mapped to this error.
    pub const fn http_status(self) -> u16 {
        match self {
            Self::InvalidRequest | Self::PathInvalid => 400,
            Self::Unauthenticated | Self::DeviceRevoked => 401,
            Self::SymlinkForbidden | Self::PermissionDenied | Self::PairingCodeInvalid => 403,
            Self::PairingNotFound | Self::ResourceNotFound => 404,
            Self::ConflictExists => 409,
            Self::PairingCodeExpired => 410,
            Self::PreconditionFailed => 412,
            Self::FileTooLarge => 413,
            Self::IntegrityMismatch => 422,
            Self::UnsupportedProtocol => 426,
            Self::PreconditionRequired => 428,
            Self::RateLimited => 429,
            Self::InternalError => 500,
            Self::HostStopping => 503,
            Self::QuotaOrDiskFull => 507,
        }
    }
}

/// Audit event outcome classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditOutcome {
    Allowed,
    Denied,
    Failed,
    Completed,
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_permissions_deny_all() {
        let perms = PermissionSet::default();
        assert_eq!(perms, PermissionSet::none());
        assert!(!perms.has_any());
    }

    #[test]
    fn error_code_http_mappings_match_spec() {
        assert_eq!(ErrorCode::PathInvalid.http_status(), 400);
        assert_eq!(ErrorCode::DeviceRevoked.http_status(), 401);
        assert_eq!(ErrorCode::SymlinkForbidden.http_status(), 403);
        assert_eq!(ErrorCode::ConflictExists.http_status(), 409);
        assert_eq!(ErrorCode::PreconditionFailed.http_status(), 412);
        assert_eq!(ErrorCode::PreconditionRequired.http_status(), 428);
        assert_eq!(ErrorCode::QuotaOrDiskFull.http_status(), 507);
    }
}
