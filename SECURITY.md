<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Security Policy

The Steelbore Standard §26.1 statement of how to report a finding and what to
expect.

## Reporting channel

Report privately through **GitHub's private vulnerability reporting** on this
repository (Security → Report a vulnerability). If that is unavailable to you,
email **Mohamed.Hammad@SpacecraftSoftware.org**. **Never open a public issue**
for a security finding.

## Acknowledgement target

This is a hobby project (Standard §5.1). You will receive an acknowledgement
within **14 days**.

## Scope

In scope: the `rendezvous` crate, its packaging definitions and its CI. Of
particular interest:

- connecting to, writing to, or removing a socket or lock file **not owned by
  the invoking user** — the `$TMPDIR` fallback can be a shared directory;
- a target string that reaches mpv as an **option** or as anything other than
  a `loadfile` URL/path argument;
- a way to make `--mode replace` discard a playlist without confirmation;
- control characters from a target or a playlist entry reaching the terminal
  unescaped.

Out of scope: mpv itself and its own handling of the files and URLs it is
given (report upstream), and umpv.

## Supported versions

Best effort on the **latest release only**. No backports.

## Coordinated disclosure

A **90-day** embargo from acknowledgement, extendable by mutual agreement. A
fixed vulnerability is published as a GitHub Security Advisory naming the
affected and fixed versions, the impact and any workaround, and citing the
release SBOM (Standard §26.2). Security anomalies are **S1 by default**
(Standard §25.2).

## Credit

Reporters are credited in the advisory and in `CREDITS.md` unless they ask
not to be.
