<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: GPL-3.0-or-later
-->

# CLAUDE.md

@AGENTS.md

> Record project knowledge in `AGENTS.md`, not here. This file holds only
> Claude-Code-only context (Standard §5.7).

## Skills to load

1. `spacecraft-steelbore-standard`.
2. `microsoft-rust-guidelines` before any `.rs` file.
3. `spacecraft-cli-standard` + `spacecraft-agentic-cli` — `rendezvous` is a
   dual-mode, agent-native CLI.
4. `spacecraft-cli-shell` + `spacecraft-cli-preference` before any shell
   command; `spacecraft-missing-pkg` when a tool is absent.
5. `spacecraft-nix-guidelines` for `flake.nix` and `packaging/`.

Integration tests start real mpv players: run them under `timeout`, with
stdin from `/dev/null`, so a stuck player can never hang the session.
