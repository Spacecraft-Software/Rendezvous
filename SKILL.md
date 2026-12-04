---
name: rendezvous
description: Queue files or URLs into one shared mpv player with the rendezvous CLI. Use when asked to play, queue, or enqueue media in mpv, to see what mpv is playing or has queued, or to check whether a player is running. rendezvous joins the mpv started by rendezvous or umpv (shared socket) or starts one. Agent-friendly — JSON output, structured errors with runnable hints, documented exit codes.
license: GPL-3.0-or-later
---

<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: GPL-3.0-or-later
-->

# rendezvous

Single-instance mpv launcher. Every call goes to one player; the first call
starts it.

## Capability surface

| Command | Does | Side effects |
|---|---|---|
| `rendezvous queue add [--mode append\|next\|replace] [--strict] -- <target>...` | Queue into the running player or start one | Starts mpv; `replace` discards the playlist and needs `--yes` |
| `rendezvous queue list` | Playlist: `index`, `target`, `title`, `current`, `playing`, `id` | None |
| `rendezvous player status` | `running`, `socket`, `socket_state`, `pid`, `mpv_version`, `playlist_count`, `current` | None |
| `rendezvous schema [noun [verb]] [--format anthropic\|openai\|gemini\|mcp]` | JSON Schema / tool definitions | None |
| `rendezvous describe` | Capability manifest and detected output profile | None |

## Usage notes for agents

- Output is JSON automatically under `AI_AGENT`/`AGENT`; pass `--json` anyway.
- Always put `--` before targets.
- Preview with `--dry-run`: `data.player` is `would_join` or `would_launch`.
- On failure, read the single-line `{"error":{...}}` on stderr and run its `hint`.
- Exit codes: 0 ok · 2 usage/needs `--yes` · 3 nothing to queue or no player ·
  4 socket not ours · 5 lock busy · 6 mpv missing or did not start · 7 IPC failure.
- Missing local files are skipped (`TARGET_MISSING` warning) unless `--strict`.
