// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `--format explore` (CLI Standard `tui-explore`, R-405).
//!
//! A full-screen table over the same `data` the JSON output carries: a list
//! becomes rows, one record opens straight in the detail view. Arrow keys and
//! Vim keys are live together. Whatever the user selects (Enter in the detail
//! view) leaves on stdout as JSON; quitting prints nothing.
//!
//! `Output::resolve` only chooses this format with a person at a terminal
//! (no agent, no CI, no `TERM=dumb`, stdin and stdout TTYs, not accessible
//! mode), so nothing here enters raw mode anywhere else. Drawing goes to the
//! alternate screen on stderr; the [`Session`] guard restores the terminal on
//! every exit, including a panic unwinding through it.
//!
//! [`App`] is the whole state machine and never touches the terminal, so the
//! key handling is unit-tested directly.

use std::cmp::Ordering;
use std::fs::OpenOptions;
use std::io::{self, Stderr, Write};
use std::time::Duration;

use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState, Wrap};
use serde_json::Value;

use crate::error::sanitize;
use crate::theme::{Rgb, Theme};

/// Fields kept out of the table and shown only in the detail view
/// (tui-explore §6: internal ids are hidden by default).
const DETAIL_ONLY: &[&str] = &["id"];

/// Widest a non-flexible column may grow, in cells.
const MAX_COLUMN: usize = 40;

/// The file `e` offers when the user has not typed one.
const DEFAULT_EXPORT: &str = "rendezvous-explore.json";

/// Runs the TUI over `payload` until the user quits or selects a record.
/// `envelope` wraps exported data the same way `--json` does.
pub(crate) fn run(
    payload: Value,
    theme: Option<Theme>,
    command: &str,
    envelope: impl Fn(Value) -> Value,
) -> io::Result<Option<Value>> {
    let mut app = App::new(payload, command);
    let mut session = Session::open()?;
    let palette = Palette::new(theme);
    loop {
        session
            .terminal
            .draw(|frame| draw(frame, &mut app, &palette))?;
        if !event::poll(Duration::from_millis(250))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        match app.handle(key, &envelope) {
            Step::Continue => {}
            Step::Quit => return Ok(None),
            Step::Choose(record) => return Ok(Some(record)),
        }
    }
}

/// Raw mode plus the alternate screen, undone on drop.
struct Session {
    terminal: Terminal<CrosstermBackend<Stderr>>,
}

impl Session {
    fn open() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stderr = io::stderr();
        if let Err(e) = execute!(stderr, EnterAlternateScreen) {
            let _restored = disable_raw_mode();
            return Err(e);
        }
        let terminal = Terminal::new(CrosstermBackend::new(stderr));
        match terminal {
            Ok(mut terminal) => {
                let _hidden = terminal.hide_cursor();
                Ok(Self { terminal })
            }
            Err(e) => {
                let _left = execute!(io::stderr(), LeaveAlternateScreen);
                let _restored = disable_raw_mode();
                Err(e)
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _shown = self.terminal.show_cursor();
        let _left = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _restored = disable_raw_mode();
    }
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session")
    }
}

/// What a key press leads to.
#[derive(Debug, PartialEq)]
pub(crate) enum Step {
    Continue,
    Quit,
    Choose(Value),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Table,
    Detail,
    Help,
}

/// A line being typed at the bottom of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Prompt {
    Search(String),
    Export(String),
    Command(String),
}

/// Sort direction on one column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Ascending,
    Descending,
}

/// The explorer's state. Rows are kept as given; `order` is the filtered,
/// sorted view into them.
#[derive(Debug)]
pub(crate) struct App {
    title: String,
    rows: Vec<Value>,
    columns: Vec<String>,
    order: Vec<usize>,
    cursor: usize,
    column: usize,
    sort: Option<(usize, Sort)>,
    filter: String,
    search: String,
    prompt: Option<Prompt>,
    view: View,
    behind_help: View,
    /// One record, not a list: the detail view is the whole UI.
    single: bool,
    pending_g: bool,
    status: Option<(bool, String)>,
    page: usize,
}

impl App {
    pub(crate) fn new(payload: Value, command: &str) -> Self {
        let (rows, single) = match payload {
            Value::Array(items) => (items, false),
            other => (vec![other], true),
        };
        let mut columns: Vec<String> = Vec::new();
        for row in &rows {
            if let Value::Object(map) = row {
                for key in map.keys() {
                    if !DETAIL_ONLY.contains(&key.as_str()) && !columns.contains(key) {
                        columns.push(key.clone());
                    }
                }
            }
        }
        if columns.is_empty() {
            columns.push("value".to_owned());
        }
        let mut app = Self {
            title: sanitize(command),
            order: (0..rows.len()).collect(),
            rows,
            columns,
            cursor: 0,
            column: 0,
            sort: None,
            filter: String::new(),
            search: String::new(),
            prompt: None,
            view: if single { View::Detail } else { View::Table },
            behind_help: View::Table,
            single,
            pending_g: false,
            status: None,
            page: 10,
        };
        app.refresh();
        app
    }

    /// The text a cell shows.
    fn cell(&self, row: usize, column: usize) -> String {
        let value = match (&self.rows[row], self.columns.get(column)) {
            (Value::Object(map), Some(name)) => map.get(name),
            (other, _) => Some(other),
        };
        match value {
            None | Some(Value::Null) => String::new(),
            Some(Value::Bool(true)) => "yes".to_owned(),
            Some(Value::Bool(false)) => "no".to_owned(),
            Some(Value::String(s)) => sanitize(s),
            Some(other) => other.to_string(),
        }
    }

    fn row_text(&self, row: usize) -> String {
        (0..self.columns.len())
            .map(|c| self.cell(row, c))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }

    fn compare(&self, a: usize, b: usize, column: usize) -> Ordering {
        let get = |row: usize| match (&self.rows[row], self.columns.get(column)) {
            (Value::Object(map), Some(name)) => map.get(name).cloned(),
            _ => None,
        };
        match (get(a), get(b)) {
            (Some(Value::Number(x)), Some(Value::Number(y))) => x
                .as_f64()
                .partial_cmp(&y.as_f64())
                .unwrap_or(Ordering::Equal),
            _ => self.cell(a, column).cmp(&self.cell(b, column)),
        }
    }

    /// Recomputes the view after the filter or the sort changed, keeping the
    /// cursor on the same row when it is still visible.
    fn refresh(&mut self) {
        let keep = self.order.get(self.cursor).copied();
        let needle = self.filter.to_lowercase();
        let mut order: Vec<usize> = (0..self.rows.len())
            .filter(|&r| needle.is_empty() || self.row_text(r).contains(&needle))
            .collect();
        if let Some((column, direction)) = self.sort {
            order.sort_by(|&a, &b| {
                let o = self.compare(a, b, column);
                if direction == Sort::Descending {
                    o.reverse()
                } else {
                    o
                }
            });
        }
        self.cursor = keep
            .and_then(|k| order.iter().position(|&r| r == k))
            .unwrap_or(0);
        self.order = order;
    }

    fn current(&self) -> Option<&Value> {
        self.order.get(self.cursor).map(|&r| &self.rows[r])
    }

    fn move_by(&mut self, delta: isize) {
        let last = self.order.len().saturating_sub(1);
        self.cursor = self.cursor.saturating_add_signed(delta).min(last);
    }

    fn jump_to_match(&mut self, forward: bool) {
        if self.search.is_empty() || self.order.is_empty() {
            self.status = Some((false, "no search yet: press / first".to_owned()));
            return;
        }
        let needle = self.search.to_lowercase();
        let n = self.order.len();
        for step in 1..=n {
            let i = if forward {
                (self.cursor + step) % n
            } else {
                (self.cursor + n - step % n) % n
            };
            if self.row_text(self.order[i]).contains(&needle) {
                self.cursor = i;
                return;
            }
        }
        self.status = Some((true, format!("no match for `{}`", sanitize(&self.search))));
    }

    fn cycle_sort(&mut self) {
        self.sort = match self.sort {
            Some((c, Sort::Ascending)) if c == self.column => Some((c, Sort::Descending)),
            Some((c, Sort::Descending)) if c == self.column => None,
            _ => Some((self.column, Sort::Ascending)),
        };
        self.refresh();
    }

    /// Writes the current view as a JSON envelope. Never overwrites a file.
    fn export(&mut self, path: &str, envelope: &impl Fn(Value) -> Value) {
        let path = if path.trim().is_empty() {
            DEFAULT_EXPORT
        } else {
            path.trim()
        };
        let view: Vec<Value> = self.order.iter().map(|&r| self.rows[r].clone()).collect();
        let doc = envelope(if self.single {
            view.into_iter().next().unwrap_or(Value::Null)
        } else {
            Value::Array(view)
        });
        let written = serde_json::to_string_pretty(&doc)
            .map_err(io::Error::other)
            .and_then(|text| {
                let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
                writeln!(file, "{text}")
            });
        self.status = Some(match written {
            Ok(()) => (
                false,
                format!("exported {} rows to `{}`", self.order.len(), sanitize(path)),
            ),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (
                true,
                format!("`{}` exists; export not written", sanitize(path)),
            ),
            Err(e) => (true, format!("cannot write `{}`: {e}", sanitize(path))),
        });
    }

    /// Applies one key press.
    pub(crate) fn handle(&mut self, key: KeyEvent, envelope: &impl Fn(Value) -> Value) -> Step {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            return Step::Quit;
        }
        if let Some(prompt) = self.prompt.take() {
            return self.handle_prompt(prompt, key, envelope);
        }
        self.status = None;
        let pending_g = std::mem::take(&mut self.pending_g);
        match self.view {
            View::Help => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::F(1) | KeyCode::Char('q' | '?')
                ) {
                    self.view = self.behind_help;
                }
                Step::Continue
            }
            View::Detail => self.handle_detail(key),
            View::Table => self.handle_table(key, ctrl, pending_g),
        }
    }

    fn handle_prompt(
        &mut self,
        prompt: Prompt,
        key: KeyEvent,
        envelope: &impl Fn(Value) -> Value,
    ) -> Step {
        let (mut text, rebuild): (String, fn(String) -> Prompt) = match prompt {
            Prompt::Search(t) => (t, Prompt::Search),
            Prompt::Export(t) => (t, Prompt::Export),
            Prompt::Command(t) => (t, Prompt::Command),
        };
        match key.code {
            KeyCode::Esc => {
                if rebuild(String::new()) == Prompt::Search(String::new()) {
                    self.filter.clear();
                    self.refresh();
                }
            }
            KeyCode::Enter => match rebuild(text) {
                Prompt::Search(t) => {
                    self.search.clone_from(&t);
                    self.filter = t;
                    self.refresh();
                }
                Prompt::Export(t) => self.export(&t, envelope),
                Prompt::Command(t) => match t.trim() {
                    "q" | "q!" | "quit" => return Step::Quit,
                    other => {
                        self.status =
                            Some((true, format!("unknown command `:{}`", sanitize(other))));
                    }
                },
            },
            KeyCode::Backspace => {
                text.pop();
                self.prompt = Some(rebuild(text));
            }
            KeyCode::Char(c) => {
                text.push(c);
                self.prompt = Some(rebuild(text));
            }
            _ => self.prompt = Some(rebuild(text)),
        }
        Step::Continue
    }

    fn handle_detail(&mut self, key: KeyEvent) -> Step {
        match key.code {
            KeyCode::Enter => self.current().cloned().map_or(Step::Continue, Step::Choose),
            KeyCode::Esc | KeyCode::Left | KeyCode::Char('q' | 'h') => {
                if self.single {
                    Step::Quit
                } else {
                    self.view = View::Table;
                    Step::Continue
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_by(-1);
                Step::Continue
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_by(1);
                Step::Continue
            }
            KeyCode::F(1) | KeyCode::Char('?') => {
                self.behind_help = View::Detail;
                self.view = View::Help;
                Step::Continue
            }
            _ => Step::Continue,
        }
    }

    fn handle_table(&mut self, key: KeyEvent, ctrl: bool, pending_g: bool) -> Step {
        let page = isize::try_from(self.page.max(1)).unwrap_or(isize::MAX);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-page),
            KeyCode::PageDown => self.move_by(page),
            KeyCode::Char('b') if ctrl => self.move_by(-page),
            KeyCode::Char('f') if ctrl => self.move_by(page),
            KeyCode::Home => self.cursor = 0,
            KeyCode::Char('g') if pending_g => self.cursor = 0,
            KeyCode::Char('g') => self.pending_g = true,
            KeyCode::End | KeyCode::Char('G') => self.cursor = self.order.len().saturating_sub(1),
            KeyCode::Left | KeyCode::Char('h') => self.column = self.column.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => {
                self.column = (self.column + 1).min(self.columns.len().saturating_sub(1));
            }
            KeyCode::Tab | KeyCode::Char('w') => {
                self.column = (self.column + 1) % self.columns.len();
            }
            KeyCode::Enter if !self.order.is_empty() => self.view = View::Detail,
            KeyCode::Char('/') => self.prompt = Some(Prompt::Search(self.filter.clone())),
            KeyCode::F(3) if shift => self.jump_to_match(false),
            KeyCode::F(3) | KeyCode::Char('n') => self.jump_to_match(true),
            KeyCode::Char('N') => self.jump_to_match(false),
            KeyCode::Char('s') => self.cycle_sort(),
            KeyCode::Char('e') => self.prompt = Some(Prompt::Export(String::new())),
            KeyCode::Char(':') => self.prompt = Some(Prompt::Command(String::new())),
            KeyCode::F(1) | KeyCode::Char('?') => {
                self.behind_help = View::Table;
                self.view = View::Help;
            }
            KeyCode::Esc if !self.filter.is_empty() => {
                self.filter.clear();
                self.refresh();
            }
            KeyCode::Esc | KeyCode::Char('q') => return Step::Quit,
            _ => {}
        }
        Step::Continue
    }
}

/// Styles from the theme's role tokens, or attributes only without color
/// (`NO_COLOR`, `steelbore-mono`): tui-explore §3.
#[derive(Debug)]
struct Palette {
    base: Style,
    header: Style,
    focused_header: Style,
    selected: Style,
    border: Style,
    error: Style,
    note: Style,
    dim: Style,
}

const fn rgb(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

impl Palette {
    fn new(theme: Option<Theme>) -> Self {
        match theme {
            Some(t) => {
                let base = Style::new().fg(rgb(t.foreground)).bg(rgb(t.background));
                Self {
                    base,
                    header: base.fg(rgb(t.structure)).add_modifier(Modifier::BOLD),
                    focused_header: base
                        .fg(rgb(t.focus))
                        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                    selected: base.fg(rgb(t.focus)).add_modifier(Modifier::BOLD),
                    border: base.fg(rgb(t.border)),
                    error: base.fg(rgb(t.error)),
                    note: base.fg(rgb(t.success)),
                    dim: base.add_modifier(Modifier::DIM),
                }
            }
            None => Self {
                base: Style::new(),
                header: Style::new().add_modifier(Modifier::BOLD),
                focused_header: Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                selected: Style::new().add_modifier(Modifier::REVERSED),
                border: Style::new(),
                error: Style::new().add_modifier(Modifier::BOLD),
                note: Style::new(),
                dim: Style::new().add_modifier(Modifier::DIM),
            },
        }
    }
}

fn cells(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

fn draw(frame: &mut Frame<'_>, app: &mut App, palette: &Palette) {
    let area = frame.area();
    frame.render_widget(Block::new().style(palette.base), area);
    let [body, status] = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(area);
    match app.view {
        View::Detail => draw_detail(frame, app, palette, body),
        View::Table | View::Help => draw_table(frame, app, palette, body),
    }
    if app.view == View::Help {
        draw_help(frame, palette, body);
    }
    draw_status(frame, app, palette, status);
}

fn draw_table(frame: &mut Frame<'_>, app: &mut App, palette: &Palette, area: Rect) {
    let shown = app.order.len();
    let total = app.rows.len();
    let filter = if app.filter.is_empty() {
        String::new()
    } else {
        format!(" · filter `{}`", sanitize(&app.filter))
    };
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(palette.border)
        .title(Span::styled(
            format!(" {} · {shown} of {total}{filter} ", app.title),
            palette.header,
        ));
    let inner_height = usize::from(area.height.saturating_sub(3));
    app.page = inner_height.max(1);

    let header = Row::new(app.columns.iter().enumerate().map(|(i, name)| {
        let arrow = match app.sort {
            Some((c, Sort::Ascending)) if c == i => " ▲",
            Some((c, Sort::Descending)) if c == i => " ▼",
            _ => "",
        };
        let style = if i == app.column {
            palette.focused_header
        } else {
            palette.header
        };
        Cell::from(format!("{name}{arrow}")).style(style)
    }));
    let widths: Vec<usize> = (0..app.columns.len())
        .map(|c| {
            app.order
                .iter()
                .map(|&r| app.cell(r, c).chars().count())
                .chain(std::iter::once(app.columns[c].chars().count() + 2))
                .max()
                .unwrap_or(1)
        })
        .collect();
    let widest = widths
        .iter()
        .enumerate()
        .max_by_key(|&(_, w)| *w)
        .map_or(0, |(i, _)| i);
    let constraints: Vec<Constraint> = widths
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            if i == widest {
                Constraint::Fill(1)
            } else {
                Constraint::Length(cells(w.min(MAX_COLUMN)))
            }
        })
        .collect();
    let rows = app.order.iter().map(|&r| {
        Row::new((0..app.columns.len()).map(|c| Cell::from(app.cell(r, c)))).style(palette.base)
    });
    let table = Table::new(rows, constraints)
        .header(header)
        .block(block)
        .row_highlight_style(palette.selected)
        .highlight_symbol("▶ ");
    let mut state = TableState::new().with_selected((!app.order.is_empty()).then_some(app.cursor));
    frame.render_stateful_widget(table, area, &mut state);
}

fn draw_detail(frame: &mut Frame<'_>, app: &App, palette: &Palette, area: Rect) {
    let position = format!("{} of {}", app.cursor + 1, app.order.len());
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(palette.border)
        .title(Span::styled(
            format!(" {} · {position} ", app.title),
            palette.header,
        ));
    let lines: Vec<Line<'_>> = match app.current() {
        Some(Value::Object(map)) => map
            .iter()
            .map(|(k, v)| {
                let text = match v {
                    Value::String(s) => sanitize(s),
                    other => other.to_string(),
                };
                Line::from(vec![
                    Span::styled(format!("{k}: "), palette.header),
                    Span::styled(text, palette.base),
                ])
            })
            .collect(),
        Some(other) => vec![Line::styled(other.to_string(), palette.base)],
        None => vec![Line::styled("no entry", palette.dim)],
    };
    frame.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

const HELP: &[(&str, &str)] = &[
    ("↑ ↓  k j", "move"),
    ("PgUp PgDn  Ctrl+B Ctrl+F", "page"),
    ("Home End  gg G", "first, last"),
    ("← →  h l  Tab w", "column"),
    ("Enter", "details; Enter again selects and prints it"),
    ("/", "filter (Esc clears)"),
    ("n N  F3 Shift+F3", "next, previous match"),
    ("s", "sort by column: up, down, off"),
    ("e", "export the view as JSON"),
    ("q  :q  Esc  Ctrl+C", "quit"),
    ("?  F1", "this help"),
];

fn draw_help(frame: &mut Frame<'_>, palette: &Palette, area: Rect) {
    let width = 62.min(area.width);
    let height = cells(HELP.len() + 2).min(area.height);
    let popup = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    let lines: Vec<Line<'_>> = HELP
        .iter()
        .map(|(keys, what)| {
            Line::from(vec![
                Span::styled(format!("{keys:<26}"), palette.header),
                Span::styled(*what, palette.base),
            ])
        })
        .collect();
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).style(palette.base).block(
            Block::new()
                .borders(Borders::ALL)
                .border_style(palette.border)
                .title(Span::styled(" keys ", palette.header)),
        ),
        popup,
    );
}

fn draw_status(frame: &mut Frame<'_>, app: &App, palette: &Palette, area: Rect) {
    let line = match (&app.prompt, &app.status) {
        (Some(Prompt::Search(t)), _) => Line::styled(format!("/{t}▏"), palette.base),
        (Some(Prompt::Export(t)), _) => Line::styled(
            format!("export to (Enter for {DEFAULT_EXPORT}): {t}▏"),
            palette.base,
        ),
        (Some(Prompt::Command(t)), _) => Line::styled(format!(":{t}▏"), palette.base),
        (None, Some((true, message))) => Line::styled(format!("[ERROR] {message}"), palette.error),
        (None, Some((false, message))) => Line::styled(format!("[OK] {message}"), palette.note),
        (None, None) => Line::styled(
            match app.view {
                View::Detail if app.single => "Enter select · q quit · ? help",
                View::Detail => "Enter select · j k next, previous · Esc back · ? help",
                _ => "Enter details · / filter · s sort · e export · q quit · ? help",
            },
            palette.dim,
        ),
    };
    frame.render_widget(Paragraph::new(line), area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use serde_json::json;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn app() -> App {
        App::new(
            json!([
                {"index": 0, "target": "b.mkv", "current": true, "playing": true, "id": 7},
                {"index": 1, "target": "a.mkv", "current": false, "playing": false, "id": 8},
                {"index": 2, "target": "c.webm", "current": false, "playing": false, "id": 9}
            ]),
            "rendezvous queue list --format explore",
        )
    }

    fn press(app: &mut App, codes: &[KeyCode]) -> Step {
        let mut last = Step::Continue;
        for &c in codes {
            last = app.handle(key(c), &|v| v);
        }
        last
    }

    fn target(app: &App) -> String {
        app.current()
            .and_then(|r| r["target"].as_str())
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn ids_stay_out_of_the_table() {
        assert_eq!(app().columns, ["index", "target", "current", "playing"]);
    }

    #[test]
    fn cua_and_vim_movement_are_both_live() {
        let mut a = app();
        press(&mut a, &[KeyCode::Down, KeyCode::Char('j')]);
        assert_eq!(a.cursor, 2);
        press(&mut a, &[KeyCode::Char('g'), KeyCode::Char('g')]);
        assert_eq!(a.cursor, 0);
        press(&mut a, &[KeyCode::Char('G')]);
        assert_eq!(a.cursor, 2);
        press(&mut a, &[KeyCode::Home, KeyCode::Char('k')]);
        assert_eq!(a.cursor, 0);
    }

    #[test]
    fn filter_then_escape_clears_then_quits() {
        let mut a = app();
        press(
            &mut a,
            &[KeyCode::Char('/'), KeyCode::Char('w'), KeyCode::Enter],
        );
        assert_eq!(a.order.len(), 1);
        assert_eq!(target(&a), "c.webm");
        assert_eq!(press(&mut a, &[KeyCode::Esc]), Step::Continue);
        assert_eq!(a.order.len(), 3);
        assert_eq!(press(&mut a, &[KeyCode::Esc]), Step::Quit);
    }

    #[test]
    fn sort_cycles_up_down_off_on_the_focused_column() {
        let mut a = app();
        press(&mut a, &[KeyCode::Right, KeyCode::Char('s')]);
        let first = |a: &App| a.cell(a.order[0], 1);
        assert_eq!(first(&a), "a.mkv");
        press(&mut a, &[KeyCode::Char('s')]);
        assert_eq!(first(&a), "c.webm");
        press(&mut a, &[KeyCode::Char('s')]);
        assert_eq!(first(&a), "b.mkv");
    }

    #[test]
    fn enter_twice_selects_the_full_record() {
        let mut a = app();
        press(&mut a, &[KeyCode::Down, KeyCode::Enter]);
        assert_eq!(a.view, View::Detail);
        match press(&mut a, &[KeyCode::Enter]) {
            Step::Choose(record) => assert_eq!(record["id"], 8),
            other => panic!("expected a selection, got {other:?}"),
        }
    }

    #[test]
    fn search_matches_cycle_with_n() {
        let mut a = app();
        a.search = "mkv".to_owned();
        press(&mut a, &[KeyCode::Char('n')]);
        assert_eq!(target(&a), "a.mkv");
        press(&mut a, &[KeyCode::Char('n')]);
        assert_eq!(target(&a), "b.mkv");
        press(&mut a, &[KeyCode::Char('N')]);
        assert_eq!(target(&a), "a.mkv");
    }

    #[test]
    fn colon_q_and_ctrl_c_quit() {
        let mut a = app();
        assert_eq!(
            press(
                &mut a,
                &[KeyCode::Char(':'), KeyCode::Char('q'), KeyCode::Enter]
            ),
            Step::Quit
        );
        let mut b = app();
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(b.handle(ctrl_c, &|v| v), Step::Quit);
    }

    #[test]
    fn export_writes_the_view_and_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("rendezvous-tui-{}", std::process::id()));
        let _fresh = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("view.json");
        let path_text = path.to_string_lossy().into_owned();
        let mut a = app();
        let wrap = |v: Value| json!({"metadata": {}, "data": v});
        a.export(&path_text, &wrap);
        let doc: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(doc["data"].as_array().map(Vec::len), Some(3));
        a.export(&path_text, &wrap);
        assert!(matches!(&a.status, Some((true, m)) if m.contains("exists")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_single_record_opens_in_detail_and_q_quits() {
        let mut a = App::new(json!({"running": true}), "rendezvous player status");
        assert_eq!(a.view, View::Detail);
        assert_eq!(press(&mut a, &[KeyCode::Char('q')]), Step::Quit);
    }

    #[test]
    fn draws_in_color_and_without() {
        fn screen(terminal: &Terminal<TestBackend>) -> String {
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(ratatui::buffer::Cell::symbol)
                .collect()
        }
        for theme in [Some(crate::theme::STEELBORE), None] {
            let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
            let mut a = app();
            let palette = Palette::new(theme);
            terminal.draw(|f| draw(f, &mut a, &palette)).unwrap();
            let table = screen(&terminal);
            assert!(table.contains("3 of 3"), "{table}");
            assert!(table.contains("c.webm"), "{table}");
            press(&mut a, &[KeyCode::Char('?')]);
            terminal.draw(|f| draw(f, &mut a, &palette)).unwrap();
            let help = screen(&terminal);
            assert!(help.contains("keys"), "{help}");
        }
    }
}
