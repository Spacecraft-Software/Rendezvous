
use builtin;
use str;

set edit:completion:arg-completer[rendezvous] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'rendezvous'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'rendezvous'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
            cand queue 'The player''s playlist'
            cand player 'The player process'
            cand schema 'JSON Schema of every command, for tools and LLM function calling'
            cand describe 'Capability manifest and the detected output profile'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;queue'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
            cand add 'Queue files or URLs into the running player, or start one'
            cand list 'List the running player''s playlist'
            cand remove 'Remove entries by index. Destructive'
            cand clear 'Remove every entry except the one playing. Destructive'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;queue;add'= {
            cand --mode 'Where the targets go in the playlist'
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --strict 'Fail when any local target is missing, instead of skipping it'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'rendezvous;queue;list'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;queue;remove'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;queue;clear'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;queue;help'= {
            cand add 'Queue files or URLs into the running player, or start one'
            cand list 'List the running player''s playlist'
            cand remove 'Remove entries by index. Destructive'
            cand clear 'Remove every entry except the one playing. Destructive'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;queue;help;add'= {
        }
        &'rendezvous;queue;help;list'= {
        }
        &'rendezvous;queue;help;remove'= {
        }
        &'rendezvous;queue;help;clear'= {
        }
        &'rendezvous;queue;help;help'= {
        }
        &'rendezvous;player'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
            cand status 'Whether a player is running, its socket, version and queue length'
            cand start 'Make sure a player is running, starting an empty one if needed'
            cand quit 'Stop the running player; its playlist is lost. Destructive'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;player;status'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;player;start'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;player;quit'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;player;help'= {
            cand status 'Whether a player is running, its socket, version and queue length'
            cand start 'Make sure a player is running, starting an empty one if needed'
            cand quit 'Stop the running player; its playlist is lost. Destructive'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;player;help;status'= {
        }
        &'rendezvous;player;help;start'= {
        }
        &'rendezvous;player;help;quit'= {
        }
        &'rendezvous;player;help;help'= {
        }
        &'rendezvous;schema'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;describe'= {
            cand --format 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)'
            cand --fields 'Restrict output records to these comma-separated fields'
            cand --color 'When to color diagnostics'
            cand --socket 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv'
            cand --launch-timeout 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)'
            cand --json 'Alias for `--format json`'
            cand -E 'Alias for `--format explore`: browse the result in a table'
            cand --dry-run 'Show what would happen without doing it'
            cand -v 'Show every diagnostic, including `[INFO]` narration'
            cand --verbose 'Show every diagnostic, including `[INFO]` narration'
            cand -q 'Show errors only'
            cand --quiet 'Show errors only'
            cand --no-color 'Disable color (same as `--color never`)'
            cand --absolute-time 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
            cand -0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --print0 'NUL-delimit list output (human mode), for `xargs -0`'
            cand --yes 'Confirm destructive actions without prompting'
            cand --force 'Confirm destructive actions without prompting'
            cand --version 'Print version, maintainer and project URL'
            cand --accessible 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'rendezvous;help'= {
            cand queue 'The player''s playlist'
            cand player 'The player process'
            cand schema 'JSON Schema of every command, for tools and LLM function calling'
            cand describe 'Capability manifest and the detected output profile'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'rendezvous;help;queue'= {
            cand add 'Queue files or URLs into the running player, or start one'
            cand list 'List the running player''s playlist'
            cand remove 'Remove entries by index. Destructive'
            cand clear 'Remove every entry except the one playing. Destructive'
        }
        &'rendezvous;help;queue;add'= {
        }
        &'rendezvous;help;queue;list'= {
        }
        &'rendezvous;help;queue;remove'= {
        }
        &'rendezvous;help;queue;clear'= {
        }
        &'rendezvous;help;player'= {
            cand status 'Whether a player is running, its socket, version and queue length'
            cand start 'Make sure a player is running, starting an empty one if needed'
            cand quit 'Stop the running player; its playlist is lost. Destructive'
        }
        &'rendezvous;help;player;status'= {
        }
        &'rendezvous;help;player;start'= {
        }
        &'rendezvous;help;player;quit'= {
        }
        &'rendezvous;help;schema'= {
        }
        &'rendezvous;help;describe'= {
        }
        &'rendezvous;help;help'= {
        }
    ]
    $completions[$command]
}
