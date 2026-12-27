<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Changelog

All notable changes to Rendezvous. Dates are UTC, ISO 8601 (Standard §14).
The `--json` output, exit codes and error codes follow the CLI Standard's
compatibility rules: a breaking change needs a major version and a
deprecation period.

## v0.3.1 — 2026-12-28

### Fixed

- **A flag before the subcommand no longer turns it into a file name.**
  `rendezvous --quiet queue add` queued `queue` and `add` as targets, and
  `rendezvous --quiet player start`, which the umpv shim runs when it gets no
  files, failed with exit 3. Targets combined with a subcommand are now a
  usage error. After a flag, `queue`, `player`, `schema` and `describe` are
  read as commands; put `--` before a file with one of those names.

## v0.3.0 — 2026-12-26

### Added

- Windows: the socket is mpv's named pipe `\\.\pipe\umpv`, as umpv uses
  there (R-404). `--socket` takes another pipe name; the launch lock lives in
  the temporary directory; a `--socket` outside the pipe namespace is
  refused. Building for Windows needs Rust 1.101 or newer. A Windows CI job
  runs the suite against a real headless mpv.
- `--format explore` (short alias `-E`) opens an interactive table over the
  result, for example `rendezvous queue list -E` (R-405). Arrow keys and Vim
  keys both work: `/` filters, `s` sorts the focused column, Enter shows every
  field and Enter again prints that record as JSON on stdout, `e` exports the
  view, `q` quits. Without a person at a terminal (an agent environment,
  `CI`, `TERM=dumb`, stdin, stdout or stderr not a terminal, accessible mode)
  it falls back to `--format json` with a `TUI_FALLBACK` warning that now
  says why. The TUI
  sits behind the default `tui` Cargo feature; `--no-default-features` builds
  without it.
- `player start` makes sure a player is running, starting an empty one when
  none is listening and doing nothing when one is (umpv's behavior when
  called without files). `--dry-run` reports `would_start`.
- `overlays.umpv-rendezvous` (Nix): `umpv` becomes a shim that hands off to
  `rendezvous`, replacing mpv's Python script. Only the `mpv` wrapper changes,
  so mpv still comes from the binary cache. A flake check runs the shim and
  fails if the overlay would rebuild mpv.

### Fixed

- The flake builds as a `github:` input (`nix run github:Spacecraft-Software/Rendezvous`,
  or another flake's input). It imported `packaging/default.nix`, which is
  export-ignore and so missing from GitHub's archive; the recipe now lives in
  `nix/package.nix`, shared with `packaging/default.nix`.

## v0.2.0 — 2026-12-26

### Added

- `queue remove <index>...` and `queue clear` (keeps the playing entry).
  Destructive: they need `--yes`, or "y" at a terminal prompt, and honor
  `--dry-run`. Removal finds each entry again by mpv's entry id, so a
  playlist that changed during the prompt never loses the wrong entry.
- `player quit`, with the same safeguards; it waits until the socket stops
  answering, and succeeds when no player is running.
- Shell completions for Bash, zsh, fish, Nushell, PowerShell and Elvish in
  `data/completions/`, generated from the CLI definition and installed by
  the Nix, Guix and Arch packages.

## v0.1.1 — 2026-12-25

Security fix.

### Security

- Update `serde_json` from 1.0.154 to 1.0.157 for RUSTSEC-2026-0649
  (`RawValue` validation skipped), RUSTSEC-2026-0650 (stack overflow parsing
  a deeply nested `Value`) and RUSTSEC-2026-0659 (a non-UTF-8 error message
  for a `bool` map key). Rendezvous parses mpv's replies with `serde_json`;
  the socket belongs to the user, so exposure was low.
- Update `serde`, `serde_core` and `serde_derive` from the yanked 1.0.229
  to 1.0.230.

## v0.1.0 — 2026-12-05

First release.

### Added

- Join-or-launch: queue files and URLs into the running mpv, or start one.
  Shares umpv's socket, so umpv and Rendezvous feed the same player.
- A launch lock, so concurrent calls start exactly one player; the lock is
  held until mpv has started its first entry, so an immediate join cannot
  displace the launch targets.
- Stale-socket recovery: a socket we own with nobody listening is removed
  after a refused connection, under the lock.
- `queue add --mode append|next|replace`, `--strict`, `--dry-run`;
  `replace` needs `--yes` or an interactive "y".
- `queue list` and `player status`.
- CLI Standard v1.1.0 surface: `--json`/`--format`, `--fields`, structured
  errors with runnable hints, exit codes 0–7, `schema` (Draft 2020-12 with
  Anthropic, OpenAI, Gemini and MCP wrappers) and `describe`.
- Accessible mode (`--accessible`, `SPACECRAFT_A11Y`).
- The Texinfo manual, the `rendezvous.desktop` "Open with" entry, and Nix,
  Guix and Arch package definitions.

### Known issues

- umpv does not take Rendezvous' launch lock, so a umpv call and a
  Rendezvous call at the same instant can still start two players.
