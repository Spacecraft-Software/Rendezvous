<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: GPL-3.0-or-later
-->

# AGENTS.md — Rendezvous

Authoritative context for any coding agent working in this repository
(Standard §5.7). `CLAUDE.md` imports this file and adds only Claude-specific
notes.

## What this is

A single Rust binary, `rendezvous`, that queues files into one running mpv or
launches it — an alternative beside mpv's `umpv`, sharing umpv's socket.
**Assurance category: C** (Standard §19). Posture: Personal / Hobby.

Planning documents (`PRD.md`, `PLAN.md`, `TODO.md`) are **not tracked here**:
they are gitignored, and the tracked copy lives in the umbrella Docs repo
under `rendezvous/prd/`. Never `git add` them.

## Commands

```sh
nix develop                                   # toolchain + mpv + reuse
cargo fmt --check
cargo clippy --all-targets -- -D warnings
RENDEZVOUS_REQUIRE_MPV=1 cargo test           # unit + integration (real headless mpv)
reuse lint
cargo audit
cargo deny check
```

Without `RENDEZVOUS_REQUIRE_MPV`, the mpv-backed tests skip when mpv is absent.
CI always sets it, so a missing mpv fails the run.

## Layout

| Path | Role |
|---|---|
| `src/main.rs` | Parse, resolve output, dispatch, panic → `INTERNAL_ERROR` |
| `src/cli.rs` | clap tree: CLI Standard global flags, `queue add/list`, `player status`, `schema`, `describe` |
| `src/output.rs` | §5 output cascade, envelope, `[TAG]` / JSON diagnostics, YAML/CSV/JSONL |
| `src/error.rs` | `AppError`, the `error.code` vocabulary and exit codes |
| `src/socket.rs` | umpv socket rule; owner/type check |
| `src/target.rs` | URL rule, control-character rejection, absolute paths |
| `src/ipc.rs` | Pipelined mpv JSON IPC client |
| `src/launch.rs` | Probe, launch lock, stale-socket removal, mpv spawn |
| `src/commands.rs` | `queue add`, `queue list`, `player status`, `--version` |
| `src/schema.rs` | Command table rendered as `schema` and `describe` |
| `src/theme.rs` | The only place palette values appear |
| `tests/cli.rs` | End-to-end tests; names carry requirement IDs |

## Invariants — do not break

- **umpv compatibility:** the shared socket path is umpv's rule, unchanged;
  launch uses `--profile=builtin-pseudo-gui`; `MPV` is honoured only at launch.
- **Never shell out.** mpv gets an argv array; targets follow `--`; over IPC
  targets travel as JSON strings. Never fill `loadfile`'s options argument from input.
- **Socket trust:** connect to, or remove, only a *socket owned by the
  current user*. Remove a socket only after a refused connection, under the lock.
- **The lock is released only after the new socket accepts and mpv has
  started its first entry (or gone idle)**, so waiters join, and their
  `append-play` cannot displace the launch targets during mpv's start-up.
- **`--mode replace` never discards a playlist without `--yes` or an
  interactive "y"**, and is downgraded to append when another caller's player
  appeared during the lock wait.
- **stdout is data only.** Diagnostics go to stderr as `[TAG]` lines or
  single-line JSON. `--quiet` raises the stderr floor and never hides the
  payload (maintainer decision, 2026-12-04).
- **Agent detection is presence-based** (`AI_AGENT`/`AGENT` non-empty; `CI`
  truthy). Never compare to `"1"`.
- No `unsafe` (`#![forbid]` via `[lints]`), no `unwrap`/`expect`/`panic` outside tests.
- Colors only through `theme.rs` role tokens.

## Concurrency decision (Standard §3.2)

Serial by design. Each invocation is one short exchange over one Unix socket;
threads would add start-up cost and synchronisation for no gain. Throughput
comes from pipelining instead: every `loadfile` of a batch is written before
any reply is read, and replies are matched by `request_id`.

## Budgets (Standard §22, recommended for Category C)

Reference: the maintainer's Bravais workstation, queueing 10 local files.

| Resource | Ceiling | Measured 2026-12-04 (v0.1.0-dev, mpv 0.41) | Margin |
|---|---|---|---|
| Join-path wall time, p95 | 10 ms | 2.14 ms (n=50, hyperfine) | 79% |
| Launch path until playback starts, max | 500 ms | 242 ms (n=12) | 52% |
| Stripped release binary | 2 MiB | 1.37 MiB | 32% |
| Peak resident memory | 8 MiB | 3.3 MiB | 59% |

Measurement is manual for now (README tailoring register); CI automation is R-306.

## Requirements (Standard §20, Category C list)

Priority: M = mandatory, E = expected, O = optional. Method: T = test,
I = inspection. Status: `verified` = a passing test or inspection record
exists; `implemented` = code present, evidence pending; `open` = not yet done.
Source: PRD v0.1 (Docs repo), maintainer decisions.

| ID | Requirement | Rationale | Pri | Method | Status |
|---|---|---|---|---|---|
| R-101 | The shared socket shall be the first non-empty of `UMPV_SOCKET_DIR`, `XDG_RUNTIME_DIR`, `HOME`, `TMPDIR`, joined with `.umpv` | Share one player with umpv | M | T `socket::tests` | verified |
| R-102 | Targets shall be queued over JSON IPC with `request_id`, and every reply checked | Detect rejected targets | M | T `ipc::tests`, `r113_launch_then_join` | verified |
| R-103 | With no listening player, mpv shall be started as `--profile=builtin-pseudo-gui --input-ipc-server=<socket> -- <targets>` | Same player whoever launches | M | T `r113_launch_then_join` | verified |
| R-104 | `MPV` shall be shell-word split and used only at launch | umpv semantics | M | T integration (all mpv tests set `MPV`) | verified |
| R-105 | A socket path that is not a socket owned by the current user shall be refused with exit 4 | Shared `$TMPDIR` fallback | M | T `r105_non_socket_path_is_refused` | verified |
| R-106 | Concurrent launches shall produce exactly one player | umpv's race | M | T `r106_concurrent_launches_make_one_player` | verified |
| R-107 | A stale socket shall be removed only after a refused connection, under the lock, if ours | Crash recovery without harm | M | T `r107_stale_socket_is_recovered` | verified |
| R-108 | Launch shall wait for the socket, bounded by `--launch-timeout` (default PT5S, max PT60S) | Waiters join the new player | M | T `tests::timeout_bounds`, `r106` | verified |
| R-109 | Local targets shall be made absolute; URLs detected by umpv's rule | umpv semantics | M | T `target::tests` | verified |
| R-110 | Missing local targets shall be skipped with `[WARN]`; exit 3 when none remain; `--strict` fails on any | Visible failures | M | T `r110_*` | verified |
| R-111 | `--mode` shall map to `append-play` / `insert-next(-play)` in order / `replace` | Placement control | E | T `commands::tests`, `r113_launch_then_join` | verified |
| R-112 | Targets with control characters 0x00–0x08, 0x0B–0x0C, 0x0E–0x1F shall be rejected with exit 2 | Agent threat model | M | T `r112_*`, `target::tests` | verified |
| R-113 | umpv and Rendezvous shall feed the same player in both directions | Coexistence | M | T `r113_umpv_joins_a_rendezvous_player` (one direction) | implemented |
| R-114 | A launch shall hold the lock until mpv has started its first entry or gone idle, bounded by `--launch-timeout`, never failing on that wait | A join in the start-up window would otherwise displace the launch targets (found in the Nix sandbox, 2026-12-04) | M | T `r113_launch_then_join` (asserts the tone is current right after an immediate join) | verified |
| R-201 | Every CLI Standard §3 global flag shall be accepted | Uniform surface | M | I `cli.rs`, T `cli::tests` | verified |
| R-202 | Output mode shall follow the §5 cascade with presence-based agent detection | Agent use | M | T `r202_*` | verified |
| R-203 | `--json` shall emit one `metadata`+`data` document, compact when piped | Parseable output | M | T `r203_*` | verified |
| R-204 | `--format` shall accept json, jsonl, yaml, csv; `explore` falls back with a warning | Format parity (tailored) | E | T `r204_*`, `output::tests` | verified |
| R-205 | Errors shall be single-line JSON on stderr with a runnable `hint` | Tips-thinking | M | T `r205_*` | verified |
| R-206 | Exit codes shall follow the canonical map plus 6 and 7, declared in `schema` | Agent control flow | M | T `schema::tests`, `r208_*` | verified |
| R-207 | `queue list` and `player status` shall honour `--fields` | Token economy | E | T `r207_*`, `r113_*` | verified |
| R-208 | `schema` (Draft 2020-12, provider wrappers) and `describe` shall exist | Self-description | M | T `r208_*`, `schema::tests` | verified |
| R-209 | `--mode replace` shall need confirmation; `queue add` shall support `--dry-run` | No silent loss | M | T `r209_*`, smoke test | implemented |
| R-210 | Accessible mode via `--accessible` / `SPACECRAFT_A11Y` shall select high contrast | Standard §18 | M | T `theme::tests` | implemented |
| R-211 | `--version`/`--help` shall carry maintainer and URL; help shows ≥2 examples, one `--json` | Standard §15 | M | T `r203_*`, `cli::tests` | verified |
| R-212 | `--verbose` shall report the resolved socket and its source | Debuggability | E | I `main.rs` | implemented |
