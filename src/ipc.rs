// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A minimal mpv JSON IPC client.
//!
//! Requests are pipelined: every command of a batch is written before any
//! reply is read, and replies are matched back by `request_id`. Event lines,
//! which mpv broadcasts to every client, are skipped. This is the whole of
//! Rendezvous' concurrency story — one short exchange on one socket gains
//! nothing from threads (Standard §3.2 trade-off, recorded in AGENTS.md).

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::error::{AppError, ErrorCode};

/// How long to wait for mpv to answer a batch. mpv answers `loadfile` and
/// property reads from its main loop in well under a millisecond; three
/// seconds only trips when the player is wedged (e.g. a blocking script),
/// and a lower value would misreport a busy-but-healthy player.
const REPLY_TIMEOUT: Duration = Duration::from_secs(3);

/// Upper bound on one reply line. A playlist of tens of thousands of
/// entries stays well below this; the bound only stops a misbehaving peer
/// from growing our memory without limit.
const MAX_REPLY_BYTES: u64 = 64 * 1024 * 1024;

/// Why a connection attempt failed.
#[derive(Debug)]
pub(crate) enum ConnectError {
    /// No socket file.
    Absent,
    /// A socket file with nobody listening (stale).
    Refused,
    Other(io::Error),
}

/// One reply from mpv.
#[derive(Debug, Clone)]
pub(crate) struct Reply {
    /// mpv's `error` field: `"success"` or an error string.
    pub(crate) error: String,
    pub(crate) data: Value,
}

impl Reply {
    pub(crate) fn ok(&self) -> bool {
        self.error == "success"
    }
}

/// A connected client.
#[derive(Debug)]
pub(crate) struct Client {
    writer: UnixStream,
    reader: BufReader<UnixStream>,
    next_id: u64,
}

/// Connects to the mpv socket at `path`.
pub(crate) fn connect(path: &Path) -> Result<Client, ConnectError> {
    let stream = match UnixStream::connect(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ConnectError::Absent),
        Err(e) if e.kind() == io::ErrorKind::ConnectionRefused => {
            return Err(ConnectError::Refused);
        }
        Err(e) => return Err(ConnectError::Other(e)),
    };
    let setup = || -> io::Result<Client> {
        stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
        stream.set_write_timeout(Some(REPLY_TIMEOUT))?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Client {
            writer: stream,
            reader,
            next_id: 1,
        })
    };
    setup().map_err(ConnectError::Other)
}

impl Client {
    /// Sends one command and waits for its reply.
    pub(crate) fn call(&mut self, command: Value) -> Result<Reply, AppError> {
        let mut replies = self.call_many(&[command])?;
        replies
            .pop()
            .ok_or_else(|| ipc_error("mpv returned no reply"))
    }

    /// Sends every command, then collects one reply per command, in order.
    pub(crate) fn call_many(&mut self, commands: &[Value]) -> Result<Vec<Reply>, AppError> {
        let first = self.next_id;
        let count =
            u64::try_from(commands.len()).map_err(|_overflow| ipc_error("batch too large"))?;
        self.next_id += count;

        let mut wire = String::new();
        for (id, command) in (first..).zip(commands) {
            wire.push_str(&json!({ "command": command, "request_id": id }).to_string());
            wire.push('\n');
        }
        self.writer
            .write_all(wire.as_bytes())
            .and_then(|()| self.writer.flush())
            .map_err(|e| io_error("could not send to mpv", &e))?;

        let mut replies: Vec<Option<Reply>> = vec![None; commands.len()];
        let mut missing = commands.len();
        let mut line = String::new();
        while missing > 0 {
            line.clear();
            let read = (&mut self.reader)
                .take(MAX_REPLY_BYTES)
                .read_line(&mut line)
                .map_err(|e| io_error("could not read from mpv", &e))?;
            if read == 0 {
                return Err(ipc_error("mpv closed the connection before answering"));
            }
            let value: Value = serde_json::from_str(&line)
                .map_err(|e| ipc_error(&format!("mpv sent a malformed reply: {e}")))?;
            if value.get("event").is_some() {
                continue;
            }
            let Some(id) = value.get("request_id").and_then(Value::as_u64) else {
                continue;
            };
            let Some(slot) = id
                .checked_sub(first)
                .and_then(|i| usize::try_from(i).ok())
                .and_then(|i| replies.get_mut(i))
            else {
                continue;
            };
            if slot.is_none() {
                missing -= 1;
            }
            *slot = Some(Reply {
                error: value
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("success")
                    .to_owned(),
                data: value.get("data").cloned().unwrap_or(Value::Null),
            });
        }
        Ok(replies.into_iter().flatten().collect())
    }

    /// Reads one property; `None` when mpv reports it unavailable.
    pub(crate) fn property(&mut self, name: &str) -> Result<Option<Value>, AppError> {
        let reply = self.call(json!(["get_property", name]))?;
        Ok(reply.ok().then_some(reply.data))
    }
}

fn ipc_error(message: &str) -> AppError {
    AppError::new(
        ErrorCode::IpcFailed,
        message,
        "rendezvous player status --json",
    )
}

fn io_error(context: &str, e: &io::Error) -> AppError {
    if matches!(
        e.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    ) {
        AppError::new(
            ErrorCode::Timeout,
            format!(
                "{context}: mpv did not answer within {}s",
                REPLY_TIMEOUT.as_secs()
            ),
            "rendezvous player status --json",
        )
    } else {
        ipc_error(&format!("{context}: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rendezvous-ipc-{}-{name}", std::process::id()));
        let _fresh = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("sock")
    }

    #[test]
    fn replies_are_matched_by_id_and_events_skipped() {
        let path = scratch("match");
        let listener = UnixListener::bind(&path).ok();
        let server = std::thread::spawn(move || {
            let Some(listener) = listener else { return };
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            let mut second = String::new();
            reader.read_line(&mut first).unwrap();
            reader.read_line(&mut second).unwrap();
            let mut w = stream;
            // Out of order, with an event in between.
            writeln!(w, r#"{{"event":"start-file"}}"#).unwrap();
            writeln!(w, r#"{{"request_id":2,"error":"success","data":"b"}}"#).unwrap();
            writeln!(w, r#"{{"request_id":1,"error":"property unavailable"}}"#).unwrap();
        });
        let mut client = connect(&path).ok();
        let replies = client
            .as_mut()
            .map(|c| c.call_many(&[json!(["get_property", "a"]), json!(["get_property", "b"])]));
        server.join().unwrap();
        let replies = replies.and_then(Result::ok).unwrap_or_default();
        assert_eq!(replies.len(), 2);
        assert!(!replies[0].ok());
        assert_eq!(replies[1].data, json!("b"));
    }

    #[test]
    fn stale_socket_is_refused_and_missing_is_absent() {
        let path = scratch("stale");
        drop(UnixListener::bind(&path));
        assert!(matches!(connect(&path), Err(ConnectError::Refused)));
        let _gone = std::fs::remove_file(&path);
        assert!(matches!(connect(&path), Err(ConnectError::Absent)));
    }
}
