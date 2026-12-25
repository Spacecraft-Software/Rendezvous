// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `queue add`, `queue list`, `player status` and `--version`.

use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::cli::Mode;
use crate::error::{AppError, ErrorCode, sanitize};
use crate::ipc::Client;
use crate::launch::{self, Outcome};
use crate::output::{MAINTAINER, Output, Severity, VERSION, WEBSITE};
use crate::socket::{self, SocketPath, State};
use crate::target::{self, Target};

/// Everything a command needs besides its own arguments.
#[derive(Debug)]
pub(crate) struct Ctx<'a> {
    pub(crate) out: &'a Output,
    pub(crate) sock: SocketPath,
    pub(crate) launch_timeout: Duration,
    pub(crate) dry_run: bool,
    pub(crate) yes: bool,
}

/// The `loadfile` sequence for a batch, as (target index, mpv flag) pairs.
///
/// `next` sends the targets last-to-first, each inserted right after the
/// current entry, so they end up in the order given; only the final insert
/// may start playback. `replace` replaces with the first and appends the rest.
fn loadfile_plan(mode: Mode, count: usize) -> Vec<(usize, &'static str)> {
    match mode {
        Mode::Append => (0..count).map(|i| (i, "append-play")).collect(),
        Mode::Replace => (0..count)
            .map(|i| (i, if i == 0 { "replace" } else { "append" }))
            .collect(),
        Mode::Next => (0..count)
            .rev()
            .map(|i| {
                (
                    i,
                    if i == 0 {
                        "insert-next-play"
                    } else {
                        "insert-next"
                    },
                )
            })
            .collect(),
    }
}

/// Validates the targets, applies `--strict`, and warns about missing ones.
/// Fails when nothing is left to queue.
fn select_targets(
    out: &Output,
    strict: bool,
    inputs: &[OsString],
) -> Result<Vec<Target>, AppError> {
    if inputs.is_empty() {
        return Err(AppError::new(
            ErrorCode::MissingArgument,
            "no target given",
            "rendezvous queue add -- <file-or-url>",
        ));
    }
    let targets = target::resolve_all(inputs)?;
    let missing: Vec<&Target> = targets.iter().filter(|t| !t.exists).collect();
    if strict && !missing.is_empty() {
        let names: Vec<&str> = missing.iter().map(|t| t.resolved.as_str()).collect();
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!(
                "{} of {} targets do not exist",
                missing.len(),
                targets.len()
            ),
            format!("ls -l -- '{}'", names.first().copied().unwrap_or_default()),
        )
        .with("missing", names));
    }
    let queued: Vec<&Target> = targets.iter().filter(|t| t.exists).collect();
    if queued.is_empty() {
        return Err(AppError::new(
            ErrorCode::NotFound,
            if targets.len() == 1 {
                format!("target `{}` does not exist", sanitize(&targets[0].resolved))
            } else {
                format!("none of the {} targets exist", targets.len())
            },
            format!("ls -l -- '{}'", targets[0].resolved),
        ));
    }
    for t in &missing {
        out.diag(
            Severity::Warn,
            "TARGET_MISSING",
            &format!("target `{}` does not exist; skipped", sanitize(&t.resolved)),
            None,
        );
    }
    Ok(targets)
}

/// `queue add` (and the bare shorthand).
pub(crate) fn queue_add(
    ctx: &Ctx<'_>,
    mode: Mode,
    strict: bool,
    inputs: &[OsString],
) -> Result<(), AppError> {
    let out = ctx.out;
    let targets = select_targets(out, strict, inputs)?;
    let resolved: Vec<String> = targets
        .iter()
        .filter(|t| t.exists)
        .map(|t| t.resolved.clone())
        .collect();

    if ctx.dry_run {
        let joined = launch::probe(&ctx.sock)?.is_some();
        let records = record_all(&targets, |t| {
            if t.exists {
                ("would_queue", None)
            } else {
                ("skipped", Some("not found".to_owned()))
            }
        });
        return out.data(
            summary(
                ctx,
                if joined { "would_join" } else { "would_launch" },
                mode,
                None,
                records,
            ),
            |_, _| Ok(()),
        );
    }

    let mut mode = mode;
    let outcome = if mode == Mode::Replace {
        match launch::probe(&ctx.sock)? {
            Some(client) => {
                confirm_replace(ctx)?;
                Outcome::Joined(client)
            }
            None => launch::join_or_launch(&ctx.sock, &resolved, ctx.launch_timeout)?,
        }
    } else {
        launch::join_or_launch(&ctx.sock, &resolved, ctx.launch_timeout)?
    };

    let (player, pid, failures) = match outcome {
        Outcome::Joined(client) => ("joined", None, send(client, mode, &resolved)?),
        Outcome::JoinedAfterWait(client) => {
            if mode == Mode::Replace {
                // A player appeared while we waited for the lock; its
                // playlist is another caller's, so never discard it.
                mode = Mode::Append;
                out.diag(
                    Severity::Warn,
                    "REPLACE_DOWNGRADED",
                    "a player started concurrently; appended instead of replacing its playlist",
                    Some("rendezvous queue list --json"),
                );
            }
            ("joined", None, send(client, mode, &resolved)?)
        }
        Outcome::Launched { pid, stale_removed } => {
            if stale_removed {
                out.diag(
                    Severity::Info,
                    "STALE_SOCKET_REMOVED",
                    &format!("removed stale socket `{}`", ctx.sock.display()),
                    None,
                );
            }
            ("launched", Some(pid), vec![None; resolved.len()])
        }
    };
    report(
        ctx,
        &targets,
        Report {
            player,
            mode,
            pid,
            failures,
        },
    )
}

/// The result of a join or launch, before it is turned into records.
#[derive(Debug)]
struct Report {
    player: &'static str,
    mode: Mode,
    pid: Option<u32>,
    /// One entry per queued target, in order: `Some(mpv error)` if rejected.
    failures: Vec<Option<String>>,
}

/// Builds the per-target records, emits the diagnostics and the payload.
fn report(ctx: &Ctx<'_>, targets: &[Target], result: Report) -> Result<(), AppError> {
    let out = ctx.out;
    let Report {
        player,
        mode,
        pid,
        failures,
    } = result;
    let mut failure_iter = failures.into_iter();
    let records = record_all(targets, |t| {
        if !t.exists {
            return ("skipped", Some("not found".to_owned()));
        }
        match failure_iter.next().flatten() {
            Some(err) => ("failed", Some(err)),
            None => ("queued", None),
        }
    });
    let done = records.iter().filter(|r| r["action"] == "queued").count();
    if done == 0 {
        return Err(AppError::new(
            ErrorCode::IpcFailed,
            "mpv rejected every target",
            "rendezvous queue list --json",
        )
        .with("targets", records));
    }
    let message = match pid {
        Some(pid) => format!(
            "launched mpv (pid {pid}) with {done} target{}",
            plural(done)
        ),
        None => format!(
            "queued {done} target{} into the running player",
            plural(done)
        ),
    };
    out.diag(Severity::Ok, "QUEUED", &message, None);
    for r in records.iter().filter(|r| r["action"] == "failed") {
        out.diag(
            Severity::Warn,
            "TARGET_REJECTED",
            &format!(
                "mpv rejected `{}`: {}",
                sanitize(r["resolved"].as_str().unwrap_or_default()),
                r["reason"].as_str().unwrap_or_default()
            ),
            None,
        );
    }
    out.data(summary(ctx, player, mode, pid, records), |_, _| Ok(()))
}

/// Sends the batch; returns one `Some(error)` per resolved target that mpv
/// rejected, in target order.
fn send(
    mut client: Client,
    mode: Mode,
    resolved: &[String],
) -> Result<Vec<Option<String>>, AppError> {
    let plan = loadfile_plan(mode, resolved.len());
    let commands: Vec<Value> = plan
        .iter()
        .map(|&(i, flag)| json!(["loadfile", resolved[i], flag]))
        .collect();
    let replies = client.call_many(&commands)?;
    let mut failures = vec![None; resolved.len()];
    for (&(i, _), reply) in plan.iter().zip(replies) {
        if !reply.ok() {
            failures[i] = Some(reply.error);
        }
    }
    Ok(failures)
}

fn record_all(
    targets: &[Target],
    mut decide: impl FnMut(&Target) -> (&'static str, Option<String>),
) -> Vec<Value> {
    targets
        .iter()
        .map(|t| {
            let (action, reason) = decide(t);
            t.record(action, reason.as_deref())
        })
        .collect()
}

fn summary(
    ctx: &Ctx<'_>,
    player: &str,
    mode: Mode,
    pid: Option<u32>,
    records: Vec<Value>,
) -> Value {
    let mut data = Map::new();
    data.insert("player".into(), player.into());
    data.insert(
        "socket".into(),
        ctx.sock.path.to_string_lossy().into_owned().into(),
    );
    data.insert("socket_source".into(), ctx.sock.source.clone().into());
    data.insert("mode".into(), mode.as_str().into());
    if let Some(pid) = pid {
        data.insert("pid".into(), pid.into());
    }
    data.insert("targets".into(), records.into());
    Value::Object(data)
}

const fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Asks before `--mode replace` discards a live playlist.
fn confirm_replace(ctx: &Ctx<'_>) -> Result<(), AppError> {
    confirm(
        ctx,
        "`--mode replace` discards the running player's playlist and needs confirmation",
        "discard the running player's playlist?",
        "playlist replacement declined",
        with_flag(&ctx.out.command, "--mode append"),
    )
}

/// Gets consent for a destructive action: `--yes`, or an interactive "y".
///
/// Without a terminal (agents, CI, pipes) and without `--yes`, fails with
/// `MISSING_ARGUMENT` and a hint that adds `--yes`; never prompts there.
pub(crate) fn confirm(
    ctx: &Ctx<'_>,
    needs: &str,
    question: &str,
    declined: &str,
    decline_hint: String,
) -> Result<(), AppError> {
    if ctx.yes {
        return Ok(());
    }
    if !ctx.out.interactive {
        return Err(AppError::new(
            ErrorCode::MissingArgument,
            needs,
            with_flag(&ctx.out.command, "--yes"),
        ));
    }
    let mut err = io::stderr().lock();
    let _shown = write!(err, "[WARN] {question} [y/N] ").and_then(|()| err.flush());
    drop(err);
    let mut answer = String::new();
    let _read = io::stdin().lock().read_line(&mut answer);
    if matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        Ok(())
    } else {
        Err(AppError::new(
            ErrorCode::MissingArgument,
            declined,
            decline_hint,
        ))
    }
}

/// Inserts `flag` before a literal `--` in a command line, or appends it.
fn with_flag(command: &str, flag: &str) -> String {
    let flag = if flag == "--mode append" {
        // Swap rather than add a second --mode.
        return command
            .replace("--mode replace", "--mode append")
            .replace("--mode=replace", "--mode=append");
    } else {
        flag
    };
    match command.find(" -- ") {
        Some(at) => format!("{} {flag}{}", &command[..at], &command[at..]),
        None => format!("{command} {flag}"),
    }
}

/// The playlist as `queue list` records: index, target, title, current,
/// playing and mpv's entry id.
pub(crate) fn playlist_records(client: &mut Client) -> Result<Vec<Value>, AppError> {
    let playlist = client
        .property("playlist")?
        .unwrap_or(Value::Array(Vec::new()));
    let records: Vec<Value> = playlist
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut r = Map::new();
            r.insert("index".into(), index.into());
            r.insert(
                "target".into(),
                entry.get("filename").cloned().unwrap_or(Value::Null),
            );
            if let Some(title) = entry.get("title").filter(|t| !t.is_null()) {
                r.insert("title".into(), title.clone());
            }
            r.insert(
                "current".into(),
                entry
                    .get("current")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    .into(),
            );
            r.insert(
                "playing".into(),
                entry
                    .get("playing")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    .into(),
            );
            if let Some(id) = entry.get("id").filter(|v| v.is_u64()) {
                r.insert("id".into(), id.clone());
            }
            Value::Object(r)
        })
        .collect();
    Ok(records)
}

/// `queue list`.
pub(crate) fn queue_list(ctx: &Ctx<'_>) -> Result<(), AppError> {
    let mut client = launch::probe(&ctx.sock)?.ok_or_else(|| not_running(&ctx.sock))?;
    let records = playlist_records(&mut client)?;
    let print0 = ctx.out.print0;
    ctx.out.data(Value::Array(records), move |data, w| {
        for r in data.as_array().map(Vec::as_slice).unwrap_or_default() {
            let target = r.get("target").and_then(Value::as_str).unwrap_or_default();
            if print0 {
                write!(w, "{target}\0")?;
                continue;
            }
            let mut fields = Vec::new();
            if let Some(i) = r.get("index") {
                fields.push(i.to_string());
            }
            if let Some(c) = r.get("current").and_then(Value::as_bool) {
                fields.push(if c { "*" } else { "-" }.to_owned());
            }
            if r.get("target").is_some() {
                fields.push(sanitize(target));
            }
            if let Some(title) = r.get("title").and_then(Value::as_str) {
                fields.push(sanitize(title));
            }
            writeln!(w, "{}", fields.join("\t"))?;
        }
        Ok(())
    })
}

/// `player status`.
pub(crate) fn player_status(ctx: &Ctx<'_>) -> Result<(), AppError> {
    let state = socket::inspect(&ctx.sock)?;
    let client = if state == State::Ours {
        launch::probe(&ctx.sock)?
    } else {
        None
    };
    let mut data = Map::new();
    data.insert("running".into(), client.is_some().into());
    data.insert(
        "socket".into(),
        ctx.sock.path.to_string_lossy().into_owned().into(),
    );
    data.insert("socket_source".into(), ctx.sock.source.clone().into());
    data.insert(
        "shared_with_umpv".into(),
        ctx.sock.shared_with_umpv().into(),
    );
    data.insert(
        "socket_state".into(),
        match (state, client.is_some()) {
            (State::Absent, _) => "absent",
            (State::Ours, true) => "listening",
            (State::Ours, false) => "stale",
        }
        .into(),
    );
    if let Some(mut client) = client {
        for (key, property) in [
            ("pid", "pid"),
            ("mpv_version", "mpv-version"),
            ("playlist_count", "playlist-count"),
            ("current", "path"),
        ] {
            if let Some(v) = client.property(property)?.filter(|v| !v.is_null()) {
                data.insert(key.into(), v);
            }
        }
    }
    ctx.out.data(Value::Object(data), |data, w| {
        for (k, v) in data.as_object().into_iter().flatten() {
            let text = v.as_str().map_or_else(|| v.to_string(), sanitize);
            writeln!(w, "{k}: {text}")?;
        }
        Ok(())
    })
}

pub(crate) fn not_running(sock: &SocketPath) -> AppError {
    AppError::new(
        ErrorCode::NotFound,
        format!("no player is listening on `{}`", sock.display()),
        "rendezvous queue add -- <file-or-url>",
    )
}

/// `--version`.
pub(crate) fn version(out: &Output) -> Result<(), AppError> {
    let data = json!({
        "name": "rendezvous",
        "version": VERSION,
        "license": "GPL-3.0-or-later",
        "maintainer": MAINTAINER,
        "website": WEBSITE,
    });
    out.data(data, |_, w| {
        writeln!(w, "rendezvous {VERSION}")?;
        writeln!(w, "Maintained by {MAINTAINER}")?;
        writeln!(w, "{WEBSITE}")?;
        writeln!(w, "License: GPL-3.0-or-later")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_mode_keeps_given_order() {
        assert_eq!(
            loadfile_plan(Mode::Next, 3),
            vec![
                (2, "insert-next"),
                (1, "insert-next"),
                (0, "insert-next-play")
            ]
        );
    }

    #[test]
    fn replace_then_append() {
        assert_eq!(
            loadfile_plan(Mode::Replace, 2),
            vec![(0, "replace"), (1, "append")]
        );
        assert_eq!(
            loadfile_plan(Mode::Append, 2),
            vec![(0, "append-play"), (1, "append-play")]
        );
    }

    #[test]
    fn yes_goes_before_double_dash() {
        assert_eq!(
            with_flag("rendezvous queue add --mode replace -- a.mkv", "--yes"),
            "rendezvous queue add --mode replace --yes -- a.mkv"
        );
        assert_eq!(
            with_flag("rendezvous queue list", "--yes"),
            "rendezvous queue list --yes"
        );
        assert_eq!(
            with_flag("rendezvous queue add --mode replace -- a", "--mode append"),
            "rendezvous queue add --mode append -- a"
        );
    }
}
