
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'rendezvous' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'rendezvous'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'rendezvous' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('queue', 'queue', [CompletionResultType]::ParameterValue, 'The player''s playlist')
            [CompletionResult]::new('player', 'player', [CompletionResultType]::ParameterValue, 'The player process')
            [CompletionResult]::new('schema', 'schema', [CompletionResultType]::ParameterValue, 'JSON Schema of every command, for tools and LLM function calling')
            [CompletionResult]::new('describe', 'describe', [CompletionResultType]::ParameterValue, 'Capability manifest and the detected output profile')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;queue' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Queue files or URLs into the running player, or start one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the running player''s playlist')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove entries by index. Destructive')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every entry except the one playing. Destructive')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;queue;add' {
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Where the targets go in the playlist')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Fail when any local target is missing, instead of skipping it')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'rendezvous;queue;list' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;queue;remove' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;queue;clear' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;queue;help' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Queue files or URLs into the running player, or start one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the running player''s playlist')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove entries by index. Destructive')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every entry except the one playing. Destructive')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;queue;help;add' {
            break
        }
        'rendezvous;queue;help;list' {
            break
        }
        'rendezvous;queue;help;remove' {
            break
        }
        'rendezvous;queue;help;clear' {
            break
        }
        'rendezvous;queue;help;help' {
            break
        }
        'rendezvous;player' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether a player is running, its socket, version and queue length')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Make sure a player is running, starting an empty one if needed')
            [CompletionResult]::new('quit', 'quit', [CompletionResultType]::ParameterValue, 'Stop the running player; its playlist is lost. Destructive')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;player;status' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;player;start' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;player;quit' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;player;help' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether a player is running, its socket, version and queue length')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Make sure a player is running, starting an empty one if needed')
            [CompletionResult]::new('quit', 'quit', [CompletionResultType]::ParameterValue, 'Stop the running player; its playlist is lost. Destructive')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;player;help;status' {
            break
        }
        'rendezvous;player;help;start' {
            break
        }
        'rendezvous;player;help;quit' {
            break
        }
        'rendezvous;player;help;help' {
            break
        }
        'rendezvous;schema' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;describe' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)')
            [CompletionResult]::new('--fields', '--fields', [CompletionResultType]::ParameterName, 'Restrict output records to these comma-separated fields')
            [CompletionResult]::new('--color', '--color', [CompletionResultType]::ParameterName, 'When to color diagnostics')
            [CompletionResult]::new('--socket', '--socket', [CompletionResultType]::ParameterName, 'Socket path. Default: umpv''s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv')
            [CompletionResult]::new('--launch-timeout', '--launch-timeout', [CompletionResultType]::ParameterName, 'How long to wait for the launch lock and a new player''s socket (ISO 8601 duration, at most PT60S)')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Alias for `--format json`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Alias for `--format explore`: browse the result in a table')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Show what would happen without doing it')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show every diagnostic, including `[INFO]` narration')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Show errors only')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color (same as `--color never`)')
            [CompletionResult]::new('--absolute-time', '--absolute-time', [CompletionResultType]::ParameterName, 'Accepted for CLI Standard parity; Rendezvous never renders relative time')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--print0', '--print0', [CompletionResultType]::ParameterName, 'NUL-delimit list output (human mode), for `xargs -0`')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Confirm destructive actions without prompting')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version, maintainer and project URL')
            [CompletionResult]::new('--accessible', '--accessible', [CompletionResultType]::ParameterName, 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rendezvous;help' {
            [CompletionResult]::new('queue', 'queue', [CompletionResultType]::ParameterValue, 'The player''s playlist')
            [CompletionResult]::new('player', 'player', [CompletionResultType]::ParameterValue, 'The player process')
            [CompletionResult]::new('schema', 'schema', [CompletionResultType]::ParameterValue, 'JSON Schema of every command, for tools and LLM function calling')
            [CompletionResult]::new('describe', 'describe', [CompletionResultType]::ParameterValue, 'Capability manifest and the detected output profile')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rendezvous;help;queue' {
            [CompletionResult]::new('add', 'add', [CompletionResultType]::ParameterValue, 'Queue files or URLs into the running player, or start one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the running player''s playlist')
            [CompletionResult]::new('remove', 'remove', [CompletionResultType]::ParameterValue, 'Remove entries by index. Destructive')
            [CompletionResult]::new('clear', 'clear', [CompletionResultType]::ParameterValue, 'Remove every entry except the one playing. Destructive')
            break
        }
        'rendezvous;help;queue;add' {
            break
        }
        'rendezvous;help;queue;list' {
            break
        }
        'rendezvous;help;queue;remove' {
            break
        }
        'rendezvous;help;queue;clear' {
            break
        }
        'rendezvous;help;player' {
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Whether a player is running, its socket, version and queue length')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Make sure a player is running, starting an empty one if needed')
            [CompletionResult]::new('quit', 'quit', [CompletionResultType]::ParameterValue, 'Stop the running player; its playlist is lost. Destructive')
            break
        }
        'rendezvous;help;player;status' {
            break
        }
        'rendezvous;help;player;start' {
            break
        }
        'rendezvous;help;player;quit' {
            break
        }
        'rendezvous;help;schema' {
            break
        }
        'rendezvous;help;describe' {
            break
        }
        'rendezvous;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
