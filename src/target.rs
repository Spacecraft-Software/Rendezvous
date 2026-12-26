// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation and resolution of the files and URLs to queue.

use std::ffi::OsString;
use std::path::Path;

use serde_json::{Value, json};

use crate::error::{AppError, ErrorCode, sanitize};

/// What kind of thing a target is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    Url,
}

/// One validated target.
#[derive(Debug, Clone)]
pub(crate) struct Target {
    /// As given on the command line.
    pub(crate) input: String,
    /// What is sent to mpv: an absolute path, or the URL untouched.
    pub(crate) resolved: String,
    pub(crate) kind: Kind,
    /// For files: whether the path exists. URLs are never checked.
    pub(crate) exists: bool,
}

impl Target {
    pub(crate) fn record(&self, action: &str, reason: Option<&str>) -> Value {
        let mut v = json!({
            "target": self.input,
            "resolved": self.resolved,
            "kind": match self.kind { Kind::File => "file", Kind::Url => "url" },
            "action": action,
        });
        if let (Some(r), Some(map)) = (reason, v.as_object_mut()) {
            map.insert("reason".into(), r.into());
        }
        v
    }
}

/// umpv's URL rule: the text before `://` is only ASCII letters, digits, `_`.
pub(crate) fn is_url(text: &str) -> bool {
    text.split_once("://").is_some_and(|(scheme, _)| {
        scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The control characters the CLI Standard's threat model rejects
/// (0x00–0x08, 0x0B–0x0C, 0x0E–0x1F; tab, LF and CR are allowed).
fn is_rejected_control(c: char) -> bool {
    matches!(c, '\u{00}'..='\u{08}' | '\u{0B}'..='\u{0C}' | '\u{0E}'..='\u{1F}')
}

/// Validates and resolves every target. Fails on the first invalid one.
pub(crate) fn resolve_all(inputs: &[OsString]) -> Result<Vec<Target>, AppError> {
    inputs.iter().map(resolve_one).collect()
}

fn resolve_one(raw: &OsString) -> Result<Target, AppError> {
    // mpv's JSON IPC carries UTF-8 strings only, so a non-UTF-8 name cannot
    // be sent to a running player.
    let Some(input) = raw.to_str() else {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            format!(
                "target `{}` is not valid UTF-8",
                sanitize(&raw.to_string_lossy())
            ),
            "rendezvous queue add -- <utf-8-path>",
        ));
    };
    if input.is_empty() {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            "empty target",
            "rendezvous queue add -- <target>",
        ));
    }
    if input.chars().any(is_rejected_control) {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            format!("target `{}` contains a control character", sanitize(input)),
            "rendezvous queue add -- <target-without-control-characters>",
        ));
    }
    if is_url(input) {
        return Ok(Target {
            input: input.to_owned(),
            resolved: input.to_owned(),
            kind: Kind::Url,
            exists: true,
        });
    }
    let absolute = std::path::absolute(Path::new(input)).map_err(|e| {
        AppError::new(
            ErrorCode::InvalidArgument,
            format!("cannot make `{}` absolute: {e}", sanitize(input)),
            "rendezvous queue add -- /absolute/path",
        )
    })?;
    let exists = absolute.exists();
    // `absolute` of a UTF-8 input under a UTF-8 working directory is UTF-8;
    // a non-UTF-8 working directory is reported like a non-UTF-8 target.
    let Some(resolved) = absolute.to_str().map(str::to_owned) else {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            format!("resolved path of `{}` is not valid UTF-8", sanitize(input)),
            "rendezvous queue add -- /absolute/utf-8/path",
        ));
    };
    Ok(Target {
        input: input.to_owned(),
        resolved,
        kind: Kind::File,
        exists,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_rule_matches_umpv() {
        assert!(is_url("https://example.org/a.mkv"));
        assert!(is_url("av://lavfi:sine"));
        assert!(is_url("ytdl_x://id"));
        assert!(!is_url("./my file://odd.mkv"));
        assert!(!is_url("plain.mkv"));
        assert!(!is_url("a-b://x"));
    }

    #[test]
    fn rejects_escape_but_allows_tab() {
        let bad = resolve_one(&OsString::from("x\u{1b}[2J"));
        assert_eq!(bad.err().map(|e| e.code), Some(ErrorCode::InvalidArgument));
        let ok = resolve_one(&OsString::from("/no/such\tfile.mkv"));
        assert_eq!(ok.ok().map(|t| t.exists), Some(false));
    }

    #[test]
    fn relative_paths_become_absolute() {
        let t = resolve_one(&OsString::from("clip.mkv")).ok();
        assert!(t.is_some_and(|t| Path::new(&t.resolved).is_absolute() && t.kind == Kind::File));
    }
}
