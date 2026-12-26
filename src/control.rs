// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The destructive commands: `queue remove`, `queue clear` and `player quit`.
//!
//! Each one reads the player's state, reports it under `--dry-run`, asks for
//! consent (`--yes`, or "y" on a terminal), then acts and reports what
//! actually happened. Nothing here launches a player.

use std::io::Write;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};

use crate::commands::{Ctx, confirm, not_running, playlist_records};
use crate::error::{AppError, ErrorCode, sanitize};
use crate::ipc::Client;
use crate::launch::{self, Outcome};
use crate::output::Severity;

/// How often `player quit` checks whether the socket has gone.
const QUIT_POLL: Duration = Duration::from_millis(20);

/// "1 entry", "3 entries".
fn entries_word(n: usize) -> String {
    format!("{n} entr{}", if n == 1 { "y" } else { "ies" })
}

/// The `socket` and `socket_source` fields every result carries.
fn base(ctx: &Ctx<'_>) -> Map<String, Value> {
    let mut data = Map::new();
    data.insert(
        "socket".into(),
        ctx.sock.path.to_string_lossy().into_owned().into(),
    );
    data.insert("socket_source".into(), ctx.sock.source.clone().into());
    data
}

fn connect(ctx: &Ctx<'_>) -> Result<Client, AppError> {
    launch::probe(&ctx.sock)?.ok_or_else(|| not_running(&ctx.sock))
}

/// A playlist record with an `action` (and optional `reason`) added.
fn marked(record: &Value, action: &str, reason: Option<&str>) -> Value {
    let mut r = record.as_object().cloned().unwrap_or_default();
    r.insert("action".into(), action.into());
    if let Some(reason) = reason {
        r.insert("reason".into(), reason.into());
    }
    Value::Object(r)
}

fn id_of(record: &Value) -> Option<u64> {
    record.get("id").and_then(Value::as_u64)
}

/// Human rendering shared by `queue remove` and `queue clear`: one line per
/// entry, `action<TAB>index<TAB>target`.
fn render_entries(data: &Value, w: &mut dyn Write) -> std::io::Result<()> {
    let entries = data
        .get("entries")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for e in entries {
        let field = |k: &str| {
            e.get(k)
                .map(|v| v.as_str().map_or_else(|| v.to_string(), sanitize))
        };
        let line: Vec<String> = ["action", "index", "target", "reason"]
            .iter()
            .filter_map(|k| field(k))
            .collect();
        writeln!(w, "{}", line.join("\t"))?;
    }
    Ok(())
}

/// `queue remove <index>…`.
pub(crate) fn queue_remove(ctx: &Ctx<'_>, indices: &[usize]) -> Result<(), AppError> {
    let mut client = connect(ctx)?;
    let before = playlist_records(&mut client)?;
    let mut wanted: Vec<usize> = indices.to_vec();
    wanted.sort_unstable();
    wanted.dedup();
    if let Some(&bad) = wanted.iter().find(|&&i| i >= before.len()) {
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!(
                "no playlist entry at index {bad}; the playlist has {}",
                entries_word(before.len())
            ),
            "rendezvous queue list --json",
        )
        .with("playlist_count", before.len()));
    }
    let selected: Vec<&Value> = wanted.iter().map(|&i| &before[i]).collect();

    if ctx.dry_run {
        let mut data = base(ctx);
        data.insert("action".into(), "would_remove".into());
        data.insert("removed".into(), 0.into());
        data.insert(
            "entries".into(),
            selected
                .iter()
                .map(|r| marked(r, "would_remove", None))
                .collect::<Vec<_>>()
                .into(),
        );
        return ctx.out.data(Value::Object(data), render_entries);
    }

    let n = selected.len();
    confirm(
        ctx,
        "`queue remove` deletes playlist entries and needs confirmation",
        &format!("remove {} from the playlist?", entries_word(n)),
        "removal declined",
        "rendezvous queue list".to_owned(),
    )?;

    // The playlist may have changed while we asked: find each chosen entry
    // again by mpv's stable id, and skip any that are gone.
    let now = playlist_records(&mut client)?;
    let mut plan: Vec<(usize, &Value)> = Vec::new();
    let mut entries: Vec<Value> = Vec::new();
    for record in &selected {
        let found = match id_of(record) {
            Some(id) => now.iter().position(|r| id_of(r) == Some(id)),
            // No ids (should not happen on mpv ≥ 0.38): trust the index.
            None => record
                .get("index")
                .and_then(Value::as_u64)
                .and_then(|i| usize::try_from(i).ok())
                .filter(|&i| i < now.len()),
        };
        match found {
            Some(at) => plan.push((at, record)),
            None => entries.push(marked(record, "skipped", Some("no longer in the playlist"))),
        }
    }
    // Highest index first, so earlier removals do not shift later ones.
    plan.sort_unstable_by_key(|&(at, _)| std::cmp::Reverse(at));
    let commands: Vec<Value> = plan
        .iter()
        .map(|&(at, _)| json!(["playlist-remove", at]))
        .collect();
    let replies = client.call_many(&commands)?;
    for (&(at, record), reply) in plan.iter().zip(replies) {
        let mut r = marked(record, if reply.ok() { "removed" } else { "failed" }, None);
        if let Some(obj) = r.as_object_mut() {
            obj.insert("index".into(), at.into());
            if !reply.ok() {
                obj.insert("reason".into(), reply.error.into());
            }
        }
        entries.push(r);
    }
    entries.sort_by_key(|e| e.get("index").and_then(Value::as_u64).unwrap_or(u64::MAX));
    finish(ctx, "removed", entries)
}

/// `queue clear`: mpv's `playlist-clear`, which keeps the entry playing.
pub(crate) fn queue_clear(ctx: &Ctx<'_>) -> Result<(), AppError> {
    let mut client = connect(ctx)?;
    let before = playlist_records(&mut client)?;
    let is_current = |r: &Value| r.get("current").and_then(Value::as_bool).unwrap_or(false);
    let doomed: Vec<&Value> = before.iter().filter(|r| !is_current(r)).collect();
    let current = |list: &[Value]| list.iter().find(|r| is_current(r)).cloned();

    let respond = |action: &str, entries: Vec<Value>, removed: usize, kept: Option<Value>| {
        let mut data = base(ctx);
        data.insert("action".into(), action.into());
        data.insert("removed".into(), removed.into());
        data.insert("kept".into(), kept.unwrap_or(Value::Null));
        data.insert("entries".into(), entries.into());
        ctx.out.data(Value::Object(data), render_entries)
    };

    if ctx.dry_run || doomed.is_empty() {
        let action = if doomed.is_empty() {
            "nothing_to_clear"
        } else {
            "would_clear"
        };
        let entries = doomed
            .iter()
            .map(|r| marked(r, "would_remove", None))
            .collect();
        return respond(action, entries, 0, current(&before));
    }

    let n = doomed.len();
    confirm(
        ctx,
        "`queue clear` deletes playlist entries and needs confirmation",
        &format!(
            "remove {} from the playlist (the playing entry stays)?",
            entries_word(n)
        ),
        "clear declined",
        "rendezvous queue list".to_owned(),
    )?;
    let reply = client.call(json!(["playlist-clear"]))?;
    if !reply.ok() {
        return Err(AppError::new(
            ErrorCode::IpcFailed,
            format!(
                "mpv refused to clear the playlist: {}",
                sanitize(&reply.error)
            ),
            "rendezvous queue list --json",
        ));
    }
    // Report against what is actually left, not against the earlier read:
    // playback may have moved on during the prompt, and mpv keeps whatever
    // entry is playing at the moment of the clear.
    let after = playlist_records(&mut client)?;
    let survivors: Vec<u64> = after.iter().filter_map(id_of).collect();
    let entries: Vec<Value> = before
        .iter()
        .filter(|r| !survivors.contains(&id_of(r).unwrap_or(u64::MAX)))
        .map(|r| marked(r, "removed", None))
        .collect();
    let removed = entries.len();
    ctx.out.diag(
        Severity::Ok,
        "CLEARED",
        &format!("removed {} from the playlist", entries_word(removed)),
        None,
    );
    respond("cleared", entries, removed, current(&after))
}

/// Emits the `queue remove` result and its diagnostics.
fn finish(ctx: &Ctx<'_>, verb: &str, entries: Vec<Value>) -> Result<(), AppError> {
    let count = |action: &str| entries.iter().filter(|e| e["action"] == action).count();
    let (removed, failed) = (count(verb), count("failed"));
    if removed == 0 && failed > 0 {
        return Err(AppError::new(
            ErrorCode::IpcFailed,
            "mpv refused every removal",
            "rendezvous queue list --json",
        )
        .with("entries", entries));
    }
    ctx.out.diag(
        Severity::Ok,
        "REMOVED",
        &format!("removed {} from the playlist", entries_word(removed)),
        None,
    );
    for e in entries.iter().filter(|e| e["action"] != verb) {
        ctx.out.diag(
            Severity::Warn,
            "ENTRY_NOT_REMOVED",
            &format!(
                "`{}` was not removed: {}",
                sanitize(e["target"].as_str().unwrap_or_default()),
                e["reason"].as_str().unwrap_or_default()
            ),
            None,
        );
    }
    let mut data = base(ctx);
    data.insert("action".into(), verb.into());
    data.insert("removed".into(), removed.into());
    data.insert("entries".into(), entries.into());
    ctx.out.data(Value::Object(data), render_entries)
}

/// `player quit`. Quitting when no player runs succeeds and says so.
/// `player start`: an empty player if none is listening, else nothing.
/// What umpv does when called without files.
pub(crate) fn player_start(ctx: &Ctx<'_>) -> Result<(), AppError> {
    let mut data = base(ctx);
    let render = |data: &Value, w: &mut dyn Write| -> std::io::Result<()> {
        for (k, v) in data.as_object().into_iter().flatten() {
            let text = v.as_str().map_or_else(|| v.to_string(), sanitize);
            writeln!(w, "{k}: {text}")?;
        }
        Ok(())
    };
    if ctx.dry_run {
        let running = launch::probe(&ctx.sock)?.is_some();
        data.insert(
            "action".into(),
            if running {
                "already_running"
            } else {
                "would_start"
            }
            .into(),
        );
        return ctx.out.data(Value::Object(data), render);
    }
    let action = match launch::join_or_launch(&ctx.sock, &[], ctx.launch_timeout)? {
        Outcome::Joined(_) | Outcome::JoinedAfterWait(_) => "already_running",
        Outcome::Launched { pid, stale_removed } => {
            data.insert("pid".into(), pid.into());
            data.insert("stale_removed".into(), stale_removed.into());
            "started"
        }
    };
    data.insert("action".into(), action.into());
    ctx.out.data(Value::Object(data), render)
}

pub(crate) fn player_quit(ctx: &Ctx<'_>) -> Result<(), AppError> {
    let mut data = base(ctx);
    let render = |data: &Value, w: &mut dyn Write| -> std::io::Result<()> {
        for (k, v) in data.as_object().into_iter().flatten() {
            let text = v.as_str().map_or_else(|| v.to_string(), sanitize);
            writeln!(w, "{k}: {text}")?;
        }
        Ok(())
    };
    let Some(mut client) = launch::probe(&ctx.sock)? else {
        data.insert("action".into(), "not_running".into());
        ctx.out.diag(
            Severity::Info,
            "NOT_RUNNING",
            &format!("no player is listening on `{}`", ctx.sock.display()),
            None,
        );
        return ctx.out.data(Value::Object(data), render);
    };
    let pid = client.property("pid")?.filter(Value::is_u64);
    let count = client
        .property("playlist-count")?
        .and_then(|v| v.as_u64())
        .and_then(|v| usize::try_from(v).ok())
        .unwrap_or(0);
    if let Some(pid) = &pid {
        data.insert("pid".into(), pid.clone());
    }
    data.insert("playlist_count".into(), count.into());

    if ctx.dry_run {
        data.insert("action".into(), "would_quit".into());
        return ctx.out.data(Value::Object(data), render);
    }

    confirm(
        ctx,
        "`player quit` stops the running player and needs confirmation",
        &format!(
            "quit the running player and drop its playlist ({})?",
            entries_word(count)
        ),
        "quit declined",
        "rendezvous player status".to_owned(),
    )?;
    // mpv may close the connection before its reply arrives; whether it
    // quit is judged by the socket going away, not by the reply.
    let _reply = client.call(json!(["quit"]));
    drop(client);
    let deadline = Instant::now() + ctx.launch_timeout;
    while launch::probe(&ctx.sock)?.is_some() {
        if Instant::now() >= deadline {
            return Err(AppError::new(
                ErrorCode::Timeout,
                format!(
                    "the player was asked to quit but still answers on `{}`",
                    ctx.sock.display()
                ),
                "rendezvous player status --json",
            ));
        }
        std::thread::sleep(QUIT_POLL);
    }
    data.insert("action".into(), "quit".into());
    let what = pid.as_ref().map_or_else(
        || "the player".to_owned(),
        |p| format!("the player (pid {p})"),
    );
    ctx.out.diag(
        Severity::Ok,
        "QUIT",
        &format!("stopped {what}; dropped {}", entries_word(count)),
        None,
    );
    ctx.out.data(Value::Object(data), render)
}
