<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: GPL-3.0-or-later
-->

# AGENTS.md — Rendezvous

Authoritative context for any coding agent working in this repository
(Standard §5.7), and the only one: there is no `CLAUDE.md`. Claude-specific
notes sit in their own section at the end.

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
sh tools/budgets.sh                           # §22 budgets: fails on any exceeded ceiling
shellcheck -s sh tools/release.sh tools/budgets.sh
```

Without `RENDEZVOUS_REQUIRE_MPV`, the mpv-backed tests skip when mpv is absent.
CI always sets it, so a missing mpv fails the run.

## Layout

| Path | Role |
|---|---|
| `src/main.rs` | Parse, resolve output, dispatch, panic → `INTERNAL_ERROR` |
| `src/cli.rs` | clap tree: CLI Standard global flags, `queue add/list/remove/clear`, `player status/quit`, `schema`, `describe`; the completions test |
| `src/output.rs` | §5 output cascade, envelope, `[TAG]` / JSON diagnostics, YAML/CSV/JSONL |
| `src/error.rs` | `AppError`, the `error.code` vocabulary and exit codes |
| `src/socket.rs` | umpv socket rule; owner/type check |
| `src/target.rs` | URL rule, control-character rejection, absolute paths |
| `src/ipc.rs` | Pipelined mpv JSON IPC client |
| `src/launch.rs` | Probe, launch lock, stale-socket removal, mpv spawn |
| `src/commands.rs` | `queue add`, `queue list`, `player status`, `--version`; the shared `confirm` |
| `src/control.rs` | The destructive commands: `queue remove`, `queue clear`, `player quit` |
| `src/schema.rs` | Command table rendered as `schema` and `describe` |
| `src/theme.rs` | The only place palette values appear |
| `src/tui.rs` | `--format explore`: the `App` state machine (unit-tested, no terminal) and the ratatui drawing; behind the default `tui` feature, entered only after `output::explore_or_json` rules out agents, CI, `TERM=dumb`, non-TTYs and accessible mode |
| `tests/cli.rs` | End-to-end tests; names carry requirement IDs |
| `data/rendezvous.desktop` | The "Open with" entry (shipped in the release tarball) |
| `data/completions/` | Generated shell completions; `RENDEZVOUS_UPDATE_COMPLETIONS=1 cargo test completions` after any CLI change, or the test fails |
| `doc/rendezvous.texi` | The manual (Info, HTML, PDF) |
| `doc/release/<v>/SHA256SUMS` | Written by `tools/release.sh fill`; export-ignore |
| `nix/package.nix` | The one Nix build recipe; `flake.nix` passes the working tree, `packaging/default.nix` the release tarball. Never import `packaging/` from the flake: it is export-ignore, so a `github:` input does not contain it |
| `nix/umpv-rendezvous.nix`, `nix/umpv-shim.sh` | R-407 overlay (`overlays.umpv-rendezvous`): the `mpv` wrapper's `bin/umpv` becomes a shim to `rendezvous` (appended to its `buildCommand`, which symlinkJoin bakes `postBuild` into); mpv-unwrapped, yt-dlp, PipeWire and OpenAL untouched. `checks.umpv-rendezvous` runs the shim against a stand-in `rendezvous`; the `umpv-rendezvous` workflow runs it when these files or the pin change |
| `packaging/` | `default.nix`, `guix.scm` + generated `guix-crates.scm`, `PKGBUILD`; version and hashes come from `tools/release.sh fill`, never by hand; export-ignore |
| `tools/release.sh` | `fill` / `verify` / `guix-crates` — the release kit |
| `tools/budgets.sh` | The §22 budget gate (CI job `budgets`) |

## Release

Run inside `nix develop`. Planning documents never enter the tarball (they
are not tracked here at all).

```sh
nix shell nixpkgs#guix -c sh tools/release.sh guix-crates   # whenever Cargo.lock changes (guix is not in the dev shell)
sh tools/release.sh fill            # clean HEAD: tarball, SBOM, SHA256SUMS, packaging hashes
# commit the fill (signed, via PR), tag the merged commit:  git tag -s vX.Y.Z -m 'Rendezvous X.Y.Z'
sh tools/release.sh verify X.Y.Z    # pre-push: local signature + assets; CI repeats it on the pushed tag via GitHub
gh release create vX.Y.Z target/release-assets/X.Y.Z/*
```

The tarball is reproducible because `packaging/` and `doc/release/` are
export-ignore, `git archive` takes the tree with `--mtime` pinned to the last
commit touching a shipped path, and gzip runs with `-n`: the hash-fill commit
archives byte-identically to its parent.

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

One exception, on Windows only (R-404): a synchronous pipe handle has no
timeouts and serializes reads with writes, and cancelling a blocked read
needs `unsafe`, which the crate forbids. Each exchange there runs on a
worker thread that owns the connection while the caller waits with a
timeout. A thread per exchange costs microseconds against the IPC round
trip; on Unix the socket timeouts make it unnecessary.

## Budgets (Standard §22, recommended for Category C)

Reference: the maintainer's Bravais workstation, queueing 10 local files.

| Resource | Ceiling | Measured 2026-12-26 (v0.3.0, mpv 0.42) | Margin |
|---|---|---|---|
| Join-path wall time, p95 | 10 ms | 2.06 ms (n=50) | 79% |
| Launch path until playback starts, max | 500 ms | 87 ms (n=12) | 82% |
| Stripped release binary | 2 MiB | 1.75 MiB (the `tui` feature adds 0.38 MiB) | 12% |
| Peak resident memory | 8 MiB | 3.6 MiB | 54% |

`tools/budgets.sh` measures every row and fails on an exceeded ceiling; CI runs
it as the `budgets` job. Its ceilings are these; change both together.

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
| R-113 | umpv and Rendezvous shall feed the same player in both directions | Coexistence | M | T `r113_umpv_joins_a_rendezvous_player`, `r113_rendezvous_joins_a_umpv_player` (runs where `umpv` is the plain script, e.g. the package check phase) | verified |
| R-114 | A launch shall hold the lock until mpv has started its first entry or gone idle, bounded by `--launch-timeout`, never failing on that wait | A join in the start-up window would otherwise displace the launch targets (found in the Nix sandbox, 2026-12-04) | M | T `r113_launch_then_join` (asserts the tone is current right after an immediate join) | verified |
| R-201 | Every CLI Standard §3 global flag shall be accepted | Uniform surface | M | I `cli.rs`, T `cli::tests`, `r201_*` | verified |
| R-202 | Output mode shall follow the §5 cascade with presence-based agent detection | Agent use | M | T `r202_*` | verified |
| R-203 | `--json` shall emit one `metadata`+`data` document, compact when piped | Parseable output | M | T `r203_*` | verified |
| R-204 | `--format` shall accept json, jsonl, yaml, csv, explore; `explore` falls back to json with a warning when it cannot open | Format parity | E | T `r204_*`, `output::tests` | verified |
| R-205 | Errors shall be single-line JSON on stderr with a runnable `hint` | Tips-thinking | M | T `r205_*` | verified |
| R-206 | Exit codes shall follow the canonical map plus 6 and 7, declared in `schema` | Agent control flow | M | T `schema::tests`, `r208_*` | verified |
| R-207 | `queue list` and `player status` shall honour `--fields` | Token economy | E | T `r207_*`, `r113_*` | verified |
| R-208 | `schema` (Draft 2020-12, provider wrappers) and `describe` shall exist | Self-description | M | T `r208_*`, `schema::tests` | verified |
| R-209 | `--mode replace` shall need confirmation; `queue add` shall support `--dry-run` | No silent loss | M | T `r209_*` (refusal without `--yes`, replacement with it); pty run 2026-12-28: prompt, "n" keeps the playlist, "y" replaces it | verified |
| R-210 | Accessible mode via `--accessible` / `SPACECRAFT_A11Y` shall select high contrast | Standard §18 | M | T `theme::tests`, `r210_*`; pty run 2026-12-28: `--accessible` and `SPACECRAFT_A11Y=1` print the high-contrast colors | verified |
| R-211 | `--version`/`--help` shall carry maintainer and URL; help shows ≥2 examples, one `--json` | Standard §15 | M | T `r203_*`, `cli::tests` | verified |
| R-212 | `--verbose` shall report the resolved socket and its source | Debuggability | E | T manual run 2026-12-04 (`SOCKET_RESOLVED` diagnostic) | verified |
| R-301 | A desktop entry shall offer "Open with" for mpv's MIME types and keep stdout out of the session log | Desktop use | E | I `desktop-file-validate` (CI) | verified |
| R-302 | The manual shall build to Info, HTML and PDF with zero warnings | Standard §8 | M | T `makeinfo`, `texi2any --html`, `texi2pdf` | verified |
| R-303 | Nix, Guix and Arch package definitions shall carry the release version and tarball hash | Standard §5.5 | M | T `tools/release.sh verify`: release workflow run 47513753864 on v0.1.0 (tarball, three definitions, Guix crates, GitHub "Verified") | verified |
| R-304 | Installation shall be verified from each package definition in a clean environment | Standard §25.3 | M | T v0.1.0, 2026-12-05: Nix — `default.nix` standalone from the release asset, 48 tests, installed tree checked; Arch — `makepkg` in a clean `archlinux` container (source validated, 48 tests, `pacman -U`, `rendezvous --version`; see note). v0.1.1, 2026-12-25: Guix — `guix build -f packaging/guix.scm` in the daemon's isolated build environment from the release tarball (50 crate inputs, 48 tests, installed tree with binary, manual, desktop entry and licenses; `rendezvous --version` reports 0.1.1); v0.2.0, 2026-12-26: Guix rebuilt from the release tarball (52 crate inputs, 52 tests, all six completion files installed); v0.3.0, 2026-12-26: Guix from the release tarball (118 crate inputs, 43 unit + 22 end-to-end tests, binary, manual and all six completion files installed; `rendezvous --version` reports 0.3.0) and `packaging/default.nix` from the tarball under the filled hash (same 65 tests); v0.3.1, 2026-12-28: `packaging/default.nix` from the tarball (47 unit + 24 end-to-end tests, binary, manual and desktop entry installed; reports 0.3.1). Guix and Arch not built for v0.3.1: Guix needed 2.9 GB with 2.5 GB free | verified |
| R-305 | A release shall ship a reproducible tarball, an SBOM, SHA256SUMS and a signed tag | Standard §24.3, §25.3 | M | T release workflow run 47513753864; GitHub release v0.1.0 (tarball, CycloneDX SBOM, SHA256SUMS); tag signed and Verified | verified |
| R-306 | The §22 budgets shall be measured in CI and fail when exceeded | Standard §22 | E | T `tools/budgets.sh` (CI `budgets`) | verified |
| R-401 | `player quit` shall need confirmation (`--yes` or an interactive "y"), honour `--dry-run`, and succeed when no player runs | CLI Standard destructive-action rules | M | T `r401_*` | verified |
| R-402 | `queue remove <index>` and `queue clear` shall carry the same safeguards; removal re-finds entries by mpv id | CLI Standard destructive-action rules | M | T `r402_*` | verified |
| R-403 | Shell completions shall ship for Bash, Nushell and PowerShell, generated from the CLI and checked for staleness (Ion dropped: no programmable completion; maintainer decision 2026-12-26) | CLI Standard shell compatibility | E | T `cli::completions`; Bash, Nushell and PowerShell smoke-tested; zsh, fish and Elvish generated too | verified |
| R-404 | On Windows the socket shall be `\\.\pipe\umpv` (umpv's), with `--socket` overrides, a per-user lock, and IPC replies still bounded by the timeout (optional) | Windows users | O | T CI `windows` job, run 51946038746 (rustc 1.101, Scoop's mpv): Clippy clean, 39 unit + 18 end-to-end tests over `\\.\pipe` (launch, join, remove, clear, quit, start, non-pipe `--socket` refused); final run 51946778865; Unix-only tests (stale socket, non-socket path, umpv interop, `/proc` counts) gated | verified |
| R-405 | `--format explore` / `-E` shall open a TUI (dual CUA+Vim keys, filter, sort, detail, export, selection to stdout) only with a person at a terminal, else fall back to json with `TUI_FALLBACK` (optional) | CLI Standard tui-explore | O | T `tui::tests`, `r204_*`; pty-driven run 2026-12-26 against a live player: filter+select printed the record, `:q`/Ctrl+C left stdout empty, sort, help and export worked, alt screen restored; agent, `TERM=dumb` and non-TTY fallbacks seen | verified |
| R-406 | Bravais shall offer Rendezvous as an optional videoPlayer / audioPlayer default handler (optional) | Desktop use | O | T Bravais #416: catalog entries `rendezvous` / `rendezvous-audio`; with them selected, `video/mp4`, `video/x-matroska` and `audio/flac` bind to `rendezvous.desktop` and the package installs; defaults unchanged | verified |
| R-407 | A Nix overlay shall replace umpv with a shim to `rendezvous`, leaving the rest of mpv and its Python dependencies as they are (optional; scope narrowed by maintainer decision 2026-12-26) | Drop the Python umpv | O | T `checks.umpv-rendezvous` (shim installed, arguments and `MPV` passed through, no-file call runs `player start`, mpv-unwrapped not rebuilt), `r407_player_start_is_idempotent`; end-to-end run 2026-12-26: two `umpv` calls fed one player running the wrapped mpv | verified |

**R-304 notes.** The Arch container is rootless podman with one UID
mapped, so `makepkg`'s refusal to run as root was patched out *inside the
throwaway container*, and the official image's `NoExtract = usr/share/info/*`
keeps the manual from being unpacked; `install-info` on the shipped manual,
with the directory present, registers it under "Spacecraft Software". The
recipe itself was unchanged. Guix was built for v0.1.1 once Bravais enabled a
root `guix-daemon`; the tarball was put into the store with `guix download`
before the GitHub release existed, which is the same fixed-output input the
release URL yields.

## Claude Code

Only Claude Code acts on this section; other harnesses can skip it.

### Skills to load

1. `spacecraft-steelbore-standard`.
2. `microsoft-rust-guidelines` before any `.rs` file.
3. `spacecraft-cli-standard` + `spacecraft-agentic-cli` — `rendezvous` is a
   dual-mode, agent-native CLI.
4. `spacecraft-cli-shell` + `spacecraft-cli-preference` before any shell
   command; `spacecraft-missing-pkg` when a tool is absent.
5. `spacecraft-nix-guidelines` for `flake.nix` and `packaging/`.

Integration tests start real mpv players: run them under `timeout`, with
stdin from `/dev/null`, so a stuck player can never hang the session.
