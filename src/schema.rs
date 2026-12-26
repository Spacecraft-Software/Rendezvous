// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `rendezvous schema` and `rendezvous describe`.
//!
//! The command table below is the single description of the public surface;
//! both commands render from it, and a test checks it against clap's tree.

use std::io::Write;

use serde_json::{Map, Value, json};

use crate::error::{ALL_CODES, AppError, ErrorCode};
use crate::output::{Format, Output, SchemaFlavor, Severity, TOOL, VERSION, WEBSITE};

/// One command of the public surface.
#[derive(Debug)]
struct CommandSpec {
    noun: &'static str,
    verb: Option<&'static str>,
    description: &'static str,
    parameters: fn() -> Value,
    output: fn() -> Value,
    exit_codes: &'static [u8],
    examples: &'static [(&'static str, &'static str)],
    dry_run: bool,
    idempotent: bool,
    destructive: bool,
}

impl CommandSpec {
    fn name(&self) -> String {
        match self.verb {
            Some(v) => format!("{TOOL} {} {v}", self.noun),
            None => format!("{TOOL} {}", self.noun),
        }
    }

    fn function_name(&self) -> String {
        self.name().replace(' ', "_")
    }
}

fn target_record_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "target": { "type": "string", "description": "As given" },
            "resolved": { "type": "string", "description": "Absolute path, or the URL unchanged" },
            "kind": { "type": "string", "enum": ["file", "url"] },
            "action": { "type": "string", "enum": ["queued", "skipped", "failed", "would_queue"] },
            "reason": { "type": "string" }
        },
        "required": ["target", "resolved", "kind", "action"]
    })
}

fn removal_output_schema(actions: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": {
            "socket": { "type": "string" },
            "socket_source": { "type": "string" },
            "action": { "type": "string", "enum": actions },
            "removed": { "type": "integer", "description": "Entries actually removed" },
            "kept": { "description": "queue clear: the playing entry, which stays; null if none" },
            "entries": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "index": { "type": "integer" },
                        "target": { "type": "string" },
                        "title": { "type": "string" },
                        "current": { "type": "boolean" },
                        "playing": { "type": "boolean" },
                        "id": { "type": "integer" },
                        "action": { "type": "string", "enum": ["removed", "skipped", "failed", "would_remove"] },
                        "reason": { "type": "string" }
                    },
                    "required": ["index", "target", "action"]
                }
            }
        },
        "required": ["socket", "socket_source", "action", "removed", "entries"]
    })
}

const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        noun: "queue",
        verb: Some("add"),
        description: "Queue files or URLs into the running mpv, or start one (shares umpv's socket).",
        parameters: || {
            json!({
                "type": "object",
                "properties": {
                    "targets": {
                        "type": "array",
                        "items": { "type": "string" },
                        "minItems": 1,
                        "description": "Files or URLs; local files become absolute paths"
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["append", "next", "replace"],
                        "default": "append",
                        "description": "append: after the last entry; next: after the current one; replace: discard the playlist (destructive, needs --yes)"
                    },
                    "strict": {
                        "type": "boolean",
                        "default": false,
                        "description": "Fail when any local target is missing instead of skipping it"
                    }
                },
                "required": ["targets"]
            })
        },
        output: || {
            json!({
                "type": "object",
                "properties": {
                    "player": { "type": "string", "enum": ["joined", "launched", "would_join", "would_launch"] },
                    "socket": { "type": "string" },
                    "socket_source": { "type": "string" },
                    "mode": { "type": "string", "enum": ["append", "next", "replace"] },
                    "pid": { "type": "integer", "description": "Present when mpv was launched" },
                    "targets": { "type": "array", "items": target_record_schema() }
                },
                "required": ["player", "socket", "socket_source", "mode", "targets"]
            })
        },
        exit_codes: &[0, 2, 3, 4, 5, 6, 7],
        examples: &[
            (
                "rendezvous queue add -- film.mkv",
                "Queue a file, starting a player if none runs",
            ),
            (
                "rendezvous queue add --json --mode next -- a.mkv b.mkv",
                "Play two files after the current one; JSON result",
            ),
            (
                "rendezvous queue add --mode replace --yes --json -- a.mkv",
                "Replace the playlist without prompting",
            ),
        ],
        dry_run: true,
        idempotent: false,
        destructive: false,
    },
    CommandSpec {
        noun: "queue",
        verb: Some("list"),
        description: "List the running player's playlist.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || {
            json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "index": { "type": "integer", "description": "0-based, as mpv counts" },
                        "target": { "type": "string" },
                        "title": { "type": "string" },
                        "current": { "type": "boolean" },
                        "playing": { "type": "boolean" },
                        "id": { "type": "integer", "description": "mpv's playlist entry id" }
                    },
                    "required": ["index", "target", "current", "playing"]
                }
            })
        },
        exit_codes: &[0, 3, 4, 7],
        examples: &[
            (
                "rendezvous queue list",
                "Tab-separated: index, current marker, target",
            ),
            (
                "rendezvous queue list --json --fields index,target",
                "Only two fields per entry",
            ),
        ],
        dry_run: false,
        idempotent: true,
        destructive: false,
    },
    CommandSpec {
        noun: "queue",
        verb: Some("remove"),
        description: "Remove playlist entries by their queue list index. Destructive: needs --yes.",
        parameters: || {
            json!({
                "type": "object",
                "properties": {
                    "indices": {
                        "type": "array",
                        "items": { "type": "integer", "minimum": 0 },
                        "minItems": 1,
                        "description": "0-based indices from queue list; entries are re-found by mpv id before removal"
                    }
                },
                "required": ["indices"]
            })
        },
        output: || removal_output_schema(&["removed", "would_remove"]),
        exit_codes: &[0, 2, 3, 4, 7],
        examples: &[
            ("rendezvous queue remove --yes 3", "Remove the fourth entry"),
            (
                "rendezvous queue remove --dry-run --json 1 2",
                "Show what would be removed; JSON result",
            ),
        ],
        dry_run: true,
        idempotent: false,
        destructive: true,
    },
    CommandSpec {
        noun: "queue",
        verb: Some("clear"),
        description: "Remove every playlist entry except the one playing. Destructive: needs --yes.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || removal_output_schema(&["cleared", "would_clear", "nothing_to_clear"]),
        exit_codes: &[0, 2, 3, 4, 7],
        examples: &[
            (
                "rendezvous queue clear --yes",
                "Keep only the playing entry",
            ),
            (
                "rendezvous queue clear --dry-run --json",
                "Show what would be removed; JSON result",
            ),
        ],
        dry_run: true,
        idempotent: true,
        destructive: true,
    },
    CommandSpec {
        noun: "player",
        verb: Some("status"),
        description: "Report whether a player is running, its socket, version and queue length.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || {
            json!({
                "type": "object",
                "properties": {
                    "running": { "type": "boolean" },
                    "socket": { "type": "string" },
                    "socket_source": { "type": "string" },
                    "shared_with_umpv": { "type": "boolean" },
                    "socket_state": { "type": "string", "enum": ["absent", "listening", "stale"] },
                    "pid": { "type": "integer" },
                    "mpv_version": { "type": "string" },
                    "playlist_count": { "type": "integer" },
                    "current": { "type": "string" }
                },
                "required": ["running", "socket", "socket_source", "shared_with_umpv", "socket_state"]
            })
        },
        exit_codes: &[0, 4, 7],
        examples: &[
            ("rendezvous player status", "key: value lines"),
            ("rendezvous player status --json", "The same as JSON"),
        ],
        dry_run: false,
        idempotent: true,
        destructive: false,
    },
    CommandSpec {
        noun: "player",
        verb: Some("start"),
        description: "Make sure a player is running: start an empty one when none listens (umpv with no files), else do nothing.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || {
            json!({
                "type": "object",
                "properties": {
                    "socket": { "type": "string" },
                    "socket_source": { "type": "string" },
                    "action": { "type": "string", "enum": ["started", "already_running", "would_start"] },
                    "pid": { "type": "integer", "description": "The new player's, when started" },
                    "stale_removed": { "type": "boolean" }
                },
                "required": ["socket", "socket_source", "action"]
            })
        },
        exit_codes: &[0, 4, 5, 6, 7],
        examples: &[
            (
                "rendezvous player start",
                "Start an empty player if none runs",
            ),
            ("rendezvous player start --json", "The same; JSON result"),
        ],
        dry_run: true,
        idempotent: true,
        destructive: false,
    },
    CommandSpec {
        noun: "player",
        verb: Some("quit"),
        description: "Stop the running player; its playlist is lost. Destructive: needs --yes. Succeeds when none runs.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || {
            json!({
                "type": "object",
                "properties": {
                    "socket": { "type": "string" },
                    "socket_source": { "type": "string" },
                    "action": { "type": "string", "enum": ["quit", "would_quit", "not_running"] },
                    "pid": { "type": "integer" },
                    "playlist_count": { "type": "integer", "description": "Entries dropped (or that would be)" }
                },
                "required": ["socket", "socket_source", "action"]
            })
        },
        exit_codes: &[0, 2, 4, 7],
        examples: &[
            ("rendezvous player quit --yes", "Stop the player"),
            (
                "rendezvous player quit --dry-run --json",
                "Show which player would stop; JSON result",
            ),
        ],
        dry_run: true,
        idempotent: true,
        destructive: true,
    },
    CommandSpec {
        noun: "schema",
        verb: None,
        description: "Emit the JSON Schema of every command, optionally wrapped for an LLM provider.",
        parameters: || {
            json!({
                "type": "object",
                "properties": {
                    "noun": { "type": "string", "enum": ["queue", "player", "schema", "describe"] },
                    "verb": { "type": "string" }
                }
            })
        },
        output: || json!({ "type": "object" }),
        exit_codes: &[0, 2, 3],
        examples: &[
            ("rendezvous schema", "Every command"),
            ("rendezvous schema queue add --json", "One command"),
            (
                "rendezvous schema --format anthropic",
                "Anthropic tool definitions",
            ),
        ],
        dry_run: false,
        idempotent: true,
        destructive: false,
    },
    CommandSpec {
        noun: "describe",
        verb: None,
        description: "Emit the capability manifest and the detected output profile.",
        parameters: || json!({ "type": "object", "properties": {} }),
        output: || json!({ "type": "object" }),
        exit_codes: &[0],
        examples: &[
            ("rendezvous describe", "Manifest"),
            ("rendezvous describe --json", "Manifest as JSON"),
        ],
        dry_run: false,
        idempotent: true,
        destructive: false,
    },
];

/// Diagnostic codes (non-error severities), documented with the error codes.
const DIAGNOSTIC_CODES: &[(&str, &str, &str)] = &[
    (
        "TARGET_MISSING",
        "warn",
        "a local target does not exist and was skipped",
    ),
    (
        "TARGET_REJECTED",
        "warn",
        "mpv refused one target of the batch",
    ),
    (
        "REPLACE_DOWNGRADED",
        "warn",
        "a player started concurrently; --mode replace appended instead",
    ),
    (
        "TUI_FALLBACK",
        "warn",
        "--format explore cannot open here (agent, CI, TERM=dumb, no terminal, accessible mode or a build without the tui feature); JSON was emitted",
    ),
    (
        "QUEUED",
        "ok",
        "targets were queued or a player was launched",
    ),
    (
        "STALE_SOCKET_REMOVED",
        "info",
        "a stale socket we own was removed before launching",
    ),
    (
        "THEME_FALLTHROUGH",
        "info",
        "SPACECRAFT_THEME named a theme rendezvous does not carry",
    ),
];

fn exit_code_map(codes: &[u8]) -> Value {
    let mut map = Map::new();
    for &code in codes {
        let text = match code {
            0 => "SUCCESS".to_owned(),
            _ => ALL_CODES
                .iter()
                .filter(|c| c.exit_code() == code)
                .map(|c| format!("{} — {}", c.as_str(), c.meaning()))
                .collect::<Vec<_>>()
                .join("; "),
        };
        map.insert(code.to_string(), text.into());
    }
    Value::Object(map)
}

fn command_schema(spec: &CommandSpec) -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "command": spec.name(),
        "description": spec.description,
        "parameters": (spec.parameters)(),
        "output_schema": {
            "type": "object",
            "properties": {
                "metadata": { "type": "object" },
                "data": (spec.output)()
            }
        },
        "exit_codes": exit_code_map(spec.exit_codes),
        "examples": spec.examples.iter().map(|(c, d)| json!({ "command": c, "description": d })).collect::<Vec<_>>(),
        "supports_json": true,
        "supports_dry_run": spec.dry_run,
        "idempotent": spec.idempotent,
        "destructive": spec.destructive,
    })
}

fn provider_tool(spec: &CommandSpec, flavor: SchemaFlavor) -> Value {
    let name = spec.function_name();
    let params = (spec.parameters)();
    match flavor {
        SchemaFlavor::Anthropic => {
            json!({ "name": name, "description": spec.description, "input_schema": params })
        }
        SchemaFlavor::OpenAi => json!({
            "type": "function",
            "function": { "name": name, "description": spec.description, "parameters": params }
        }),
        SchemaFlavor::Gemini => {
            json!({ "name": name, "description": spec.description, "parameters": params })
        }
        SchemaFlavor::Mcp => {
            json!({ "name": name, "description": spec.description, "inputSchema": params })
        }
        SchemaFlavor::Raw => command_schema(spec),
    }
}

/// `rendezvous schema [noun [verb]]`.
pub(crate) fn schema(out: &Output, noun: Option<&str>, verb: Option<&str>) -> Result<(), AppError> {
    let selected: Vec<&CommandSpec> = COMMANDS
        .iter()
        .filter(|c| noun.is_none_or(|n| n == c.noun))
        .filter(|c| verb.is_none_or(|v| c.verb == Some(v)))
        .collect();
    if selected.is_empty() {
        let asked = [noun, verb]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        return Err(AppError::new(
            ErrorCode::NotFound,
            format!("no command `{}`", crate::error::sanitize(&asked)),
            "rendezvous describe --json",
        ));
    }
    let doc = if out.flavor == SchemaFlavor::Raw {
        let mut errors = Map::new();
        for c in ALL_CODES {
            errors.insert(
                c.as_str().into(),
                json!({ "exit_code": c.exit_code(), "meaning": c.meaning() }),
            );
        }
        let diagnostics: Map<String, Value> = DIAGNOSTIC_CODES
            .iter()
            .map(|(code, sev, meaning)| {
                (
                    (*code).to_owned(),
                    json!({ "severity": sev, "meaning": meaning }),
                )
            })
            .collect();
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "tool": TOOL,
            "version": VERSION,
            "commands": selected.iter().map(|c| command_schema(c)).collect::<Vec<_>>(),
            "error_codes": errors,
            "diagnostic_codes": diagnostics,
            "error_extension_fields": {
                "accepted": "array of accepted values (INVALID_ARGUMENT, unknown format)",
                "available": "array of valid field names (INVALID_ARGUMENT, unknown --fields entry)",
                "missing": "array of missing paths (NOT_FOUND under --strict)",
                "owner_uid": "integer uid owning a refused socket or lock (PERMISSION_DENIED)",
                "pid": "integer mpv pid (LAUNCH_FAILED)",
                "targets": "array of target records (IPC_FAILED when every target was rejected)"
            }
        })
    } else {
        Value::Array(
            selected
                .iter()
                .map(|c| provider_tool(c, out.flavor))
                .collect(),
        )
    };
    write_document(out, &doc)
}

/// `rendezvous describe`.
pub(crate) fn describe(out: &Output) -> Result<(), AppError> {
    let doc = json!({
        "tool": TOOL,
        "version": VERSION,
        "description": "Join the running mpv or launch one: a single-instance mpv launcher beside umpv",
        "license": "GPL-3.0-or-later",
        "homepage": WEBSITE,
        "commands": COMMANDS.iter().map(|c| json!({
            "name": c.name(),
            "description": c.description,
            "supports_json": true,
            "supports_dry_run": c.dry_run,
            "idempotent": c.idempotent,
            "destructive": c.destructive,
        })).collect::<Vec<_>>(),
        "shorthand": "rendezvous [--] <target>... is `rendezvous queue add <target>...` (human use only)",
        "global_flags": [
            "--json", "--format", "--fields", "--dry-run", "--verbose", "--quiet",
            "--no-color", "--color", "--help", "--version", "--absolute-time",
            "--print0", "-E", "--yes", "--force", "--accessible", "--socket", "--launch-timeout"
        ],
        "output_formats": ["json", "jsonl", "yaml", "csv", "explore"],
        "explore_available": cfg!(feature = "tui"),
        "mcp_available": false,
        "schema_command": "rendezvous schema",
        "context_files": ["AGENTS.md", "SKILL.md", "CONTRIBUTING.md"],
        "environment": ["MPV", "RENDEZVOUS_SOCKET", "UMPV_SOCKET_DIR", "XDG_RUNTIME_DIR", "HOME", "TMPDIR", "SPACECRAFT_A11Y", "SPACECRAFT_THEME", "NO_COLOR", "FORCE_COLOR"],
        "profile": {
            "output": out.format.as_str(),
            "agent": out.agent,
            "ci": out.ci,
            "interactive": out.interactive,
            "color": out.theme.is_some(),
            "theme": out.theme_slug,
            "accessible": out.accessible,
            "severity_floor": severity_name(out.floor),
        }
    });
    write_document(out, &doc)
}

const fn severity_name(s: Severity) -> &'static str {
    s.as_str()
}

/// `schema` and `describe` emit a bare document (not the data envelope):
/// compact when piped, indented on a terminal or in human mode.
fn write_document(out: &Output, doc: &Value) -> Result<(), AppError> {
    let text = if out.stdout_tty || out.format == Format::Human {
        serde_json::to_string_pretty(doc)
    } else {
        serde_json::to_string(doc)
    }
    .map_err(|e| {
        AppError::new(
            ErrorCode::InternalError,
            format!("cannot serialize: {e}"),
            "rendezvous --version",
        )
    })?;
    let mut stdout = std::io::stdout().lock();
    match writeln!(stdout, "{text}").and_then(|()| stdout.flush()) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(AppError::new(
            ErrorCode::InternalError,
            format!("could not write to stdout: {e}"),
            "rendezvous describe --json",
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::CommandFactory;

    /// The table and clap's tree describe the same commands.
    #[test]
    fn table_matches_clap() {
        let cli = Cli::command();
        for spec in COMMANDS {
            let noun = cli.find_subcommand(spec.noun);
            assert!(noun.is_some(), "missing noun {}", spec.noun);
            if let (Some(noun), Some(verb)) = (noun, spec.verb) {
                assert!(
                    noun.find_subcommand(verb).is_some(),
                    "missing {} {verb}",
                    spec.noun
                );
            }
        }
        let verbs: usize = cli
            .get_subcommands()
            .map(|n| {
                n.get_subcommands()
                    .filter(|s| s.get_name() != "help")
                    .count()
                    .max(1)
            })
            .sum();
        assert_eq!(verbs, COMMANDS.len());
    }

    #[test]
    fn every_command_has_a_json_example() {
        for spec in COMMANDS {
            assert!(spec.examples.len() >= 2, "{}", spec.name());
            assert!(
                spec.examples.iter().any(|(c, _)| c.contains("--json")),
                "{}",
                spec.name()
            );
        }
    }

    #[test]
    fn declared_exit_codes_exist() {
        for spec in COMMANDS {
            for &code in spec.exit_codes {
                assert!(code == 0 || ALL_CODES.iter().any(|c| c.exit_code() == code));
            }
        }
    }
}
