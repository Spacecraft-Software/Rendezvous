// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line definition: CLI Standard global flags and the noun–verb tree.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::output::ColorWhen;

#[cfg(test)]
const FOOTER: &str = "Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const ROOT_HELP: &str = "Examples:
  rendezvous film.mkv                       queue into the running player, or start one
  rendezvous queue add --mode next -- a.mkv play a.mkv after the current entry
  rendezvous queue list --json              the playlist as JSON
  rendezvous player status                  is a player running, and where

Shares umpv's socket, so umpv and rendezvous feed the same mpv.

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const ADD_HELP: &str = "Examples:
  rendezvous queue add -- film.mkv https://example.org/talk.webm
  rendezvous queue add --mode replace --yes --json -- a.mkv
  rendezvous queue add --dry-run --json -- *.mkv

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const LIST_HELP: &str = "Examples:
  rendezvous queue list
  rendezvous queue list --json --fields index,target
  rendezvous queue list -0 | xargs -0 ls -l

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const REMOVE_HELP: &str = "Examples:
  rendezvous queue remove --yes 3           remove the fourth entry (indices start at 0)
  rendezvous queue remove --dry-run --json 1 2
  rendezvous queue remove --yes --json 0 5

Indices are those of `rendezvous queue list`. Destructive: needs --yes, or \"y\"
at the prompt on a terminal.

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const CLEAR_HELP: &str = "Examples:
  rendezvous queue clear --yes              keep only the entry that is playing
  rendezvous queue clear --dry-run --json

Destructive: needs --yes, or \"y\" at the prompt on a terminal.

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const QUIT_HELP: &str = "Examples:
  rendezvous player quit --yes
  rendezvous player quit --dry-run --json

Destructive: the playlist is lost. Needs --yes, or \"y\" at the prompt on a
terminal. Succeeds when no player is running.

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const START_HELP: &str = "Examples:
  rendezvous player start
  rendezvous player start --json

Starts an empty player when none is listening, as umpv does with no files;
does nothing when one is. Safe to run repeatedly.

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const STATUS_HELP: &str = "Examples:
  rendezvous player status
  rendezvous player status --json --fields running,socket

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const SCHEMA_HELP: &str = "Examples:
  rendezvous schema
  rendezvous schema queue add --json
  rendezvous schema --format anthropic

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

const DESCRIBE_HELP: &str = "Examples:
  rendezvous describe
  rendezvous describe --json

Project: https://Rendezvous.SpacecraftSoftware.org/
Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";

/// Join the running mpv or launch one: queue files into a single player.
#[derive(Debug, Parser)]
#[command(
    name = "rendezvous",
    disable_version_flag = true,
    after_help = ROOT_HELP,
)]
pub(crate) struct Cli {
    #[command(flatten)]
    pub(crate) global: Global,

    #[command(subcommand)]
    pub(crate) command: Option<Noun>,

    /// Files or URLs to queue; shorthand for `queue add`. Use `--` before a
    /// target named `queue`, `player`, `schema` or `describe`: after a flag,
    /// such a name is read as a command.
    #[arg(value_name = "TARGET")]
    pub(crate) targets: Vec<OsString>,
}

/// The CLI Standard §3 global flags, plus Rendezvous' own.
#[derive(Debug, Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field per CLI Standard boolean flag"
)]
pub(crate) struct Global {
    /// Alias for `--format json`.
    #[arg(long, global = true)]
    pub(crate) json: bool,

    /// Output format: json, jsonl, yaml, csv, explore (schema also takes
    /// anthropic, openai, gemini, mcp).
    #[arg(long, global = true, value_name = "FMT")]
    pub(crate) format: Option<String>,

    /// Alias for `--format explore`: browse the result in a table.
    #[arg(short = 'E', global = true, conflicts_with_all = ["json", "format"])]
    pub(crate) explore: bool,

    /// Restrict output records to these comma-separated fields.
    #[arg(long, global = true, value_delimiter = ',', value_name = "FIELDS")]
    pub(crate) fields: Option<Vec<String>>,

    /// Show what would happen without doing it.
    #[arg(long, global = true)]
    pub(crate) dry_run: bool,

    /// Show every diagnostic, including `[INFO]` narration.
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    pub(crate) verbose: bool,

    /// Show errors only.
    #[arg(short, long, global = true)]
    pub(crate) quiet: bool,

    /// Disable color (same as `--color never`).
    #[arg(long, global = true)]
    pub(crate) no_color: bool,

    /// When to color diagnostics.
    #[arg(long, global = true, value_enum, value_name = "WHEN")]
    pub(crate) color: Option<ColorWhen>,

    /// Accepted for CLI Standard parity; Rendezvous never renders relative time.
    #[arg(long, global = true)]
    pub(crate) absolute_time: bool,

    /// NUL-delimit list output (human mode), for `xargs -0`.
    #[arg(short = '0', long, global = true)]
    pub(crate) print0: bool,

    /// Confirm destructive actions without prompting.
    #[arg(long, global = true, visible_alias = "force")]
    pub(crate) yes: bool,

    /// Print version, maintainer and project URL.
    #[arg(long, global = true)]
    pub(crate) version: bool,

    /// Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`).
    #[arg(long, global = true)]
    pub(crate) accessible: bool,

    /// Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`,
    /// `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv.
    #[arg(long, global = true, env = "RENDEZVOUS_SOCKET", value_name = "PATH")]
    pub(crate) socket: Option<PathBuf>,

    /// How long to wait for the launch lock and a new player's socket
    /// (ISO 8601 duration, at most PT60S).
    #[arg(long, global = true, value_name = "DURATION", default_value = "PT5S")]
    pub(crate) launch_timeout: String,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Noun {
    /// The player's playlist.
    Queue {
        #[command(subcommand)]
        verb: QueueVerb,
    },
    /// The player process.
    Player {
        #[command(subcommand)]
        verb: PlayerVerb,
    },
    /// JSON Schema of every command, for tools and LLM function calling.
    #[command(after_help = SCHEMA_HELP)]
    Schema {
        /// Limit to one noun.
        noun: Option<String>,
        /// Limit to one verb of that noun.
        verb: Option<String>,
    },
    /// Capability manifest and the detected output profile.
    #[command(after_help = DESCRIBE_HELP)]
    Describe,
}

#[derive(Debug, Subcommand)]
pub(crate) enum QueueVerb {
    /// Queue files or URLs into the running player, or start one.
    #[command(after_help = ADD_HELP)]
    Add(AddArgs),
    /// List the running player's playlist.
    #[command(after_help = LIST_HELP)]
    List,
    /// Remove entries by index. Destructive.
    #[command(after_help = REMOVE_HELP)]
    Remove {
        /// 0-based indices, as `queue list` shows them.
        #[arg(value_name = "INDEX", required = true)]
        indices: Vec<usize>,
    },
    /// Remove every entry except the one playing. Destructive.
    #[command(after_help = CLEAR_HELP)]
    Clear,
}

#[derive(Debug, Subcommand)]
pub(crate) enum PlayerVerb {
    /// Whether a player is running, its socket, version and queue length.
    #[command(after_help = STATUS_HELP)]
    Status,
    /// Make sure a player is running, starting an empty one if needed.
    #[command(after_help = START_HELP)]
    Start,
    /// Stop the running player; its playlist is lost. Destructive.
    #[command(after_help = QUIT_HELP)]
    Quit,
}

#[derive(Debug, Args)]
pub(crate) struct AddArgs {
    /// Where the targets go in the playlist.
    #[arg(long, value_enum, default_value_t = Mode::Append)]
    pub(crate) mode: Mode,

    /// Fail when any local target is missing, instead of skipping it.
    #[arg(long)]
    pub(crate) strict: bool,

    /// Files or URLs to queue.
    #[arg(value_name = "TARGET", required = true)]
    pub(crate) targets: Vec<OsString>,
}

/// Placement in the playlist; each maps to an mpv `loadfile` flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Mode {
    /// After the last entry; start playing if idle (`append-play`).
    Append,
    /// Right after the current entry (`insert-next-play`).
    Next,
    /// Discard the playlist and play these (`replace`). Destructive.
    Replace,
}

impl Mode {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Append => "append",
            Self::Next => "next",
            Self::Replace => "replace",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn definition_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn every_command_help_carries_the_footer() {
        for help in [
            ROOT_HELP,
            ADD_HELP,
            LIST_HELP,
            REMOVE_HELP,
            CLEAR_HELP,
            QUIT_HELP,
            START_HELP,
            STATUS_HELP,
            SCHEMA_HELP,
            DESCRIBE_HELP,
        ] {
            assert!(help.ends_with(FOOTER));
        }
    }

    #[test]
    fn bare_targets_are_the_shorthand() {
        let cli = Cli::try_parse_from(["rendezvous", "a.mkv", "b.mkv"]).ok();
        assert!(cli.is_some_and(|c| c.command.is_none() && c.targets.len() == 2));
    }

    #[test]
    fn global_flags_may_precede_the_subcommand() {
        for args in [
            &["--quiet", "queue", "add", "--", "a.mkv"][..],
            &["--quiet", "player", "start"],
            &["--json", "queue", "list"],
            &["--format", "json", "queue", "list"],
            &["--accessible", "--dry-run", "player", "status"],
        ] {
            let cli = Cli::try_parse_from(["rendezvous"].iter().chain(args));
            assert!(
                cli.is_ok_and(|c| c.command.is_some() && c.targets.is_empty()),
                "{args:?}"
            );
        }
    }

    #[test]
    fn global_flags_keep_the_shorthand() {
        for (args, targets) in [
            (&["--quiet", "a.mkv"][..], &["a.mkv"][..]),
            (&["--quiet", "--", "queue"], &["queue"]),
            (&["a.mkv", "queue"], &["a.mkv", "queue"]),
        ] {
            let cli = Cli::try_parse_from(["rendezvous"].iter().chain(args)).ok();
            assert!(
                cli.is_some_and(|c| c.command.is_none()
                    && c.targets == targets.iter().map(OsString::from).collect::<Vec<_>>()),
                "{args:?}"
            );
        }
    }

    /// A reserved name after a flag is a command, even after a file: it
    /// fails loudly rather than queueing. `--` makes it a target.
    #[test]
    fn a_flag_before_a_reserved_name_needs_the_double_dash() {
        let bare = Cli::try_parse_from(["rendezvous", "a.mkv", "--json", "queue"]).err();
        assert!(bare.is_some());
        let cli = Cli::try_parse_from(["rendezvous", "--json", "--", "a.mkv", "queue"]).ok();
        assert!(cli.is_some_and(|c| c.command.is_none() && c.targets.len() == 2));
    }

    #[test]
    fn double_dash_frees_reserved_names() {
        let cli = Cli::try_parse_from(["rendezvous", "--", "queue"]).ok();
        assert!(cli.is_some_and(|c| c.command.is_none() && c.targets == [OsString::from("queue")]));
    }
}

/// Shell completions are generated from this definition into
/// `data/completions/` by a test, so the binary carries no generator.
/// `RENDEZVOUS_UPDATE_COMPLETIONS=1 cargo test completions` rewrites them;
/// otherwise the test fails when a committed file is out of date.
#[cfg(test)]
mod completions {
    use super::Cli;
    use clap::CommandFactory;
    use clap_complete::{Generator, Shell};
    use std::path::Path;

    fn render(generator: impl Generator) -> String {
        let mut cmd = Cli::command();
        let mut buf = Vec::new();
        clap_complete::generate(generator, &mut cmd, "rendezvous", &mut buf);
        String::from_utf8(buf).unwrap_or_default()
    }

    #[test]
    fn completions_are_current() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/completions");
        let files = [
            ("rendezvous.bash", render(Shell::Bash)),
            ("_rendezvous", render(Shell::Zsh)),
            ("rendezvous.fish", render(Shell::Fish)),
            ("rendezvous.elv", render(Shell::Elvish)),
            ("_rendezvous.ps1", render(Shell::PowerShell)),
            ("rendezvous.nu", render(clap_complete_nushell::Nushell)),
        ];
        let update = std::env::var_os("RENDEZVOUS_UPDATE_COMPLETIONS").is_some();
        for (name, text) in files {
            assert!(!text.is_empty(), "{name} rendered empty");
            let path = dir.join(name);
            if update {
                let written =
                    std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, &text));
                assert!(written.is_ok(), "cannot write {name}: {written:?}");
            }
            let committed = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                committed == text,
                "{name} is out of date: RENDEZVOUS_UPDATE_COMPLETIONS=1 cargo test completions"
            );
        }
    }
}
