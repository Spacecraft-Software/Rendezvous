# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_rendezvous_global_optspecs
    string join \n json format= E fields= dry-run v/verbose q/quiet no-color color= absolute-time 0/print0 yes version accessible socket= launch-timeout= h/help
end

function __fish_rendezvous_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_rendezvous_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_rendezvous_using_subcommand
    set -l cmd (__fish_rendezvous_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c rendezvous -n "__fish_rendezvous_needs_command" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -a "queue" -d 'The player\'s playlist'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -a "player" -d 'The player process'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -a "schema" -d 'JSON Schema of every command, for tools and LLM function calling'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -a "describe" -d 'Capability manifest and the detected output profile'
complete -c rendezvous -n "__fish_rendezvous_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -f -a "add" -d 'Queue files or URLs into the running player, or start one'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -f -a "list" -d 'List the running player\'s playlist'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -f -a "remove" -d 'Remove entries by index. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -f -a "clear" -d 'Remove every entry except the one playing. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and not __fish_seen_subcommand_from add list remove clear help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l mode -d 'Where the targets go in the playlist' -r -f -a "append\t'After the last entry; start playing if idle (`append-play`)'
next\t'Right after the current entry (`insert-next-play`)'
replace\t'Discard the playlist and play these (`replace`). Destructive'"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l strict -d 'Fail when any local target is missing, instead of skipping it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from add" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from remove" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from clear" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from help" -f -a "add" -d 'Queue files or URLs into the running player, or start one'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from help" -f -a "list" -d 'List the running player\'s playlist'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from help" -f -a "remove" -d 'Remove entries by index. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from help" -f -a "clear" -d 'Remove every entry except the one playing. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand queue; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -f -a "status" -d 'Whether a player is running, its socket, version and queue length'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -f -a "start" -d 'Make sure a player is running, starting an empty one if needed'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -f -a "quit" -d 'Stop the running player; its playlist is lost. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and not __fish_seen_subcommand_from status start quit help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from quit" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from help" -f -a "status" -d 'Whether a player is running, its socket, version and queue length'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from help" -f -a "start" -d 'Make sure a player is running, starting an empty one if needed'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from help" -f -a "quit" -d 'Stop the running player; its playlist is lost. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand player; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand schema" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l format -d 'Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l fields -d 'Restrict output records to these comma-separated fields' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l color -d 'When to color diagnostics' -r -f -a "never\t''
always\t''
auto\t''"
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l socket -d 'Socket path. Default: umpv\'s (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv' -r -F
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l launch-timeout -d 'How long to wait for the launch lock and a new player\'s socket (ISO 8601 duration, at most PT60S)' -r
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l json -d 'Alias for `--format json`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -s E -d 'Alias for `--format explore`: browse the result in a table'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l dry-run -d 'Show what would happen without doing it'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -s v -l verbose -d 'Show every diagnostic, including `[INFO]` narration'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -s q -l quiet -d 'Show errors only'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l no-color -d 'Disable color (same as `--color never`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l absolute-time -d 'Accepted for CLI Standard parity; Rendezvous never renders relative time'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -s 0 -l print0 -d 'NUL-delimit list output (human mode), for `xargs -0`'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l yes -l force -d 'Confirm destructive actions without prompting'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l version -d 'Print version, maintainer and project URL'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -l accessible -d 'Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand describe" -s h -l help -d 'Print help'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and not __fish_seen_subcommand_from queue player schema describe help" -f -a "queue" -d 'The player\'s playlist'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and not __fish_seen_subcommand_from queue player schema describe help" -f -a "player" -d 'The player process'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and not __fish_seen_subcommand_from queue player schema describe help" -f -a "schema" -d 'JSON Schema of every command, for tools and LLM function calling'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and not __fish_seen_subcommand_from queue player schema describe help" -f -a "describe" -d 'Capability manifest and the detected output profile'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and not __fish_seen_subcommand_from queue player schema describe help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from queue" -f -a "add" -d 'Queue files or URLs into the running player, or start one'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from queue" -f -a "list" -d 'List the running player\'s playlist'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from queue" -f -a "remove" -d 'Remove entries by index. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from queue" -f -a "clear" -d 'Remove every entry except the one playing. Destructive'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from player" -f -a "status" -d 'Whether a player is running, its socket, version and queue length'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from player" -f -a "start" -d 'Make sure a player is running, starting an empty one if needed'
complete -c rendezvous -n "__fish_rendezvous_using_subcommand help; and __fish_seen_subcommand_from player" -f -a "quit" -d 'Stop the running player; its playlist is lost. Destructive'
