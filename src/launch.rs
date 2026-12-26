// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Join-or-launch: connect to the running player, or start one under a lock.

use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{AppError, ErrorCode};
use crate::ipc::{self, Client, ConnectError};
use crate::socket::{self, SocketPath, State};

/// How often to retry the lock and the new player's socket. 10 ms keeps a
/// launch responsive (mpv usually opens its socket within 50–150 ms) while
/// costing at most a few hundred wake-ups over a five-second timeout.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Windows `CREATE_NEW_PROCESS_GROUP`: a Ctrl-C in the launching console
/// does not reach the player, as `process_group(0)` does on Unix.
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// mpv's own profile for "started from a GUI": forces a window, quits when
/// the playlist ends (`idle=once`), and keeps the terminal out of it. umpv
/// starts mpv with the same profile, so the player looks the same whoever
/// launched it (PRD §2).
const PSEUDO_GUI_PROFILE: &str = "--profile=builtin-pseudo-gui";

/// What happened.
#[derive(Debug)]
pub(crate) enum Outcome {
    /// A player was already listening; the caller queues over `Client`.
    Joined(Client),
    /// Another caller launched a player while we waited for the lock.
    JoinedAfterWait(Client),
    /// We started mpv with the targets on its command line.
    Launched { pid: u32, stale_removed: bool },
}

/// Connects to an existing player without taking the lock.
///
/// `Ok(None)` means nobody is listening (absent or stale socket).
pub(crate) fn probe(sock: &SocketPath) -> Result<Option<Client>, AppError> {
    match socket::inspect(sock)? {
        State::Absent => Ok(None),
        State::Ours => match ipc::connect(&sock.path) {
            Ok(client) => Ok(Some(client)),
            Err(ConnectError::Absent | ConnectError::Refused) => Ok(None),
            Err(ConnectError::Other(e)) => Err(connect_failed(sock, &e)),
        },
    }
}

/// Joins the running player, or launches mpv with `targets` (already
/// resolved) under the launch lock. `timeout` bounds both the lock wait and
/// the new player's start-up.
pub(crate) fn join_or_launch(
    sock: &SocketPath,
    targets: &[String],
    timeout: Duration,
) -> Result<Outcome, AppError> {
    if let Some(client) = probe(sock)? {
        return Ok(Outcome::Joined(client));
    }
    let deadline = Instant::now() + timeout;
    let _lock = acquire_lock(sock, deadline)?;

    // Someone may have launched while we waited.
    let mut stale_removed = false;
    if socket::inspect(sock)? == State::Ours {
        match ipc::connect(&sock.path) {
            Ok(client) => return Ok(Outcome::JoinedAfterWait(client)),
            Err(ConnectError::Refused) => {
                // Stale: a socket we own with nobody listening. inspect()
                // re-checked type and owner under the lock just above.
                std::fs::remove_file(&sock.path).map_err(|e| {
                    AppError::new(
                        ErrorCode::PermissionDenied,
                        format!("cannot remove stale socket `{}`: {e}", sock.display()),
                        format!("ls -l '{}'", sock.path.to_string_lossy()),
                    )
                })?;
                stale_removed = true;
            }
            Err(ConnectError::Absent) => {}
            Err(ConnectError::Other(e)) => return Err(connect_failed(sock, &e)),
        }
    }

    let pid = spawn_mpv(sock, targets, deadline)?;
    Ok(Outcome::Launched { pid, stale_removed })
    // The lock drops here, after the new socket accepts connections, so a
    // caller that waited on it joins this player instead of starting another.
}

/// Takes the exclusive launch lock, polling until `deadline`.
fn acquire_lock(sock: &SocketPath, deadline: Instant) -> Result<File, AppError> {
    let path = sock.lock_path();
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        let nofollow = i32::try_from(rustix::fs::OFlags::NOFOLLOW.bits()).unwrap_or(0);
        options.mode(0o600).custom_flags(nofollow)
    };
    let file = options.open(&path).map_err(|e| {
        AppError::new(
            ErrorCode::PermissionDenied,
            format!(
                "cannot open launch lock `{}`: {e}",
                crate::error::sanitize(&path.to_string_lossy())
            ),
            format!("ls -l '{}'", path.to_string_lossy()),
        )
    })?;
    let meta = file.metadata().map_err(|e| {
        AppError::new(
            ErrorCode::InternalError,
            format!("cannot stat launch lock: {e}"),
            "rendezvous player status --json",
        )
    })?;
    socket::check_owner(&path, &meta)?;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                thread::sleep(POLL_INTERVAL);
            }
            Err(TryLockError::WouldBlock) => {
                return Err(AppError::new(
                    ErrorCode::Conflict,
                    "another rendezvous held the launch lock past the launch timeout",
                    "rendezvous player status --json",
                ));
            }
            Err(TryLockError::Error(e)) => {
                return Err(AppError::new(
                    ErrorCode::InternalError,
                    format!(
                        "cannot lock `{}`: {e}",
                        crate::error::sanitize(&path.to_string_lossy())
                    ),
                    "rendezvous player status --json",
                ));
            }
        }
    }
}

/// The mpv program and its leading options, from `MPV` (umpv semantics) or
/// plain `mpv`.
fn mpv_command() -> Result<(OsString, Vec<String>), AppError> {
    match std::env::var("MPV") {
        Ok(spec) if !spec.trim().is_empty() => {
            let invalid = |detail: String| {
                AppError::new(
                    ErrorCode::InvalidArgument,
                    format!("`MPV` is not valid shell words: {detail}"),
                    "MPV=mpv rendezvous queue add -- <target>",
                )
            };
            let mut words = shell_words::split(&spec)
                .map_err(|e| invalid(e.to_string()))?
                .into_iter();
            let program = words
                .next()
                .ok_or_else(|| invalid("no program".to_owned()))?;
            Ok((OsString::from(program), words.collect()))
        }
        Ok(_) | Err(std::env::VarError::NotPresent) => Ok((OsString::from("mpv"), Vec::new())),
        Err(std::env::VarError::NotUnicode(_)) => Err(AppError::new(
            ErrorCode::InvalidArgument,
            "`MPV` is not valid UTF-8",
            "MPV=mpv rendezvous queue add -- <target>",
        )),
    }
}

/// Starts mpv detached, then waits until its socket accepts a connection.
fn spawn_mpv(sock: &SocketPath, targets: &[String], deadline: Instant) -> Result<u32, AppError> {
    let (program, leading) = mpv_command()?;
    let mut ipc_flag = OsString::from("--input-ipc-server=");
    ipc_flag.push(sock.path.as_os_str());

    let mut command = Command::new(&program);
    command
        .args(&leading)
        .arg(PSEUDO_GUI_PROFILE)
        .arg(ipc_flag)
        // Targets follow `--`, so one starting with `-` is never an option.
        .arg("--")
        .args(targets)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Own process group: a Ctrl-C in the launching terminal does not reach
    // the player. No `unsafe` pre_exec/setsid is needed for that.
    #[cfg(unix)]
    command.process_group(0);
    // Windows: inherit no handles. CreateProcess otherwise passes the player
    // every inheritable handle we hold, our own stdout and stderr included,
    // so whoever reads our output through a pipe (a script, the tests'
    // `Command::output`) would wait until the player exits. The player's
    // stdio is null anyway. `inherit_handles` is stable since Rust 1.101,
    // which Windows builds need (Linux keeps the crate's 1.89).
    #[cfg(windows)]
    #[expect(
        clippy::incompatible_msrv,
        reason = "Windows-only call; Windows builds need Rust 1.101 (README)"
    )]
    command
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .inherit_handles(false);

    let program_text = program.to_string_lossy().into_owned();
    let mut child = command.spawn().map_err(|e| {
        let detail = if e.kind() == io::ErrorKind::NotFound {
            "not found"
        } else {
            "not executable"
        };
        AppError::new(
            ErrorCode::DependencyMissing,
            format!(
                "mpv program `{}` is {detail}: {e}",
                crate::error::sanitize(&program_text)
            ),
            "MPV=/path/to/mpv rendezvous queue add -- <target>",
        )
    })?;
    let pid = child.id();

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Err(AppError::new(
                    ErrorCode::LaunchFailed,
                    format!("mpv exited ({status}) before its socket was ready"),
                    format!("{program_text} {PSEUDO_GUI_PROFILE} -- <target>"),
                )
                .with("pid", pid));
            }
            Ok(None) => {}
            Err(e) => {
                return Err(AppError::new(
                    ErrorCode::LaunchFailed,
                    format!("cannot watch mpv (pid {pid}): {e}"),
                    "rendezvous player status --json",
                ));
            }
        }
        match ipc::connect(&sock.path) {
            Ok(mut ready) => {
                wait_until_started(&mut ready, deadline);
                return Ok(pid);
            }
            Err(ConnectError::Absent | ConnectError::Refused) => {}
            Err(ConnectError::Other(e)) => return Err(connect_failed(sock, &e)),
        }
        if Instant::now() >= deadline {
            return Err(AppError::new(
                ErrorCode::LaunchFailed,
                format!(
                    "mpv (pid {pid}) did not open `{}` before the launch timeout",
                    sock.display()
                ),
                "rendezvous --launch-timeout PT15S queue add -- <target>",
            )
            .with("pid", pid));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// Waits, best effort, until the new player has started its first entry or
/// gone idle.
///
/// mpv opens its socket before it starts the playlist it was launched with.
/// A caller that joins in that window and sends `append-play` finds nothing
/// playing, so mpv starts *that* file and skips the launch targets. Holding
/// the lock until playback starts closes the window. If all launch targets
/// fail, mpv goes idle, which also ends the wait. Errors and the deadline end
/// it too: the player is up either way, so this never fails the launch.
fn wait_until_started(client: &mut Client, deadline: Instant) {
    loop {
        let playing = client.property("playlist-playing-pos");
        let idle = client.property("idle-active");
        match (playing, idle) {
            (Ok(Some(pos)), _) if pos.as_i64().is_some_and(|p| p >= 0) => return,
            (_, Ok(Some(idle))) if idle.as_bool() == Some(true) => return,
            (Err(_), _) | (_, Err(_)) => return,
            _ => {}
        }
        if Instant::now() >= deadline {
            return;
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn connect_failed(sock: &SocketPath, e: &io::Error) -> AppError {
    AppError::new(
        ErrorCode::IpcFailed,
        format!("cannot connect to `{}`: {e}", sock.display()),
        format!("ls -l '{}'", sock.path.to_string_lossy()),
    )
}
