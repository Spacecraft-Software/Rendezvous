// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rendezvous — join the running mpv or launch one.
//!
//! A single-instance launcher for mpv that sits beside mpv's own `umpv`: it
//! shares umpv's socket, so both tools feed the same player. See `PRD.md`.

mod cli;
mod commands;
mod control;
mod error;
mod ipc;
mod launch;
mod output;
mod schema;
mod socket;
mod target;
mod theme;
#[cfg(feature = "tui")]
mod tui;

use std::ffi::OsString;
use std::io::IsTerminal;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use clap::error::ErrorKind;

use crate::cli::{Cli, Mode, Noun, PlayerVerb, QueueVerb};
use crate::commands::Ctx;
use crate::error::{AppError, ErrorCode, sanitize};
use crate::output::{Inputs, Output, Severity};

/// Longest accepted `--launch-timeout`. A player that needs more than a
/// minute to open its socket is broken, and a longer wait would leave a
/// desktop launch hanging invisibly.
const MAX_LAUNCH_TIMEOUT: Duration = Duration::from_secs(60);

fn main() -> ExitCode {
    // Panics are reported as a structured INTERNAL_ERROR below, never as
    // the default unstructured message.
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<OsString> = std::env::args_os().collect();
    let command = command_line(&args);
    match std::panic::catch_unwind(|| run(&args, &command)) {
        Ok(code) => code,
        Err(_panic) => {
            let err = AppError::new(
                ErrorCode::InternalError,
                "rendezvous hit an internal error",
                "rendezvous --version --json",
            );
            Output::fallback(prescan_machine(&args), command).error(&err);
            ExitCode::from(err.code.exit_code())
        }
    }
}

/// The invocation as one sanitized line, for `metadata.command` and hints.
fn command_line(args: &[OsString]) -> String {
    std::iter::once("rendezvous".to_owned())
        .chain(args.iter().skip(1).map(|a| sanitize(&a.to_string_lossy())))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Best guess at machine mode before flags are parsed (for parse errors).
fn prescan_machine(args: &[OsString]) -> bool {
    let flagged = args.iter().skip(1).any(|a| {
        let a = a.to_string_lossy();
        a == "--json" || a.starts_with("--format")
    });
    flagged
        || output::agent_env()
        || std::env::var_os("CI")
            .is_some_and(|v| !(v.is_empty() || v == "0" || v.eq_ignore_ascii_case("false")))
        || !std::io::stdout().is_terminal()
}

fn run(args: &[OsString], command: &str) -> ExitCode {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => return parse_failure(&e, args, command),
    };
    let g = &cli.global;
    let inputs = Inputs {
        json: g.json,
        format: if g.explore {
            Some("explore".to_owned())
        } else {
            g.format.clone()
        },
        allow_schema_flavor: matches!(cli.command, Some(Noun::Schema { .. })),
        verbose: g.verbose,
        quiet: g.quiet,
        no_color: g.no_color,
        color: g.color,
        accessible: g.accessible,
    };
    let (mut out, notes) = match Output::resolve(&inputs, command.to_owned()) {
        Ok(resolved) => resolved,
        Err(e) => {
            Output::fallback(prescan_machine(args), command.to_owned()).error(&e);
            return ExitCode::from(e.code.exit_code());
        }
    };
    out.fields.clone_from(&g.fields);
    out.print0 = g.print0;
    for (severity, code, message, hint) in &notes {
        out.diag(*severity, code, message, hint.as_deref());
    }
    let socket_from_flag = args.iter().any(|a| {
        let a = a.to_string_lossy();
        a == "--socket" || a.starts_with("--socket=")
    });
    match dispatch(&cli, &out, socket_from_flag) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            out.error(&e);
            ExitCode::from(e.code.exit_code())
        }
    }
}

fn dispatch(cli: &Cli, out: &Output, socket_from_flag: bool) -> Result<(), AppError> {
    let g = &cli.global;
    // clap accepts `FILE --json player status`; running the subcommand would
    // drop FILE without a word.
    if cli.command.is_some() && !cli.targets.is_empty() {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            "targets cannot be combined with a subcommand",
            "rendezvous queue add --help",
        ));
    }
    if g.version {
        return commands::version(out);
    }
    let ctx = || -> Result<Ctx<'_>, AppError> {
        let source = if socket_from_flag {
            "--socket"
        } else {
            "RENDEZVOUS_SOCKET"
        };
        let sock = socket::resolve(g.socket.clone(), source)?;
        out.diag(
            Severity::Info,
            "SOCKET_RESOLVED",
            &format!("socket `{}` (from {})", sock.display(), sock.source),
            None,
        );
        Ok(Ctx {
            out,
            sock,
            launch_timeout: parse_timeout(&g.launch_timeout)?,
            dry_run: g.dry_run,
            yes: g.yes,
        })
    };
    match &cli.command {
        Some(Noun::Schema { noun, verb }) => schema::schema(out, noun.as_deref(), verb.as_deref()),
        Some(Noun::Describe) => schema::describe(out),
        Some(Noun::Queue {
            verb: QueueVerb::Add(a),
        }) => commands::queue_add(&ctx()?, a.mode, a.strict, &a.targets),
        Some(Noun::Queue {
            verb: QueueVerb::List,
        }) => commands::queue_list(&ctx()?),
        Some(Noun::Queue {
            verb: QueueVerb::Remove { indices },
        }) => control::queue_remove(&ctx()?, indices),
        Some(Noun::Queue {
            verb: QueueVerb::Clear,
        }) => control::queue_clear(&ctx()?),
        Some(Noun::Player {
            verb: PlayerVerb::Status,
        }) => commands::player_status(&ctx()?),
        Some(Noun::Player {
            verb: PlayerVerb::Quit,
        }) => control::player_quit(&ctx()?),
        Some(Noun::Player {
            verb: PlayerVerb::Start,
        }) => control::player_start(&ctx()?),
        None => commands::queue_add(&ctx()?, Mode::Append, false, &cli.targets),
    }
}

/// Parses `--launch-timeout` as an ISO 8601 duration in (0, 60 s].
fn parse_timeout(text: &str) -> Result<Duration, AppError> {
    let invalid = || {
        AppError::new(
            ErrorCode::InvalidArgument,
            format!(
                "`--launch-timeout` `{}` is not an ISO 8601 duration between PT0S and PT60S",
                sanitize(text)
            ),
            "rendezvous --launch-timeout PT5S queue add -- <target>",
        )
    };
    let signed: jiff::SignedDuration = text.parse().map_err(|_parse| invalid())?;
    let duration = Duration::try_from(signed).map_err(|_negative| invalid())?;
    if duration.is_zero() || duration > MAX_LAUNCH_TIMEOUT {
        return Err(invalid());
    }
    Ok(duration)
}

/// Renders a clap failure: help and version go to stdout with exit 0;
/// everything else becomes a structured usage error (exit 2).
fn parse_failure(e: &clap::Error, args: &[OsString], command: &str) -> ExitCode {
    match e.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let _printed = e.print();
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let machine = prescan_machine(args);
    let code = match e.kind() {
        ErrorKind::MissingRequiredArgument
        | ErrorKind::MissingSubcommand
        | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => ErrorCode::MissingArgument,
        _ => ErrorCode::InvalidArgument,
    };
    if !machine && e.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
        let _printed = e.print();
    }
    let rendered = e.to_string();
    let first = rendered.lines().next().unwrap_or("invalid arguments");
    let message = first.strip_prefix("error: ").unwrap_or(first);
    let message = if message.trim().is_empty()
        || e.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    {
        "a subcommand is required".to_owned()
    } else {
        message.replace('\'', "`")
    };
    let err = AppError::new(code, message, help_hint(args));
    Output::fallback(machine, command.to_owned()).error(&err);
    ExitCode::from(err.code.exit_code())
}

/// `rendezvous [noun [verb]] --help` for the deepest command named in argv.
fn help_hint(args: &[OsString]) -> String {
    let mut path = vec!["rendezvous"];
    let words: Vec<String> = args
        .iter()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let nouns = ["queue", "player", "schema", "describe"];
    if let Some(noun) = words.iter().find(|w| nouns.contains(&w.as_str())) {
        path.push(noun);
        let verbs = ["add", "list", "remove", "clear", "status", "start", "quit"];
        if let Some(verb) = words.iter().find(|w| verbs.contains(&w.as_str())) {
            path.push(verb);
        }
    }
    format!("{} --help", path.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_bounds() {
        assert_eq!(parse_timeout("PT5S").ok(), Some(Duration::from_secs(5)));
        assert_eq!(
            parse_timeout("PT0.5S").ok(),
            Some(Duration::from_millis(500))
        );
        parse_timeout("PT0S").unwrap_err();
        parse_timeout("PT2M").unwrap_err();
        parse_timeout("-PT1S").unwrap_err();
        parse_timeout("five").unwrap_err();
    }

    #[test]
    fn help_hint_follows_the_command_path() {
        let args: Vec<OsString> = ["rendezvous", "queue", "add", "--bogus"]
            .map(OsString::from)
            .to_vec();
        assert_eq!(help_hint(&args), "rendezvous queue add --help");
    }
}
