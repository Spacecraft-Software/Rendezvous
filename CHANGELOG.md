<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Changelog

All notable changes to Rendezvous. Dates are UTC, ISO 8601 (Standard §14).
The `--json` output, exit codes and error codes follow the CLI Standard's
compatibility rules: a breaking change needs a major version and a
deprecation period.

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
