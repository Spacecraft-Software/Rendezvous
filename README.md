<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Rendezvous

**Join the running mpv, or launch one.** Rendezvous gives mpv single-instance
behaviour: the first call starts a player, and every later call adds its files
to that player's playlist instead of opening a second window. A new launch
meets the craft already in orbit rather than becoming a second one.

It is an **alternative to mpv's own `umpv`**, not a replacement. umpv stays
installed and unchanged, and the two **share one socket and one player**: a
file opened with umpv and a file opened with Rendezvous land in the same mpv,
whichever tool started it.

```sh
rendezvous film.mkv                          # queue it, starting mpv if needed
rendezvous queue add --mode next -- a.mkv    # play a.mkv after the current entry
rendezvous queue list                        # index, current marker, target
rendezvous player status --json              # is a player running, and where
rendezvous queue remove --yes 3              # drop the fourth entry
rendezvous queue clear --yes                 # keep only the entry playing
rendezvous player quit --yes                 # stop the player
```

Shell completions for Bash, zsh, fish, Nushell, PowerShell and Elvish are in
`data/completions/`; the packages install them where each shell looks.

## What it adds over umpv

| umpv | Rendezvous |
|---|---|
| Two calls at the same instant both start an mpv | A launch lock: concurrent Rendezvous calls make one player |
| A socket left by a crash is never cleaned up | Stale socket removed, but only one we own, and only after a refused connection |
| Sends `raw` commands and never reads replies | mpv JSON IPC; every reply is checked |
| Missing files are silently skipped | Reported as `[WARN]`, or an error under `--strict` |
| No options | `--mode append\|next\|replace`, `queue list/remove/clear`, `player status/quit` |
| Exit code 0 or 1, prose errors | `--json`, structured errors with runnable hints, documented exit codes |

## Compatibility with umpv

- **Socket:** the first set of `$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME`,
  `$TMPDIR`, plus `/.umpv` — exactly umpv's rule. `--socket` /
  `RENDEZVOUS_SOCKET` override it, and the player is then not shared with umpv.
  On Windows it is mpv's named pipe `\\.\pipe\umpv`, whatever the
  environment says, as umpv does there; `--socket` takes another pipe name.
  The launch lock then lives in the temporary directory, and a pipe never
  goes stale. Building for Windows needs Rust 1.101 or newer (the crate's
  minimum elsewhere is 1.89). In `MPV`, quote Windows paths (`'C:\mpv\mpv.exe'`) so their
  backslashes survive the shell-word split.
- **Launch:** `mpv --profile=builtin-pseudo-gui --input-ipc-server=<socket> --
  <targets…>`, as umpv does. `MPV` names the mpv program and extra options
  (shell-word split), used only when Rendezvous starts the player.
- **Paths:** local targets become absolute; a target is a URL when the text
  before `://` is only ASCII letters, digits and `_`.
- **Known gap:** umpv does not take Rendezvous' launch lock, so one umpv call
  and one Rendezvous call at the same instant can still start two players.
- **Deliberate difference:** a target containing a control character
  (0x00–0x08, 0x0B–0x0C, 0x0E–0x1F) is rejected (exit 2); umpv escapes it.

## umpv as Rendezvous (Nix)

The flake's `overlays.umpv-rendezvous` makes `umpv` on Nix a small `sh` shim
that hands its arguments to `rendezvous`, in place of mpv's Python script.
umpv, its desktop entry and anything else that calls `umpv` keep working and
feed the same player; called without files it runs `rendezvous player
start`, as umpv starts an empty player. Only the `mpv` wrapper's last step changes: mpv itself
is not rebuilt and comes from the binary cache, and yt-dlp and the PipeWire
and OpenAL outputs stay as they are, so Python remains in mpv's closure
through them. Install `rendezvous` beside it.

```nix
nixpkgs.overlays = [ rendezvous.overlays.umpv-rendezvous ];
environment.systemPackages = [ pkgs.mpv rendezvous.packages.${system}.default ];
```

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success (missing files skipped with a warning, outside `--strict`) |
| 1 | Internal error (a bug) |
| 2 | Usage error, invalid target, or `--mode replace` without confirmation |
| 3 | Nothing to queue, no player listening (`queue list`), or no entry at that index |
| 4 | Socket or lock is not ours, or not a socket |
| 5 | Launch lock held past `--launch-timeout` |
| 6 | mpv missing, or its socket never became ready |
| 7 | mpv IPC failure or reply timeout |

`rendezvous schema` lists every code, error code and diagnostic code;
`rendezvous describe` is the capability manifest.

## Installing

Release v0.3.0 ships a reproducible source tarball, its CycloneDX SBOM and
`SHA256SUMS` on the [release page](https://github.com/Spacecraft-Software/Rendezvous/releases/tag/v0.3.0).

```sh
nix profile install github:Spacecraft-Software/Rendezvous          # Nix (flake)
nix-build -E 'let pkgs = import <nixpkgs> { }; in pkgs.callPackage ./packaging/default.nix { }'   # Nix, from a checkout
makepkg -si                                                         # Arch, in packaging/
guix build -f packaging/guix.scm                                    # Guix (not yet build-tested)
```

## Building

```sh
nix develop            # pinned toolchain plus mpv for the integration tests
cargo build --release
RENDEZVOUS_REQUIRE_MPV=1 cargo test
```

## Project Posture

Rendezvous is a **personal / hobby** project under the Spacecraft Software
umbrella (The Steelbore Standard §5.1). It is provided AS IS, without warranty
or liability — see [`NOTICE.md`](./NOTICE.md) — and contributions are welcome
but accepted at the maintainer's sole discretion — see
[`CONTRIBUTING.md`](./CONTRIBUTING.md). Support is best effort on the latest
release only.

**Assurance category (Standard §19): Category C — Standard.** A failure is
visible and contained: no player appears, or a file is reported missing, and
re-running the command recovers. The only discarding operation,
`--mode replace`, requires confirmation.

Conforms to The Steelbore Standard v2.14 — Category C, tailored (see the
Compliance section below).

Rendezvous has no graphical user interface and declares no §13 component
system. Its terminal output uses the `steelbore` palette and, in accessible
mode (`--accessible` / `SPACECRAFT_A11Y=1`), `steelbore-high-contrast`.

## Compliance

The §19.5 tailoring register. A clause not listed is applied in full.

| Clause | Status | Justification | Date |
|---|---|---|---|
| CLI Standard Rule 8, MCP surface | not-applicable | Five commands, under the ten-command threshold | 2026-12-04 |
| §21 traceability matrix in CI | tailored | Requirement IDs are carried in test names (`r113_…`); a generated matrix is deferred | 2026-12-04 |
| §11.6 theme resolution | tailored | Carries `steelbore`, `steelbore-high-contrast` and `steelbore-mono`; any other `SPACECRAFT_THEME` falls through to `steelbore` | 2026-12-04 |
| §10 key bindings | not-applicable | No interactive surface | 2026-12-04 |
| §13 component system | not-applicable | No GUI | 2026-12-04 |
| §3.3 PQC | not-applicable | No cryptography | 2026-12-04 |
| §23 interface control document | tailored | Recommended for C; `rendezvous schema` is the machine-readable interface record | 2026-12-04 |

## Maintainer

Mohamed Hammad &lt;Mohamed.Hammad@SpacecraftSoftware.org&gt;
License: GPL-3.0-or-later
Website: <https://Rendezvous.SpacecraftSoftware.org/>

---

*— Built by Spacecraft Software —*
