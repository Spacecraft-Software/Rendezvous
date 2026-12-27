// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Output-mode detection, the JSON envelope, and the stderr diagnostics.
//!
//! stdout carries only the data payload; every other byte goes to stderr as a
//! `[TAG]` line (human mode) or a single-line `error` / `diagnostic` envelope
//! (machine mode). See the CLI Standard's output-modes and diagnostics
//! references.

use std::ffi::OsStr;
use std::io::{self, IsTerminal, Write};

use serde_json::{Map, Value, json};

use crate::error::{AppError, ErrorCode};
use crate::theme::{self, Resolved, Theme, Weight};

/// Project URL, shown in `--help`, `--version` and `describe`.
pub(crate) const WEBSITE: &str = "https://Rendezvous.SpacecraftSoftware.org/";
/// Maintainer line required by Standard §15.
pub(crate) const MAINTAINER: &str = "Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>";
/// Tool name used in the envelope.
pub(crate) const TOOL: &str = "rendezvous";
/// Crate version.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How the data payload is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
    Human,
    Json,
    Jsonl,
    Yaml,
    Csv,
    /// The interactive table (`--format explore`); only chosen when a
    /// terminal, a person and the `tui` feature are all present.
    Explore,
}

impl Format {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Json => "json",
            Self::Jsonl => "jsonl",
            Self::Yaml => "yaml",
            Self::Csv => "csv",
            Self::Explore => "explore",
        }
    }
}

/// Provider wrapping for `rendezvous schema --format <provider>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SchemaFlavor {
    Raw,
    Anthropic,
    OpenAi,
    Gemini,
    Mcp,
}

/// Diagnostic severity, lowest to highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Severity {
    Info,
    Ok,
    Warn,
    Error,
}

impl Severity {
    const fn tag(self) -> &'static str {
        match self {
            Self::Info => "[INFO]",
            Self::Ok => "[OK]",
            Self::Warn => "[WARN]",
            Self::Error => "[ERROR]",
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// Raw inputs to mode detection, gathered once from flags and environment.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors the boolean CLI flags one to one"
)]
pub(crate) struct Inputs {
    pub(crate) json: bool,
    pub(crate) format: Option<String>,
    pub(crate) allow_schema_flavor: bool,
    pub(crate) verbose: bool,
    pub(crate) quiet: bool,
    pub(crate) no_color: bool,
    pub(crate) color: Option<ColorWhen>,
    pub(crate) accessible: bool,
}

/// `--color <when>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum ColorWhen {
    Never,
    Always,
    Auto,
}

/// A diagnostic produced before the output existed: severity, code,
/// message, hint.
pub(crate) type Note = (Severity, &'static str, String, Option<String>);

/// The resolved output behavior for one invocation.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about the environment, not a state machine"
)]
pub(crate) struct Output {
    pub(crate) format: Format,
    pub(crate) flavor: SchemaFlavor,
    pub(crate) floor: Severity,
    pub(crate) agent: bool,
    pub(crate) ci: bool,
    pub(crate) interactive: bool,
    pub(crate) accessible: bool,
    pub(crate) theme: Option<Theme>,
    pub(crate) theme_slug: &'static str,
    pub(crate) stdout_tty: bool,
    pub(crate) command: String,
    pub(crate) invoking_agent: Option<&'static str>,
    pub(crate) fields: Option<Vec<String>>,
    pub(crate) print0: bool,
}

/// True when the variable is set to a non-empty value (presence-based).
fn env_present(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

/// `CI` is the one value-carrying variable: set and not `0` / `false`.
fn ci_truthy() -> bool {
    std::env::var_os("CI")
        .is_some_and(|v| !(v.is_empty() || v == OsStr::new("0") || v.eq_ignore_ascii_case("false")))
}

/// True when agent-mode environment variables are present.
pub(crate) fn agent_env() -> bool {
    env_present("AI_AGENT") || env_present("AGENT")
}

/// Informational harness names; never switch behavior on their own.
fn invoking_agent() -> Option<&'static str> {
    [
        ("CLAUDECODE", "claude-code"),
        ("CURSOR_AGENT", "cursor"),
        ("GEMINI_CLI", "gemini-cli"),
    ]
    .into_iter()
    .find_map(|(var, name)| env_present(var).then_some(name))
}

impl Output {
    /// Applies the CLI Standard §5 cascade. Returns the output plus any
    /// diagnostics produced while resolving (e.g. the explore fallback),
    /// which the caller emits once the output exists.
    pub(crate) fn resolve(inputs: &Inputs, command: String) -> Result<(Self, Vec<Note>), AppError> {
        let mut notes = Vec::new();
        let agent = agent_env();
        let ci = ci_truthy();
        let stdout_tty = io::stdout().is_terminal();

        let mut flavor = SchemaFlavor::Raw;
        let explicit = if inputs.json {
            Some(Format::Json)
        } else if let Some(name) = inputs.format.as_deref() {
            Some(match name {
                "json" => Format::Json,
                "jsonl" => Format::Jsonl,
                "yaml" => Format::Yaml,
                "csv" => Format::Csv,
                "explore" => explore_or_json(inputs, agent, ci, stdout_tty, &command, &mut notes),
                "anthropic" | "openai" | "gemini" | "mcp" if inputs.allow_schema_flavor => {
                    flavor = match name {
                        "anthropic" => SchemaFlavor::Anthropic,
                        "openai" => SchemaFlavor::OpenAi,
                        "gemini" => SchemaFlavor::Gemini,
                        _ => SchemaFlavor::Mcp,
                    };
                    Format::Json
                }
                other => {
                    return Err(AppError::new(
                        ErrorCode::InvalidArgument,
                        format!("unknown output format `{}`", crate::error::sanitize(other)),
                        "rendezvous describe --json",
                    )
                    .with(
                        "accepted",
                        json!(["json", "jsonl", "yaml", "csv", "explore"]),
                    ));
                }
            })
        } else {
            None
        };

        let format = explicit.unwrap_or(if agent || ci || !stdout_tty {
            Format::Json
        } else {
            Format::Human
        });

        let floor = if inputs.quiet {
            Severity::Error
        } else if inputs.verbose {
            Severity::Info
        } else if agent {
            Severity::Warn
        } else {
            Severity::Ok
        };

        let accessible = inputs.accessible || a11y_env();
        let declared = std::env::var("SPACECRAFT_THEME").ok();
        let (resolved, unknown) = theme::resolve(accessible, declared.as_deref());
        if let Some(slug) = unknown {
            notes.push((
                Severity::Info,
                "THEME_FALLTHROUGH",
                format!(
                    "theme `{}` is not carried by rendezvous; using `steelbore`",
                    crate::error::sanitize(&slug)
                ),
                None,
            ));
        }
        let colored = matches!(format, Format::Human | Format::Explore)
            && color_enabled(inputs, io::stderr().is_terminal());
        let (theme, theme_slug) = match resolved {
            Resolved::Color(t) if colored => (Some(t), t.slug),
            Resolved::Color(_) | Resolved::Mono => (None, "steelbore-mono"),
        };

        let interactive = !agent && !ci && io::stdin().is_terminal() && io::stderr().is_terminal();

        Ok((
            Self {
                format,
                flavor,
                floor,
                agent,
                ci,
                interactive,
                accessible,
                theme,
                theme_slug,
                stdout_tty,
                command,
                invoking_agent: invoking_agent(),
                fields: None,
                print0: false,
            },
            notes,
        ))
    }

    /// A minimal output for failures that happen before flags are parsed.
    pub(crate) fn fallback(machine: bool, command: String) -> Self {
        Self {
            format: if machine { Format::Json } else { Format::Human },
            flavor: SchemaFlavor::Raw,
            floor: Severity::Ok,
            agent: agent_env(),
            ci: ci_truthy(),
            interactive: false,
            accessible: false,
            theme: None,
            theme_slug: "steelbore-mono",
            stdout_tty: io::stdout().is_terminal(),
            command,
            invoking_agent: invoking_agent(),
            fields: None,
            print0: false,
        }
    }

    pub(crate) fn machine(&self) -> bool {
        !matches!(self.format, Format::Human | Format::Explore)
    }

    /// Emits a non-error diagnostic if it clears the severity floor.
    pub(crate) fn diag(&self, severity: Severity, code: &str, message: &str, hint: Option<&str>) {
        if severity < self.floor {
            return;
        }
        let line = if self.machine() {
            let mut body = Map::new();
            body.insert("severity".into(), severity.as_str().into());
            body.insert("code".into(), code.into());
            body.insert("message".into(), message.into());
            if let Some(h) = hint {
                body.insert("hint".into(), h.into());
            }
            body.insert("timestamp".into(), now().into());
            body.insert("command".into(), self.command.clone().into());
            let key = if severity == Severity::Error {
                "error"
            } else {
                "diagnostic"
            };
            json!({ key: body }).to_string()
        } else {
            self.human_line(severity, message, hint)
        };
        write_stderr(&line);
    }

    /// Emits the structured error. Errors bypass the severity floor.
    pub(crate) fn error(&self, err: &AppError) {
        let line = if self.machine() {
            let mut body = Map::new();
            body.insert("code".into(), err.code.as_str().into());
            body.insert("exit_code".into(), err.code.exit_code().into());
            body.insert("message".into(), err.message.clone().into());
            body.insert("hint".into(), err.hint.clone().into());
            for (k, v) in err.extra.iter() {
                body.insert(k.clone(), v.clone());
            }
            body.insert("timestamp".into(), now().into());
            body.insert("command".into(), self.command.clone().into());
            json!({ "error": body }).to_string()
        } else {
            self.human_line(Severity::Error, &err.message, Some(&err.hint))
        };
        write_stderr(&line);
    }

    fn human_line(&self, severity: Severity, message: &str, hint: Option<&str>) -> String {
        let tag = severity.tag();
        let (tag, hint_label, hint_text) = match self.theme {
            Some(t) => {
                let (color, weight) = match severity {
                    Severity::Error => (t.error, Weight::Bold),
                    Severity::Warn => (t.warning, Weight::Bold),
                    Severity::Ok => (t.success, Weight::Normal),
                    Severity::Info => (t.structure, Weight::Normal),
                };
                (
                    theme::paint(tag, color, weight),
                    theme::paint("hint:", t.accent, Weight::Normal),
                    hint.map(|h| theme::paint(h, t.accent, Weight::Normal)),
                )
            }
            None => (tag.to_owned(), "hint:".to_owned(), hint.map(str::to_owned)),
        };
        match hint_text {
            Some(h) => format!("{tag} {message}\n  {hint_label} {h}"),
            None => format!("{tag} {message}"),
        }
    }

    /// Writes the data payload in the resolved format.
    ///
    /// `human` renders the human-mode form; it receives the payload after
    /// `--fields` filtering.
    pub(crate) fn data(
        &self,
        payload: Value,
        human: impl FnOnce(&Value, &mut dyn Write) -> io::Result<()>,
    ) -> Result<(), AppError> {
        let payload = match &self.fields {
            Some(fields) => filter_fields(payload, fields)?,
            None => payload,
        };
        let mut out = io::stdout().lock();
        let result = match self.format {
            Format::Human => human(&payload, &mut out),
            Format::Json => {
                let envelope = self.envelope(payload);
                let text = if self.stdout_tty {
                    serde_json::to_string_pretty(&envelope)
                } else {
                    serde_json::to_string(&envelope)
                };
                match text {
                    Ok(t) => writeln!(out, "{t}"),
                    Err(e) => Err(internal(e)),
                }
            }
            Format::Jsonl => match payload {
                Value::Array(items) => items.iter().try_for_each(|item| writeln!(out, "{item}")),
                other => writeln!(out, "{other}"),
            },
            Format::Yaml => {
                let mut text = String::new();
                write_yaml(&self.envelope(payload), 0, &mut text);
                out.write_all(text.as_bytes())
            }
            Format::Csv => out.write_all(to_csv(&payload).as_bytes()),
            Format::Explore => self.explore(payload, &mut out),
        };
        match result.and_then(|()| out.flush()) {
            Ok(()) => Ok(()),
            // A closed pipe (`rendezvous queue list | head -1`) is not a failure.
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
            Err(e) => Err(AppError::new(
                ErrorCode::InternalError,
                format!("could not write to stdout: {e}"),
                "rendezvous describe --json",
            )),
        }
    }

    /// Wraps a payload in the `metadata` + `data` envelope.
    pub(crate) fn envelope(&self, data: Value) -> Value {
        let mut metadata = Map::new();
        metadata.insert("tool".into(), TOOL.into());
        metadata.insert("version".into(), VERSION.into());
        metadata.insert("command".into(), self.command.clone().into());
        metadata.insert("timestamp".into(), now().into());
        metadata.insert("maintainer".into(), MAINTAINER.into());
        metadata.insert("website".into(), WEBSITE.into());
        if let Some(agent) = self.invoking_agent {
            metadata.insert("invoking_agent".into(), agent.into());
        }
        let mut envelope = Map::new();
        envelope.insert("metadata".into(), Value::Object(metadata));
        envelope.insert("data".into(), data);
        Value::Object(envelope)
    }
}

impl Output {
    /// Runs the TUI on the payload. Whatever the user selects or exports
    /// leaves as one compact JSON envelope on stdout; quitting prints nothing.
    #[cfg(feature = "tui")]
    fn explore(&self, payload: Value, out: &mut dyn Write) -> io::Result<()> {
        match crate::tui::run(payload, self.theme, &self.command, |data| {
            self.envelope(data)
        })? {
            Some(chosen) => {
                let text = serde_json::to_string(&self.envelope(chosen)).map_err(internal)?;
                writeln!(out, "{text}")
            }
            None => Ok(()),
        }
    }

    /// Unreachable: `resolve` never picks `Explore` without the feature.
    #[cfg(not(feature = "tui"))]
    fn explore(&self, payload: Value, out: &mut dyn Write) -> io::Result<()> {
        let text = serde_json::to_string(&self.envelope(payload)).map_err(internal)?;
        writeln!(out, "{text}")
    }
}

/// `--format explore` when a person is at a terminal, else JSON plus a
/// `TUI_FALLBACK` warning naming why (tui-explore §1). Every check runs
/// before any raw-mode call.
fn explore_or_json(
    inputs: &Inputs,
    agent: bool,
    ci: bool,
    stdout_tty: bool,
    command: &str,
    notes: &mut Vec<Note>,
) -> Format {
    let reason = if cfg!(not(feature = "tui")) {
        "this build has no TUI"
    } else if agent {
        "an agent environment is set"
    } else if ci {
        "CI is set"
    } else if std::env::var_os("TERM").is_some_and(|v| v == OsStr::new("dumb")) {
        "TERM is dumb"
    } else if !stdout_tty || !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        // The table draws on stderr, reads keys from stdin and prints the
        // selection on stdout: all three must be the terminal.
        "stdin, stdout or stderr is not a terminal"
    } else if inputs.accessible || a11y_env() {
        // A full-screen table is hostile to screen readers (Standard §18):
        // accessible mode keeps the linear outputs.
        "accessible mode keeps linear output"
    } else {
        return Format::Explore;
    };
    notes.push((
        Severity::Warn,
        "TUI_FALLBACK",
        format!("interactive explore mode unavailable ({reason}); falling back to `--format json`"),
        Some(format!("{} --json", strip_format_flag(command))),
    ));
    Format::Json
}

fn a11y_env() -> bool {
    a11y_value(std::env::var_os("SPACECRAFT_A11Y").as_deref())
}

/// Whether a `SPACECRAFT_A11Y` value turns accessible mode on. Apart from
/// [`a11y_env`] so that tests need not write the process environment.
fn a11y_value(value: Option<&OsStr>) -> bool {
    value
        .is_some_and(|v| !(v.is_empty() || v == OsStr::new("0") || v.eq_ignore_ascii_case("false")))
}

/// The color precedence chain (output-modes §6), applied to stderr, where
/// every colored byte Rendezvous writes goes.
fn color_enabled(inputs: &Inputs, stderr_tty: bool) -> bool {
    if inputs.no_color || inputs.color == Some(ColorWhen::Never) {
        return false;
    }
    if inputs.color == Some(ColorWhen::Always) || env_present("FORCE_COLOR") {
        return true;
    }
    if env_present("NO_COLOR")
        || std::env::var_os("CLICOLOR").is_some_and(|v| v == OsStr::new("0"))
        || std::env::var_os("TERM").is_some_and(|v| v == OsStr::new("dumb"))
    {
        return false;
    }
    stderr_tty
}

/// The current time as ISO 8601 UTC with a `Z` suffix, to the second.
pub(crate) fn now() -> String {
    jiff::Timestamp::now()
        .strftime("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

fn write_stderr(line: &str) {
    let mut err = io::stderr().lock();
    // Nothing useful can be done if stderr itself is closed.
    let _ignored = writeln!(err, "{line}").and_then(|()| err.flush());
}

fn internal(e: serde_json::Error) -> io::Error {
    io::Error::other(e)
}

/// Drops `--format <x>` / `--format=<x>` from a command line, for hints.
fn strip_format_flag(command: &str) -> String {
    let mut words = command.split(' ').peekable();
    let mut out = Vec::new();
    while let Some(w) = words.next() {
        if w == "--format" {
            words.next();
        } else if !(w.starts_with("--format=") || w == "-E") {
            out.push(w);
        }
    }
    out.join(" ")
}

/// Restricts each record (or the single object) to the requested fields.
fn filter_fields(payload: Value, fields: &[String]) -> Result<Value, AppError> {
    let keep = |record: Map<String, Value>| -> Map<String, Value> {
        record
            .into_iter()
            .filter(|(k, _)| fields.iter().any(|f| f == k))
            .collect()
    };
    let available: Vec<String> = match &payload {
        Value::Array(items) => {
            let mut keys: Vec<String> = Vec::new();
            for key in items
                .iter()
                .filter_map(Value::as_object)
                .flat_map(Map::keys)
            {
                if !keys.contains(key) {
                    keys.push(key.clone());
                }
            }
            keys
        }
        Value::Object(map) => map.keys().cloned().collect(),
        _ => Vec::new(),
    };
    let empty_list = matches!(&payload, Value::Array(items) if items.is_empty());
    if !empty_list && let Some(bad) = fields.iter().find(|f| !available.contains(f)) {
        return Err(AppError::new(
            ErrorCode::InvalidArgument,
            format!("unknown field `{}`", crate::error::sanitize(bad)),
            "rendezvous schema --json",
        )
        .with("available", available));
    }
    Ok(match payload {
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|v| match v {
                    Value::Object(m) => Value::Object(keep(m)),
                    other => other,
                })
                .collect(),
        ),
        Value::Object(m) => Value::Object(keep(m)),
        other => other,
    })
}

/// A minimal block-style YAML emitter. Every string is written as a JSON
/// string literal, which is a valid YAML double-quoted scalar, so no YAML
/// quoting rule can be gotten wrong.
fn write_yaml(value: &Value, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, val) in map {
                out.push_str(&pad);
                out.push_str(&Value::String(key.clone()).to_string());
                out.push(':');
                yaml_child(val, indent, out);
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for item in items {
                out.push_str(&pad);
                out.push('-');
                yaml_child(item, indent, out);
            }
        }
        scalar => {
            out.push_str(&pad);
            out.push_str(&yaml_scalar(scalar));
            out.push('\n');
        }
    }
}

fn yaml_child(value: &Value, indent: usize, out: &mut String) {
    let nested = match value {
        Value::Object(m) => !m.is_empty(),
        Value::Array(a) => !a.is_empty(),
        _ => false,
    };
    if nested {
        out.push('\n');
        write_yaml(value, indent + 2, out);
    } else {
        out.push(' ');
        out.push_str(&yaml_scalar(value));
        out.push('\n');
    }
}

fn yaml_scalar(value: &Value) -> String {
    match value {
        Value::Object(_) => "{}".to_owned(),
        Value::Array(_) => "[]".to_owned(),
        other => other.to_string(),
    }
}

/// RFC 4180 CSV of the records (or the single object). Columns are the union
/// of keys in first-seen order; nested values are JSON-encoded; null is empty.
fn to_csv(payload: &Value) -> String {
    let records: Vec<&Map<String, Value>> = match payload {
        Value::Array(items) => items.iter().filter_map(Value::as_object).collect(),
        Value::Object(map) => vec![map],
        _ => Vec::new(),
    };
    let mut columns: Vec<&String> = Vec::new();
    for key in records.iter().flat_map(|r| r.keys()) {
        if !columns.contains(&key) {
            columns.push(key);
        }
    }
    let mut out = String::new();
    let header: Vec<String> = columns.iter().map(|c| csv_cell(c)).collect();
    out.push_str(&header.join(","));
    out.push_str("\r\n");
    for record in records {
        let row: Vec<String> = columns
            .iter()
            .map(|c| match record.get(c.as_str()) {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => csv_cell(s),
                Some(other) => csv_cell(&other.to_string()),
            })
            .collect();
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    out
}

fn csv_cell(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_nests_and_quotes() {
        let mut out = String::new();
        write_yaml(&json!({"a": [1, {"b": "x: y"}], "c": {}}), 0, &mut out);
        assert_eq!(out, "\"a\":\n  - 1\n  -\n    \"b\": \"x: y\"\n\"c\": {}\n");
    }

    #[test]
    fn csv_quotes_and_unions_columns() {
        let csv = to_csv(&json!([{"a": "x,y", "b": null}, {"c": true}]));
        assert_eq!(csv, "a,b,c\r\n\"x,y\",,\r\n,,true\r\n");
    }

    #[test]
    fn fields_filter_rejects_unknown() {
        let data = json!([{"index": 0, "target": "a"}]);
        let kept = filter_fields(data.clone(), &["target".to_owned()]);
        assert_eq!(kept.ok(), Some(json!([{"target": "a"}])));
        let err = filter_fields(data, &["nope".to_owned()])
            .err()
            .map(|e| e.code);
        assert_eq!(err, Some(ErrorCode::InvalidArgument));
    }

    #[test]
    fn r210_a11y_variable_turns_accessible_mode_on() {
        for on in ["1", "true", "yes"] {
            assert!(a11y_value(Some(OsStr::new(on))), "{on}");
        }
        for off in ["", "0", "false", "FALSE"] {
            assert!(!a11y_value(Some(OsStr::new(off))), "{off}");
        }
        assert!(!a11y_value(None));
    }

    #[test]
    fn strip_format_flag_removes_both_spellings() {
        assert_eq!(
            strip_format_flag("rendezvous queue list --format explore"),
            "rendezvous queue list"
        );
        assert_eq!(
            strip_format_flag("rendezvous queue list --format=explore -v"),
            "rendezvous queue list -v"
        );
        assert_eq!(
            strip_format_flag("rendezvous queue list -E"),
            "rendezvous queue list"
        );
    }
}
