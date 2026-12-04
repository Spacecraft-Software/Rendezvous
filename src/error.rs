// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The one application error type, and the stable `error.code` vocabulary.
//!
//! Every failure path ends in an [`AppError`]; `main` renders it as a
//! `[ERROR]` line (human mode) or a single-line `error` envelope (machine
//! mode) and exits with [`ErrorCode::exit_code`]. The codes and exit statuses
//! are part of the public interface and are listed by `rendezvous schema`.

use std::fmt;

use serde_json::{Map, Value};

/// Stable, upper-snake-case error codes (CLI Standard, exit-codes §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorCode {
    /// An argument failed validation (exit 2).
    InvalidArgument,
    /// A required argument was not given, or confirmation is needed (exit 2).
    MissingArgument,
    /// No target remained to queue, or no player is listening (exit 3).
    NotFound,
    /// The socket or lock belongs to another user, or is not a socket (exit 4).
    PermissionDenied,
    /// The launch lock stayed held past the launch timeout (exit 5).
    Conflict,
    /// mpv could not be found or executed (exit 6).
    DependencyMissing,
    /// mpv started but its socket never became ready (exit 6).
    LaunchFailed,
    /// mpv did not answer within the reply timeout (exit 7).
    Timeout,
    /// The IPC connection failed or carried a malformed reply (exit 7).
    IpcFailed,
    /// A bug in Rendezvous (exit 1).
    InternalError,
}

/// Every code, in the order `schema` lists them.
pub(crate) const ALL_CODES: [ErrorCode; 10] = [
    ErrorCode::InvalidArgument,
    ErrorCode::MissingArgument,
    ErrorCode::NotFound,
    ErrorCode::PermissionDenied,
    ErrorCode::Conflict,
    ErrorCode::DependencyMissing,
    ErrorCode::LaunchFailed,
    ErrorCode::Timeout,
    ErrorCode::IpcFailed,
    ErrorCode::InternalError,
];

impl ErrorCode {
    /// The wire spelling of the code.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidArgument => "INVALID_ARGUMENT",
            Self::MissingArgument => "MISSING_ARGUMENT",
            Self::NotFound => "NOT_FOUND",
            Self::PermissionDenied => "PERMISSION_DENIED",
            Self::Conflict => "CONFLICT",
            Self::DependencyMissing => "DEPENDENCY_MISSING",
            Self::LaunchFailed => "LAUNCH_FAILED",
            Self::Timeout => "TIMEOUT",
            Self::IpcFailed => "IPC_FAILED",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }

    /// The process exit status for this code.
    ///
    /// 0–5 follow the canonical map; 6 and 7 are Rendezvous-specific and are
    /// declared in `rendezvous schema` (PRD §3.1).
    pub(crate) const fn exit_code(self) -> u8 {
        match self {
            Self::InternalError => 1,
            Self::InvalidArgument | Self::MissingArgument => 2,
            Self::NotFound => 3,
            Self::PermissionDenied => 4,
            Self::Conflict => 5,
            Self::DependencyMissing | Self::LaunchFailed => 6,
            Self::Timeout | Self::IpcFailed => 7,
        }
    }

    /// One-line meaning, used by `schema`.
    pub(crate) const fn meaning(self) -> &'static str {
        match self {
            Self::InvalidArgument => "an argument failed validation",
            Self::MissingArgument => "a required argument or confirmation was not given",
            Self::NotFound => "no target left to queue, or no player is listening",
            Self::PermissionDenied => {
                "socket or lock is not a socket/file owned by the current user"
            }
            Self::Conflict => "the launch lock stayed held past the launch timeout",
            Self::DependencyMissing => "mpv could not be found or executed",
            Self::LaunchFailed => "mpv started but its socket never became ready",
            Self::Timeout => "mpv did not answer within the reply timeout",
            Self::IpcFailed => "the IPC connection failed or carried a malformed reply",
            Self::InternalError => "an unexpected internal failure (a bug)",
        }
    }
}

/// A failure, carrying everything the structured `error` envelope needs.
#[derive(Debug, Clone)]
pub(crate) struct AppError {
    pub(crate) code: ErrorCode,
    /// One sentence, lowercase first word, no trailing period.
    pub(crate) message: String,
    /// A runnable command that resolves or investigates the failure.
    pub(crate) hint: String,
    /// Extension fields, emitted as siblings of `message`. Boxed so the
    /// error stays small on every `Result` path (`clippy::result_large_err`).
    pub(crate) extra: Box<Map<String, Value>>,
}

impl AppError {
    pub(crate) fn new(
        code: ErrorCode,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            hint: hint.into(),
            extra: Box::default(),
        }
    }

    /// Attaches an extension field.
    pub(crate) fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.extra.insert(key.to_owned(), value.into());
        self
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for AppError {}

/// Makes text safe to echo back in a message: control characters are shown
/// as escapes so a hostile file name cannot rewrite the terminal.
pub(crate) fn sanitize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_avoid_posix_reserved_band() {
        for code in ALL_CODES {
            assert!(code.exit_code() < 126, "{code:?}");
        }
    }

    #[test]
    fn sanitize_escapes_control_characters() {
        assert_eq!(sanitize("a\u{1b}[2Jb\n"), "a\\u{1b}[2Jb\\n");
        assert_eq!(sanitize("plain é"), "plain é");
    }
}
