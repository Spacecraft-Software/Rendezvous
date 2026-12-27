module completions {

  def "nu-complete rendezvous color" [] {
    [ "never" "always" "auto" ]
  }

  # Join the running mpv or launch one: queue files into a single player
  export extern rendezvous [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
    ...targets: string        # Files or URLs to queue; shorthand for `queue add`. Use `--` before a target named `queue`, `player`, `schema` or `describe`: after a flag, such a name is read as a command
  ]

  def "nu-complete rendezvous queue color" [] {
    [ "never" "always" "auto" ]
  }

  # The player's playlist
  export extern "rendezvous queue" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous queue color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  def "nu-complete rendezvous queue add mode" [] {
    [ "append" "next" "replace" ]
  }

  def "nu-complete rendezvous queue add color" [] {
    [ "never" "always" "auto" ]
  }

  # Queue files or URLs into the running player, or start one
  export extern "rendezvous queue add" [
    --mode: string@"nu-complete rendezvous queue add mode" # Where the targets go in the playlist
    --strict                  # Fail when any local target is missing, instead of skipping it
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous queue add color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help (see more with '--help')
    ...targets: string        # Files or URLs to queue
  ]

  def "nu-complete rendezvous queue list color" [] {
    [ "never" "always" "auto" ]
  }

  # List the running player's playlist
  export extern "rendezvous queue list" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous queue list color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  def "nu-complete rendezvous queue remove color" [] {
    [ "never" "always" "auto" ]
  }

  # Remove entries by index. Destructive
  export extern "rendezvous queue remove" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous queue remove color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
    ...indices: string        # 0-based indices, as `queue list` shows them
  ]

  def "nu-complete rendezvous queue clear color" [] {
    [ "never" "always" "auto" ]
  }

  # Remove every entry except the one playing. Destructive
  export extern "rendezvous queue clear" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous queue clear color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous queue help" [
  ]

  # Queue files or URLs into the running player, or start one
  export extern "rendezvous queue help add" [
  ]

  # List the running player's playlist
  export extern "rendezvous queue help list" [
  ]

  # Remove entries by index. Destructive
  export extern "rendezvous queue help remove" [
  ]

  # Remove every entry except the one playing. Destructive
  export extern "rendezvous queue help clear" [
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous queue help help" [
  ]

  def "nu-complete rendezvous player color" [] {
    [ "never" "always" "auto" ]
  }

  # The player process
  export extern "rendezvous player" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous player color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  def "nu-complete rendezvous player status color" [] {
    [ "never" "always" "auto" ]
  }

  # Whether a player is running, its socket, version and queue length
  export extern "rendezvous player status" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous player status color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  def "nu-complete rendezvous player start color" [] {
    [ "never" "always" "auto" ]
  }

  # Make sure a player is running, starting an empty one if needed
  export extern "rendezvous player start" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous player start color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  def "nu-complete rendezvous player quit color" [] {
    [ "never" "always" "auto" ]
  }

  # Stop the running player; its playlist is lost. Destructive
  export extern "rendezvous player quit" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous player quit color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous player help" [
  ]

  # Whether a player is running, its socket, version and queue length
  export extern "rendezvous player help status" [
  ]

  # Make sure a player is running, starting an empty one if needed
  export extern "rendezvous player help start" [
  ]

  # Stop the running player; its playlist is lost. Destructive
  export extern "rendezvous player help quit" [
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous player help help" [
  ]

  def "nu-complete rendezvous schema color" [] {
    [ "never" "always" "auto" ]
  }

  # JSON Schema of every command, for tools and LLM function calling
  export extern "rendezvous schema" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous schema color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
    noun?: string             # Limit to one noun
    verb?: string             # Limit to one verb of that noun
  ]

  def "nu-complete rendezvous describe color" [] {
    [ "never" "always" "auto" ]
  }

  # Capability manifest and the detected output profile
  export extern "rendezvous describe" [
    --json                    # Alias for `--format json`
    --format: string          # Output format: json, jsonl, yaml, csv, explore (schema also takes anthropic, openai, gemini, mcp)
    -E                        # Alias for `--format explore`: browse the result in a table
    --fields: string          # Restrict output records to these comma-separated fields
    --dry-run                 # Show what would happen without doing it
    --verbose(-v)             # Show every diagnostic, including `[INFO]` narration
    --quiet(-q)               # Show errors only
    --no-color                # Disable color (same as `--color never`)
    --color: string@"nu-complete rendezvous describe color" # When to color diagnostics
    --absolute-time           # Accepted for CLI Standard parity; Rendezvous never renders relative time
    --print0(-0)              # NUL-delimit list output (human mode), for `xargs -0`
    --yes                     # Confirm destructive actions without prompting
    --force                   # Confirm destructive actions without prompting
    --version                 # Print version, maintainer and project URL
    --accessible              # Accessible mode: high-contrast colors, no animation (also `SPACECRAFT_A11Y=1`)
    --socket: path            # Socket path. Default: umpv's (`$UMPV_SOCKET_DIR`, `$XDG_RUNTIME_DIR`, `$HOME` or `$TMPDIR`, plus `/.umpv`). An override is not shared with umpv
    --launch-timeout: string  # How long to wait for the launch lock and a new player's socket (ISO 8601 duration, at most PT60S)
    --help(-h)                # Print help
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous help" [
  ]

  # The player's playlist
  export extern "rendezvous help queue" [
  ]

  # Queue files or URLs into the running player, or start one
  export extern "rendezvous help queue add" [
  ]

  # List the running player's playlist
  export extern "rendezvous help queue list" [
  ]

  # Remove entries by index. Destructive
  export extern "rendezvous help queue remove" [
  ]

  # Remove every entry except the one playing. Destructive
  export extern "rendezvous help queue clear" [
  ]

  # The player process
  export extern "rendezvous help player" [
  ]

  # Whether a player is running, its socket, version and queue length
  export extern "rendezvous help player status" [
  ]

  # Make sure a player is running, starting an empty one if needed
  export extern "rendezvous help player start" [
  ]

  # Stop the running player; its playlist is lost. Destructive
  export extern "rendezvous help player quit" [
  ]

  # JSON Schema of every command, for tools and LLM function calling
  export extern "rendezvous help schema" [
  ]

  # Capability manifest and the detected output profile
  export extern "rendezvous help describe" [
  ]

  # Print this message or the help of the given subcommand(s)
  export extern "rendezvous help help" [
  ]

}

export use completions *
