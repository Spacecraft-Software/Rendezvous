<!--
SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Contributing to Rendezvous

Thank you for your interest. Please read this before opening an issue or pull
request — it sets honest expectations for both sides.

## Project Stance

Rendezvous is a **personal hobby project** under Spacecraft Software, shaped
around the maintainer's own use and developed at hobby pace. External input is
welcome within the bounds below.

## What Is Welcome

- **Bug reports** — reproducible, with the `rendezvous --version --json` and
  `rendezvous player status --json` output, the mpv version, and the exact
  invocation.
- **Suggestions** — features, design feedback, naming proposals (new names
  follow [The Steelbore Standard §2](https://Standard.SpacecraftSoftware.org/)).
- **Pull requests** — small, focused, citing the requirement identifier
  (`R-NNN`, listed in `AGENTS.md`) they realise.
- **Tests** — especially umpv-interoperability cases.

## What Is Not Guaranteed

- **PR acceptance.** Direction and scope are set by the maintainer alone.
- **Response time.** Days to weeks.
- **Stability before 1.0.** The `--json` schema follows the CLI Standard's
  rules: breaking changes need a major version and a deprecation cycle.

## Things this project will not accept

- Anything that makes Rendezvous fetch a URL itself, or open a network listener.
- Building a shell command line from a target. mpv is spawned with an argv array.
- Changing umpv's socket rule for the shared socket. Overrides use `--socket`.
- A `--quiet` that suppresses the data payload (decided 2026-12-04).

## Before Opening a PR

1. **Open an issue first** for non-trivial changes.
2. **Run the gate** from `AGENTS.md`; check each exit code directly.
3. **Sign your commits** (Standard §6.3, showing "Verified") and sign them off
   (`git commit -s`) under the [Developer Certificate of Origin](https://developercertificate.org/).

## Commit Style

Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`, …), subject
≤ 72 characters, imperative mood; the body explains *why*.

## Reporting Security Issues

See [`SECURITY.md`](./SECURITY.md). Do **not** open a public issue.

## License of Contributions

By submitting a contribution, you agree that it is licensed under
**GPL-3.0-or-later**, the same terms as the project. You keep your copyright;
no CLA is required.

---

**Maintainer:** Mohamed Hammad &lt;Mohamed.Hammad@SpacecraftSoftware.org&gt;
**License:** GPL-3.0-or-later
**Website:** <https://Rendezvous.SpacecraftSoftware.org/>

*— Built by Spacecraft Software —*
