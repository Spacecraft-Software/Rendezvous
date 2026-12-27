// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! End-to-end tests: the built binary, driven the way an agent or a user
//! drives it. The tests tagged `mpv` start a real, headless mpv; they skip
//! when mpv is absent unless `RENDEZVOUS_REQUIRE_MPV` is set, which CI sets
//! so a missing mpv fails the run instead of passing it silently.
//!
//! Test names carry the PRD requirement they verify (`r113_…`).

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "integration-test helpers fail loudly by design; older clippy exempts only \
              #[test] bodies, newer exempts the whole test crate, so `expect` cannot serve both"
)]

use std::io::Write;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Stdio;
use std::process::{Command, Output};
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_rendezvous");

/// Headless mpv: no window, no audio device, no user config.
const HEADLESS_MPV: &str = "mpv --no-config --vo=null --ao=null --force-window=no";

/// A long-running, file-free source so the player stays up during a test.
/// The longest one rendezvous invocation may take in a test.
const RUN_LIMIT: Duration = Duration::from_secs(60);

const TONE: &str = "av://lavfi:sine=duration=30";

/// A private socket directory, torn down (player included) on drop.
struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("t-{name}"));
        let _fresh = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    /// Unix: `.umpv` in the sandbox, through `UMPV_SOCKET_DIR`. Windows: a
    /// pipe named after the sandbox, through `RENDEZVOUS_SOCKET`, since the
    /// default `\\.\pipe\umpv` would be shared by every test (R-404).
    #[cfg(unix)]
    fn socket(&self) -> PathBuf {
        self.dir.join(".umpv")
    }

    #[cfg(windows)]
    fn socket(&self) -> PathBuf {
        let name = self.dir.file_name().unwrap().to_string_lossy();
        PathBuf::from(format!(
            r"\\.\pipe\rendezvous-{name}-{}",
            std::process::id()
        ))
    }

    fn file(&self, name: &str) -> String {
        let path = self.dir.join(name);
        std::fs::write(&path, b"").unwrap();
        path.to_string_lossy().into_owned()
    }

    /// A command with a controlled environment: no agent or CI variables
    /// leak in from the harness running the tests.
    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        // Single quotes keep a Windows path's backslashes through MPV's
        // shell-word split.
        c.args(args)
            .env("UMPV_SOCKET_DIR", &self.dir)
            .env(
                "MPV",
                format!(
                    "{HEADLESS_MPV} --log-file='{}'",
                    self.dir.join("mpv.log").display()
                ),
            )
            .env_remove("RENDEZVOUS_SOCKET")
            .env_remove("AI_AGENT")
            .env_remove("AGENT")
            .env_remove("CI")
            .env_remove("SPACECRAFT_A11Y");
        #[cfg(windows)]
        c.env("RENDEZVOUS_SOCKET", self.socket());
        c
    }

    /// Runs rendezvous and collects its output, failing after
    /// [`RUN_LIMIT`] instead of hanging. A launch must return while the
    /// player keeps running; if the player held our stdout (inherited
    /// handles on Windows, R-404), `output()` would wait for it forever.
    fn run(&self, args: &[&str]) -> Output {
        let mut cmd = self.cmd(args);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _sent = tx.send(cmd.output());
        });
        rx.recv_timeout(RUN_LIMIT)
            .unwrap_or_else(|_| {
                panic!(
                    "`rendezvous {}` did not return within {RUN_LIMIT:?}: does the player hold its stdout?",
                    args.join(" ")
                )
            })
            .unwrap()
    }

    /// The last lines of the player's log, for failure messages.
    fn mpv_log_tail(&self) -> String {
        let log = std::fs::read_to_string(self.dir.join("mpv.log")).unwrap_or_default();
        let lines: Vec<&str> = log
            .lines()
            .filter(|l| {
                !l.contains("][d][")
                    && !l.contains("Client connected")
                    && !l.contains("Client disconnected")
            })
            .collect();
        lines[lines.len().saturating_sub(25)..].join("\n")
    }

    fn quit_player(&self) {
        #[cfg(unix)]
        let stream = UnixStream::connect(self.socket());
        #[cfg(windows)]
        let stream = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.socket());
        if let Ok(mut s) = stream {
            let _sent = s.write_all(b"{\"command\":[\"quit\"]}\n");
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.quit_player();
    }
}

fn stdout_json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

/// The single-line `error` envelope from stderr.
fn stderr_error(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stderr);
    let line = text
        .lines()
        .find(|l| l.starts_with("{\"error\""))
        .unwrap_or_else(|| panic!("no error envelope: {text}"));
    serde_json::from_str::<Value>(line).unwrap()["error"].clone()
}

fn code(out: &Output) -> i32 {
    out.status.code().unwrap_or(-1)
}

/// The first `name` on `PATH`, found without executing anything.
#[cfg(unix)]
fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// How long a test waits for the player to reach a state. Generous because
/// the Nix build sandbox runs the suite under heavy parallel load.
#[cfg(unix)]
const SETTLE: Duration = Duration::from_secs(10);

/// Polls `cond` until it holds or [`SETTLE`] runs out. `cond` records what it
/// last observed, so a timeout says what the player was doing instead.
#[cfg(unix)]
fn wait_until(mut cond: impl FnMut(&mut String) -> bool) {
    let deadline = Instant::now() + SETTLE;
    let mut last = String::new();
    while !cond(&mut last) {
        assert!(
            Instant::now() < deadline,
            "condition not reached within {SETTLE:?}; last seen: {last}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn mpv_available() -> bool {
    let present = Command::new("mpv")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        present || std::env::var_os("RENDEZVOUS_REQUIRE_MPV").is_none(),
        "RENDEZVOUS_REQUIRE_MPV is set but mpv is not runnable"
    );
    present
}

// ---- Agent-facing surface (M2) --------------------------------------------

#[test]
fn r202_agent_detection_is_presence_based() {
    let sb = Sandbox::new("agent");
    // A real harness value, not "1".
    let out = sb
        .cmd(&["describe"])
        .env("AI_AGENT", "claude-code_2-1-333_agent")
        .output()
        .unwrap();
    assert_eq!(code(&out), 0);
    let doc = stdout_json(&out);
    assert_eq!(doc["profile"]["output"], "json");
    assert_eq!(doc["profile"]["agent"], true);
    assert_eq!(doc["profile"]["interactive"], false);
    assert_eq!(doc["profile"]["color"], false);
    assert_eq!(doc["profile"]["severity_floor"], "warn");
}

#[test]
fn r202_ci_false_is_not_ci() {
    let sb = Sandbox::new("ci");
    let out = sb
        .cmd(&["describe", "--json"])
        .env("CI", "false")
        .output()
        .unwrap();
    assert_eq!(stdout_json(&out)["profile"]["ci"], false);
}

#[test]
fn r203_envelope_and_attribution() {
    let sb = Sandbox::new("version");
    let out = sb.run(&["--version", "--json"]);
    assert_eq!(code(&out), 0);
    let doc = stdout_json(&out);
    assert_eq!(doc["metadata"]["tool"], "rendezvous");
    assert!(
        doc["metadata"]["timestamp"]
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
    assert_eq!(
        doc["data"]["maintainer"],
        "Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>"
    );
    assert_eq!(
        doc["data"]["website"],
        "https://Rendezvous.SpacecraftSoftware.org/"
    );
    // Piped: compact, one line.
    assert_eq!(
        String::from_utf8_lossy(&out.stdout)
            .trim_end()
            .lines()
            .count(),
        1
    );
}

#[test]
fn r204_explore_falls_back_with_a_warning() {
    let sb = Sandbox::new("explore");
    let out = sb.run(&["player", "status", "--format", "explore"]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout_json(&out)["data"]["running"], false);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("\"TUI_FALLBACK\""), "{err}");
    // The short alias takes the same path: stdout is a pipe here, and CI or
    // an agent environment may add their own reason.
    let out = sb.run(&["player", "status", "-E"]);
    assert_eq!(code(&out), 0);
    assert_eq!(stdout_json(&out)["data"]["running"], false);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("\"TUI_FALLBACK\""), "{err}");
}

#[test]
fn r205_usage_errors_are_structured() {
    let sb = Sandbox::new("usage");
    let out = sb.run(&["queue", "add", "--bogus", "--json"]);
    assert_eq!(code(&out), 2);
    let err = stderr_error(&out);
    assert_eq!(err["code"], "INVALID_ARGUMENT");
    assert_eq!(err["exit_code"], 2);
    assert_eq!(err["hint"], "rendezvous queue add --help");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "",
        "stdout must stay empty on failure"
    );
}

/// The order the umpv shim and the desktop entry use: flags first (R-201).
#[test]
fn r201_global_flags_may_precede_the_subcommand() {
    let sb = Sandbox::new("flag-order");
    let file = sb.file("a.mkv");
    let add = sb.run(&["--json", "--dry-run", "queue", "add", "--", &file]);
    assert_eq!(code(&add), 0, "{}", String::from_utf8_lossy(&add.stderr));
    let targets = stdout_json(&add)["data"]["targets"].clone();
    assert_eq!(targets.as_array().unwrap().len(), 1, "{targets}");
    assert_eq!(targets[0]["resolved"], file.as_str());
    assert_eq!(targets[0]["action"], "would_queue");

    let start = sb.run(&["--quiet", "--dry-run", "player", "start"]);
    assert_eq!(
        code(&start),
        0,
        "{}",
        String::from_utf8_lossy(&start.stderr)
    );

    let mixed = sb.run(&[&file, "--json", "player", "status"]);
    assert_eq!(code(&mixed), 2);
    assert_eq!(stderr_error(&mixed)["code"], "INVALID_ARGUMENT");
    assert!(!sb.socket().exists(), "nothing may start a player");
}

#[test]
fn r112_control_characters_are_rejected() {
    let sb = Sandbox::new("control");
    let out = sb.run(&["queue", "add", "--json", "--", "a\u{1b}[2Jb"]);
    assert_eq!(code(&out), 2);
    assert_eq!(stderr_error(&out)["code"], "INVALID_ARGUMENT");
}

#[test]
/// A regular file is never opened as the socket: not a socket on Unix, not
/// a named pipe on Windows. It is refused, and left as it was.
fn r105_non_socket_path_is_refused() {
    let sb = Sandbox::new("notsock");
    let file = sb.dir.join("not-a-socket");
    std::fs::write(&file, b"keep me").unwrap();
    let path = file.to_string_lossy().into_owned();
    for args in [["player", "status", "--json"], ["queue", "list", "--json"]] {
        let out = sb.run(&[&args[..], &["--socket", &path][..]].concat());
        assert_eq!(code(&out), 4, "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(stderr_error(&out)["code"], "PERMISSION_DENIED");
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"keep me");
}

#[test]
fn r110_all_missing_is_not_found() {
    let sb = Sandbox::new("missing");
    let out = sb.run(&[
        "queue",
        "add",
        "--json",
        "--",
        "/no/such/a.mkv",
        "/no/such/b.mkv",
    ]);
    assert_eq!(code(&out), 3);
    assert_eq!(stderr_error(&out)["code"], "NOT_FOUND");
}

#[test]
fn r110_strict_fails_on_any_missing() {
    let sb = Sandbox::new("strict");
    let real = sb.file("real.mkv");
    let out = sb.run(&[
        "queue",
        "add",
        "--strict",
        "--json",
        "--",
        &real,
        "/no/such.mkv",
    ]);
    assert_eq!(code(&out), 3);
    // Resolved to an absolute path: `/no/such.mkv`, or `D:\no\such.mkv`.
    let missing = stderr_error(&out)["missing"][0]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(missing.ends_with("such.mkv"), "{missing}");
}

#[test]
fn r207_list_without_player_is_not_found() {
    let sb = Sandbox::new("nolist");
    let out = sb.run(&["queue", "list", "--json"]);
    assert_eq!(code(&out), 3);
    assert_eq!(
        stderr_error(&out)["hint"],
        "rendezvous queue add -- <file-or-url>"
    );
}

#[test]
fn r207_unknown_field_is_rejected() {
    let sb = Sandbox::new("fields");
    let out = sb.run(&["player", "status", "--json", "--fields", "running,bogus"]);
    assert_eq!(code(&out), 2);
    assert!(
        stderr_error(&out)["available"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
}

#[test]
fn r208_schema_and_provider_wrappers() {
    let sb = Sandbox::new("schema");
    let raw = stdout_json(&sb.run(&["schema", "--json"]));
    assert_eq!(
        raw["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(raw["error_codes"]["LAUNCH_FAILED"]["exit_code"], 6);
    let tools = stdout_json(&sb.run(&["schema", "queue", "add", "--format", "anthropic"]));
    assert_eq!(tools[0]["name"], "rendezvous_queue_add");
    assert_eq!(tools[0]["input_schema"]["required"][0], "targets");
    // A provider name is not an output format elsewhere.
    assert_eq!(
        code(&sb.run(&["player", "status", "--format", "anthropic"])),
        2
    );
}

#[test]
fn r209_dry_run_has_no_side_effects() {
    let sb = Sandbox::new("dryrun");
    let real = sb.file("a.mkv");
    let out = sb.run(&["queue", "add", "--dry-run", "--json", "--", &real]);
    assert_eq!(code(&out), 0);
    let doc = stdout_json(&out);
    assert_eq!(doc["data"]["player"], "would_launch");
    assert_eq!(doc["data"]["targets"][0]["action"], "would_queue");
    assert!(!sb.socket().exists(), "dry run must not start a player");
}

#[test]
fn r209_replace_needs_consent() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("replace");
    let files = player_with(&sb, &["a.mkv"]);
    let next = "av://lavfi:sine=frequency=880:duration=30";

    // Not a terminal and no --yes: refused, playlist kept, runnable hint.
    let refused = sb.run(&["queue", "add", "--mode", "replace", "--json", "--", next]);
    assert_eq!(code(&refused), 2);
    let err = stderr_error(&refused);
    assert_eq!(err["code"], "MISSING_ARGUMENT");
    assert!(err["hint"].as_str().unwrap().contains("--yes"), "{err}");
    assert_eq!(queued_targets(&sb), [TONE, files[0].as_str()]);

    let done = sb.run(&[
        "queue", "add", "--mode", "replace", "--yes", "--json", "--", next,
    ]);
    assert_eq!(code(&done), 0, "{}", String::from_utf8_lossy(&done.stderr));
    assert_eq!(queued_targets(&sb), [next]);
}

// ---- Join or launch against real mpv (M1) ---------------------------------

#[test]
fn r113_launch_then_join() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("launch-join");
    let first = sb.run(&["queue", "add", "--json", "--", TONE]);
    assert_eq!(
        code(&first),
        0,
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(stdout_json(&first)["data"]["player"], "launched");

    let a = sb.file("a.mkv");
    let b = sb.file("b.mkv");
    let second = sb.run(&["queue", "add", "--json", "--", &a, &b]);
    assert_eq!(stdout_json(&second)["data"]["player"], "joined");

    // The launch returns only once the player has started its own target,
    // so a join that follows at once must not displace it (no waiting here:
    // this is the start-up race the launch path closes).
    let status = stdout_json(&sb.run(&["player", "status", "--json"]));
    assert_eq!(
        status["data"]["current"],
        TONE,
        "{}\nmpv log tail:\n{}",
        status["data"],
        sb.mpv_log_tail()
    );
    let next = sb.file("next.mkv");
    sb.run(&["queue", "add", "--mode", "next", "--json", "--", &next]);

    let list = stdout_json(&sb.run(&["queue", "list", "--json", "--fields", "index,target"]));
    let targets: Vec<&str> = list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["target"].as_str().unwrap())
        .collect();
    assert_eq!(targets, [TONE, next.as_str(), a.as_str(), b.as_str()]);
}

#[test]
fn r407_player_start_is_idempotent() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("start");
    let dry = stdout_json(&sb.run(&["player", "start", "--dry-run", "--json"]));
    assert_eq!(dry["data"]["action"], "would_start");
    let first = sb.run(&["player", "start", "--json"]);
    assert_eq!(
        code(&first),
        0,
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(stdout_json(&first)["data"]["action"], "started");
    let second = stdout_json(&sb.run(&["player", "start", "--json"]));
    assert_eq!(second["data"]["action"], "already_running");
    let status = stdout_json(&sb.run(&["player", "status", "--json"]));
    assert_eq!(status["data"]["running"], true);
    assert_eq!(status["data"]["playlist_count"], 0);
}

/// Unix only: a Windows pipe vanishes with its server and never goes stale.
#[cfg(unix)]
#[test]
fn r107_stale_socket_is_recovered() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("stale");
    drop(UnixListener::bind(sb.socket()).unwrap()); // leaves a dead socket file
    let status = stdout_json(&sb.run(&["player", "status", "--json"]));
    assert_eq!(status["data"]["socket_state"], "stale");

    let out = sb.run(&["queue", "add", "--json", "--", TONE]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stdout_json(&out)["data"]["player"], "launched");
    let status = stdout_json(&sb.run(&["player", "status", "--json"]));
    assert_eq!(status["data"]["socket_state"], "listening");
}

/// Players whose command line names this sandbox's socket (Linux `/proc`).
#[cfg(target_os = "linux")]
fn players_on(socket: &Path) -> usize {
    let needle = format!("--input-ipc-server={}", socket.display());
    std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|e| std::fs::read(e.path().join("cmdline")).ok())
        .filter(|cmdline| {
            cmdline
                .split(|&b| b == 0)
                .any(|arg| arg == needle.as_bytes())
        })
        .count()
}

#[cfg(target_os = "linux")]
#[test]
fn r106_concurrent_launches_make_one_player() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("race");
    let children: Vec<_> = (0..4)
        .map(|_| {
            sb.cmd(&["queue", "add", "--json", "--", TONE])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let mut launched = 0;
    for child in children {
        let out = child.wait_with_output().unwrap();
        assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
        if stdout_json(&out)["data"]["player"] == "launched" {
            launched += 1;
        }
    }
    assert_eq!(launched, 1);
    assert_eq!(players_on(&sb.socket()), 1);
    let count =
        stdout_json(&sb.run(&["player", "status", "--json"]))["data"]["playlist_count"].clone();
    assert_eq!(count, 4);
}

// umpv on Windows always uses `\\.\pipe\umpv`, not the sandbox pipe.
#[cfg(unix)]
#[test]
fn r113_umpv_joins_a_rendezvous_player() {
    // Never *run* umpv to probe for it: every argument it gets is a file to
    // play, so `umpv --help` would start a player of its own.
    let Some(umpv) = on_path("umpv") else { return };
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("umpv");
    let out = sb.run(&["queue", "add", "--json", "--", TONE]);
    assert_eq!(stdout_json(&out)["data"]["player"], "launched");

    let extra = sb.file("from-umpv.mkv");
    // umpv only connects and sends here; it never starts a player of its own.
    let status = Command::new(umpv)
        .arg(&extra)
        .env("UMPV_SOCKET_DIR", &sb.dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());

    // umpv does not wait for mpv; give the player a moment to process it.
    wait_until(|last| {
        let list = stdout_json(&sb.run(&["queue", "list", "--json"]));
        *last = list["data"].to_string();
        list["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["target"] == extra.as_str())
    });
    assert_eq!(players_on_any(&sb.socket()), 1);
}

#[cfg(target_os = "linux")]
fn players_on_any(socket: &Path) -> usize {
    players_on(socket)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn players_on_any(_socket: &Path) -> usize {
    1
}

/// The other half of R-113: a player started by **umpv** is joined by
/// Rendezvous. Runs only where `umpv` is mpv's plain Python script (as in
/// `mpv-unwrapped`, which the package's check phase uses), because only then
/// can it be pointed at a headless player through `MPV`; a wrapped umpv (the
/// NixOS `mpv` package) forces its own `MPV` and would open a window, so the
/// test skips there rather than doing that.
// umpv on Windows always uses `\\.\pipe\umpv`, not the sandbox pipe.
#[cfg(unix)]
#[test]
fn r113_rendezvous_joins_a_umpv_player() {
    let Some(umpv) = on_path("umpv") else { return };
    // Only the upstream Python script honours our `MPV`: its first line names
    // a python interpreter. A shell wrapper (makeWrapper and the like) sets
    // `MPV` itself, so anything else is skipped rather than run.
    let upstream = std::fs::read(&umpv).is_ok_and(|bytes| {
        let first = bytes.split(|&b| b == b'\n').next().unwrap_or_default();
        first.starts_with(b"#!") && first.windows(6).any(|w| w == b"python")
    });
    if !upstream || !mpv_available() {
        return;
    }
    let sb = Sandbox::new("umpv-first");
    let status = Command::new(&umpv)
        .arg(TONE)
        .env("UMPV_SOCKET_DIR", &sb.dir)
        .env("MPV", HEADLESS_MPV)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());

    // umpv returns as soon as it has spawned mpv; wait for the socket.
    wait_until(|last| {
        let s = stdout_json(&sb.run(&["player", "status", "--json"]));
        *last = s["data"].to_string();
        s["data"]["running"] == true
    });

    let a = sb.file("a.mkv");
    let out = sb.run(&["queue", "add", "--json", "--", &a]);
    assert_eq!(code(&out), 0, "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stdout_json(&out)["data"]["player"], "joined");
    let list = stdout_json(&sb.run(&["queue", "list", "--json", "--fields", "target"]));
    let targets: Vec<&str> = list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["target"].as_str().unwrap())
        .collect();
    assert_eq!(targets, [TONE, a.as_str()]);
    assert_eq!(players_on_any(&sb.socket()), 1);
}

// ---- Destructive commands (M4) ---------------------------------------------

/// Starts a headless player on `TONE` with `extra` files queued behind it.
fn player_with(sb: &Sandbox, extra: &[&str]) -> Vec<String> {
    let first = sb.run(&["queue", "add", "--json", "--", TONE]);
    assert_eq!(
        code(&first),
        0,
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let files: Vec<String> = extra.iter().map(|n| sb.file(n)).collect();
    if !files.is_empty() {
        let mut args = vec!["queue", "add", "--json", "--"];
        args.extend(files.iter().map(String::as_str));
        assert_eq!(code(&sb.run(&args)), 0);
    }
    files
}

fn queued_targets(sb: &Sandbox) -> Vec<String> {
    let list = stdout_json(&sb.run(&["queue", "list", "--json"]));
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["target"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn r402_remove_by_index_with_safeguards() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("remove");
    let files = player_with(&sb, &["a.mkv", "b.mkv", "c.mkv"]);

    // Not a terminal and no --yes: refused, nothing removed, runnable hint.
    let refused = sb.run(&["queue", "remove", "--json", "2"]);
    assert_eq!(code(&refused), 2);
    let err = stderr_error(&refused);
    assert_eq!(err["code"], "MISSING_ARGUMENT");
    assert!(err["hint"].as_str().unwrap().contains("--yes"), "{err}");
    assert_eq!(queued_targets(&sb).len(), 4);

    // Out of range: NOT_FOUND before anything happens.
    let range = sb.run(&["queue", "remove", "--yes", "--json", "9"]);
    assert_eq!(code(&range), 3);
    assert_eq!(stderr_error(&range)["code"], "NOT_FOUND");

    let dry = stdout_json(&sb.run(&["queue", "remove", "--dry-run", "--json", "1", "3"]));
    assert_eq!(dry["data"]["action"], "would_remove");
    assert_eq!(dry["data"]["entries"].as_array().unwrap().len(), 2);
    assert_eq!(queued_targets(&sb).len(), 4);

    let done = sb.run(&["queue", "remove", "--yes", "--json", "3", "1"]);
    assert_eq!(code(&done), 0, "{}", String::from_utf8_lossy(&done.stderr));
    let data = &stdout_json(&done)["data"];
    assert_eq!(data["removed"], 2);
    let removed: Vec<&str> = data["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["target"].as_str().unwrap())
        .collect();
    assert_eq!(removed, [files[0].as_str(), files[2].as_str()]);
    assert_eq!(queued_targets(&sb), [TONE, files[1].as_str()]);
}

#[test]
fn r402_clear_keeps_the_playing_entry() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("clear");
    player_with(&sb, &["a.mkv", "b.mkv"]);

    assert_eq!(code(&sb.run(&["queue", "clear", "--json"])), 2);
    let dry = stdout_json(&sb.run(&["queue", "clear", "--dry-run", "--json"]));
    assert_eq!(dry["data"]["action"], "would_clear");
    assert_eq!(dry["data"]["kept"]["target"], TONE);

    let done = stdout_json(&sb.run(&["queue", "clear", "--yes", "--json"]));
    assert_eq!(done["data"]["action"], "cleared");
    assert_eq!(done["data"]["removed"], 2);
    assert_eq!(queued_targets(&sb), [TONE]);

    // Nothing left to clear: succeeds without asking.
    let again = stdout_json(&sb.run(&["queue", "clear", "--json"]));
    assert_eq!(again["data"]["action"], "nothing_to_clear");
}

#[test]
fn r401_quit_with_safeguards() {
    if !mpv_available() {
        return;
    }
    let sb = Sandbox::new("quit");
    player_with(&sb, &["a.mkv"]);

    let refused = sb.run(&["player", "quit", "--json"]);
    assert_eq!(code(&refused), 2);
    assert_eq!(stderr_error(&refused)["code"], "MISSING_ARGUMENT");

    let dry = stdout_json(&sb.run(&["player", "quit", "--dry-run", "--json"]));
    assert_eq!(dry["data"]["action"], "would_quit");
    assert_eq!(dry["data"]["playlist_count"], 2);
    assert!(dry["data"]["pid"].is_u64());

    let done = sb.run(&["player", "quit", "--yes", "--json"]);
    assert_eq!(code(&done), 0, "{}", String::from_utf8_lossy(&done.stderr));
    assert_eq!(stdout_json(&done)["data"]["action"], "quit");
    let status = stdout_json(&sb.run(&["player", "status", "--json"]));
    assert_eq!(status["data"]["running"], false);

    // Idempotent: no player is not an error.
    let again = sb.run(&["player", "quit", "--json"]);
    assert_eq!(code(&again), 0);
    assert_eq!(stdout_json(&again)["data"]["action"], "not_running");
}
