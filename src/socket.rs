// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Socket-path resolution (shared with umpv) and the ownership check.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};

use crate::error::{AppError, ErrorCode};

/// The file name umpv uses inside its base directory.
const UMPV_SOCKET_NAME: &str = ".umpv";

/// umpv's base-directory variables, in umpv's order (PRD §2).
const BASE_DIR_VARS: [&str; 4] = ["UMPV_SOCKET_DIR", "XDG_RUNTIME_DIR", "HOME", "TMPDIR"];

/// A resolved socket path and where it came from.
#[derive(Debug, Clone)]
pub(crate) struct SocketPath {
    pub(crate) path: PathBuf,
    /// `--socket`, `RENDEZVOUS_SOCKET`, or the umpv variable that decided it.
    pub(crate) source: String,
}

impl SocketPath {
    /// True when this is the umpv-shared socket rather than an override.
    pub(crate) fn shared_with_umpv(&self) -> bool {
        BASE_DIR_VARS.contains(&self.source.as_str())
    }

    /// The launch lock sits beside the socket.
    pub(crate) fn lock_path(&self) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(".lock");
        PathBuf::from(name)
    }

    pub(crate) fn display(&self) -> String {
        crate::error::sanitize(&self.path.to_string_lossy())
    }
}

/// Resolves the socket path from an explicit override or the environment.
///
/// `explicit_source` names where `explicit` came from (`--socket` or
/// `RENDEZVOUS_SOCKET`); clap folds the two together.
pub(crate) fn resolve(
    explicit: Option<PathBuf>,
    explicit_source: &str,
) -> Result<SocketPath, AppError> {
    resolve_with(explicit, explicit_source, |name| std::env::var_os(name))
}

fn resolve_with(
    explicit: Option<PathBuf>,
    explicit_source: &str,
    get: impl Fn(&str) -> Option<OsString>,
) -> Result<SocketPath, AppError> {
    if let Some(path) = explicit.filter(|p| !p.as_os_str().is_empty()) {
        return Ok(SocketPath {
            path,
            source: explicit_source.to_owned(),
        });
    }
    // umpv treats an empty variable as unset (`os.getenv(x) or …`).
    for var in BASE_DIR_VARS {
        if let Some(dir) = get(var).filter(|v| !v.is_empty()) {
            return Ok(SocketPath {
                path: Path::new(&dir).join(UMPV_SOCKET_NAME),
                source: var.to_owned(),
            });
        }
    }
    Err(AppError::new(
        ErrorCode::NotFound,
        "no socket directory: none of UMPV_SOCKET_DIR, XDG_RUNTIME_DIR, HOME or TMPDIR is set",
        "rendezvous --socket /run/user/$(id -u)/.umpv player status",
    ))
}

/// What is at the socket path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// Nothing there.
    Absent,
    /// A socket owned by the current user.
    Ours,
}

/// Checks the socket path: absent, or a socket owned by us. Anything else —
/// a regular file, a symlink, another user's socket — is refused, because
/// the `$TMPDIR` fallback may be a shared directory (R-105).
pub(crate) fn inspect(sock: &SocketPath) -> Result<State, AppError> {
    match fs::symlink_metadata(&sock.path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let parent = sock.path.parent().unwrap_or_else(|| Path::new("/"));
            if parent.is_dir() {
                Ok(State::Absent)
            } else {
                Err(AppError::new(
                    ErrorCode::NotFound,
                    format!(
                        "socket directory `{}` does not exist",
                        crate::error::sanitize(&parent.to_string_lossy())
                    ),
                    format!("mkdir -p '{}'", parent.to_string_lossy()),
                ))
            }
        }
        Err(e) => Err(AppError::new(
            ErrorCode::PermissionDenied,
            format!("cannot inspect socket `{}`: {e}", sock.display()),
            format!("ls -l '{}'", sock.path.to_string_lossy()),
        )),
        Ok(meta) => {
            if !meta.file_type().is_socket() {
                return Err(AppError::new(
                    ErrorCode::PermissionDenied,
                    format!("`{}` exists but is not a socket", sock.display()),
                    format!("ls -l '{}'", sock.path.to_string_lossy()),
                ));
            }
            check_owner(&sock.path, &meta)?;
            Ok(State::Ours)
        }
    }
}

/// Refuses a file not owned by the current user.
pub(crate) fn check_owner(path: &Path, meta: &fs::Metadata) -> Result<(), AppError> {
    let me = rustix::process::getuid().as_raw();
    if meta.uid() == me {
        Ok(())
    } else {
        Err(AppError::new(
            ErrorCode::PermissionDenied,
            format!(
                "`{}` belongs to uid {}, not to the current user (uid {me})",
                crate::error::sanitize(&path.to_string_lossy()),
                meta.uid()
            ),
            "rendezvous --socket \"$XDG_RUNTIME_DIR/.umpv\" player status",
        )
        .with("owner_uid", meta.uid()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let owned: Vec<(String, OsString)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |name| {
            owned
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    #[test]
    fn follows_umpv_order() {
        let got = resolve_with(
            None,
            "--socket",
            env(&[("HOME", "/home/u"), ("XDG_RUNTIME_DIR", "/run/user/1")]),
        );
        let sock = got.ok();
        assert_eq!(
            sock.as_ref().map(|s| s.path.clone()),
            Some(PathBuf::from("/run/user/1/.umpv"))
        );
        assert_eq!(sock.map(|s| s.source), Some("XDG_RUNTIME_DIR".to_owned()));
    }

    #[test]
    fn empty_variable_counts_as_unset() {
        let got = resolve_with(
            None,
            "--socket",
            env(&[("UMPV_SOCKET_DIR", ""), ("TMPDIR", "/tmp")]),
        );
        assert_eq!(got.ok().map(|s| s.path), Some(PathBuf::from("/tmp/.umpv")));
    }

    #[test]
    fn explicit_override_wins_and_is_not_shared() {
        let got = resolve_with(
            Some(PathBuf::from("/x/s")),
            "--socket",
            env(&[("HOME", "/h")]),
        );
        let sock = got.ok();
        assert_eq!(sock.as_ref().map(SocketPath::shared_with_umpv), Some(false));
        assert_eq!(
            sock.map(|s| s.lock_path()),
            Some(PathBuf::from("/x/s.lock"))
        );
    }

    #[test]
    fn nothing_set_is_not_found() {
        let got = resolve_with(None, "--socket", env(&[]));
        assert_eq!(got.err().map(|e| e.code), Some(ErrorCode::NotFound));
    }
}
