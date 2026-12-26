// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Socket-path resolution (shared with umpv) and the ownership check.
//!
//! On Windows the "socket" is mpv's named pipe. umpv uses `\\.\pipe\umpv`
//! there whatever the environment says, and so does Rendezvous (R-404).
//! A pipe has no file to own or go stale, so the ownership check and the
//! stale state are Unix-only, and the launch lock lives in the per-user
//! temporary directory, since it cannot sit beside a pipe.

use std::ffi::OsString;
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};

use crate::error::{AppError, ErrorCode};

/// The file name umpv uses inside its base directory.
const UMPV_SOCKET_NAME: &str = ".umpv";

/// umpv's base-directory variables, in umpv's order (PRD §2).
const BASE_DIR_VARS: [&str; 4] = ["UMPV_SOCKET_DIR", "XDG_RUNTIME_DIR", "HOME", "TMPDIR"];

/// umpv's pipe on Windows (`get_socket_path`, `os.name == "nt"`).
#[cfg(windows)]
const UMPV_PIPE: &str = r"\\.\pipe\umpv";

/// The `source` reported for the Windows default.
const WINDOWS_SOURCE: &str = "windows-default";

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
        BASE_DIR_VARS.contains(&self.source.as_str()) || self.source == WINDOWS_SOURCE
    }

    /// The launch lock sits beside the socket.
    #[cfg(unix)]
    pub(crate) fn lock_path(&self) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(".lock");
        PathBuf::from(name)
    }

    /// The launch lock for a pipe: the user's temporary directory, named
    /// after the pipe so two pipes never share a lock.
    #[cfg(windows)]
    pub(crate) fn lock_path(&self) -> PathBuf {
        std::env::temp_dir().join(lock_name(&self.path.to_string_lossy()))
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
    if cfg!(windows) {
        return Ok(windows_default());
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

#[cfg(windows)]
fn windows_default() -> SocketPath {
    SocketPath {
        path: PathBuf::from(UMPV_PIPE),
        source: WINDOWS_SOURCE.to_owned(),
    }
}

/// Never called: `resolve_with` only takes this branch on Windows.
#[cfg(not(windows))]
fn windows_default() -> SocketPath {
    SocketPath {
        path: PathBuf::new(),
        source: WINDOWS_SOURCE.to_owned(),
    }
}

/// `rendezvous-<pipe name>.lock`, keeping only characters safe in a file
/// name: `\\.\pipe\umpv` gives `rendezvous-umpv.lock`.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "used on Windows; unit-tested everywhere")
)]
fn lock_name(pipe: &str) -> String {
    let name = pipe
        .trim_start_matches(r"\\.\pipe\")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>();
    format!("rendezvous-{name}.lock")
}

/// True for a path in the Windows named-pipe namespace: `\\.\pipe\name`
/// or `\\?\pipe\name`, either slash, any case.
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "used on Windows; unit-tested everywhere")
)]
fn is_pipe_path(path: &str) -> bool {
    let normalized = path.replace('/', "\\").to_ascii_lowercase();
    [r"\\.\pipe\", r"\\?\pipe\"]
        .iter()
        .any(|prefix| normalized.len() > prefix.len() && normalized.starts_with(prefix))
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
#[cfg(windows)]
pub(crate) fn inspect(sock: &SocketPath) -> Result<State, AppError> {
    // Only the pipe namespace is ever opened: a `--socket` naming a regular
    // file would otherwise be opened read-write and have IPC JSON written
    // into it. The Unix branch refuses non-sockets the same way (R-105).
    if !is_pipe_path(&sock.path.to_string_lossy()) {
        return Err(AppError::new(
            ErrorCode::PermissionDenied,
            format!("`{}` is not a named pipe", sock.display()),
            r"rendezvous --socket \\.\pipe\umpv player status",
        ));
    }
    // Opening the pipe to look would take an instance from mpv; only "no
    // such pipe" is certain. Busy or present both mean a server exists, and
    // the connect that follows decides.
    match fs::metadata(&sock.path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(State::Absent),
        _ => Ok(State::Ours),
    }
}

#[cfg(unix)]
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

/// The lock file sits in the per-user temporary directory on Windows, and a
/// pipe is not a file: there is nothing to check.
#[cfg(windows)]
#[expect(
    clippy::unnecessary_wraps,
    reason = "same signature as the Unix check_owner, which can fail"
)]
pub(crate) fn check_owner(_path: &Path, _meta: &fs::Metadata) -> Result<(), AppError> {
    Ok(())
}

/// Refuses a file not owned by the current user.
#[cfg(unix)]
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
    fn only_the_pipe_namespace_is_a_pipe() {
        assert!(is_pipe_path(r"\\.\pipe\umpv"));
        assert!(is_pipe_path(r"\\?\PIPE\x"));
        assert!(is_pipe_path("//./pipe/umpv"));
        assert!(!is_pipe_path(r"\\.\pipe\"));
        assert!(!is_pipe_path(r"C:\Users\me\notes.txt"));
        assert!(!is_pipe_path(r"\\server\share\pipe\x"));
    }

    #[test]
    fn lock_name_keeps_only_safe_characters() {
        assert_eq!(lock_name(r"\\.\pipe\umpv"), "rendezvous-umpv.lock");
        assert_eq!(
            lock_name(r"\\.\pipe\my pipe/x"),
            "rendezvous-my_pipe_x.lock"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_uses_umpvs_pipe_whatever_the_environment() {
        let sock = resolve_with(None, "--socket", env(&[("HOME", "/home/u")])).ok();
        assert_eq!(
            sock.as_ref().map(|s| s.path.clone()),
            Some(PathBuf::from(UMPV_PIPE))
        );
        assert!(sock.is_some_and(|s| s.shared_with_umpv()));
    }

    #[cfg(unix)]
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

    #[cfg(unix)]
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
        // Beside the socket on Unix; in the temporary directory on Windows.
        #[cfg(unix)]
        assert_eq!(
            sock.map(|s| s.lock_path()),
            Some(PathBuf::from("/x/s.lock"))
        );
        #[cfg(windows)]
        assert!(sock.is_some_and(|s| s.lock_path().starts_with(std::env::temp_dir())));
    }

    #[cfg(unix)]
    #[test]
    fn nothing_set_is_not_found() {
        let got = resolve_with(None, "--socket", env(&[]));
        assert_eq!(got.err().map(|e| e.code), Some(ErrorCode::NotFound));
    }
}
