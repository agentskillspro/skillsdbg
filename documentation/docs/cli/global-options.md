# Global Options

## Synopsis

```
promptdbg [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS] [ARGS...]
```

## Description

Global options are flags that can be applied to any `promptdbg` command. They must appear before the command name in the argument list. These options control output formatting, verbosity, and configuration resolution.

## Options

### --format <FORMAT>

Control the output format for command results.

| Value | Description |
|-------|-------------|
| `pretty` | Human-readable formatted output with colors (default) |
| `json` | Machine-readable JSON output |

```bash
# Human-readable output
promptdbg analyze prompt.md --format pretty

# Machine-readable JSON
promptdbg analyze prompt.md --format json
```

!!! note "Format Availability"
    The `--format` option is supported by most commands. The `lsp` and `dap` commands use their own protocol-specific output formats and ignore this option.

---

### --verbose, -v

Enable debug-level logging output. Log messages are written to stderr so they do not interfere with command output on stdout.

```bash
promptdbg run prompt.md -v
```

Verbose output includes:

- Configuration file resolution steps
- Provider selection and connection details
- Template parsing and rendering stages
- IR generation details
- Timing information for each phase

For more granular control over log levels, use the `RUST_LOG` environment variable instead.

---

### --quiet, -q

Suppress all non-essential output. Only errors and the primary command result are displayed.

```bash
promptdbg analyze prompt.md --quiet
```

!!! info "Precedence"
    If both `--verbose` and `--quiet` are specified, `--quiet` takes precedence.

---

### --config <PATH>

Specify an explicit path to a configuration file. This overrides the default configuration file resolution order.

```bash
promptdbg run prompt.md --config /path/to/custom-config.toml
```

If the specified file does not exist or is invalid, the command exits with code `3`.

## Environment Variables

### OPENAI_API_KEY

API key for the OpenAI provider. When set, PromptDbg automatically detects OpenAI as an available provider.

```bash
export OPENAI_API_KEY="sk-..."
promptdbg run prompt.md
```

---

### ANTHROPIC_API_KEY

API key for the Anthropic provider. When set, PromptDbg automatically detects Anthropic as an available provider.

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
promptdbg run prompt.md
```

---

### RUST_LOG

Controls the log verbosity using the standard Rust `env_logger` / `tracing-subscriber` filter syntax. This provides more granular control than the `--verbose` flag.

| Value | Description |
|-------|-------------|
| `error` | Only errors |
| `warn` | Errors and warnings |
| `info` | General informational messages |
| `debug` | Debug-level detail (equivalent to `-v`) |
| `trace` | Maximum verbosity |
| `promptdbg=debug` | Debug only for PromptDbg (quiet dependencies) |
| `promptdbg=trace,hyper=warn` | Trace PromptDbg, limit HTTP library noise |

```bash
# Trace-level logging for PromptDbg only
RUST_LOG=promptdbg=trace promptdbg run prompt.md

# Debug everything including dependencies
RUST_LOG=debug promptdbg analyze prompt.md

# Focus on template rendering
RUST_LOG=promptdbg::template=trace promptdbg render prompt.md
```

---

### PROMPTDBG_CONFIG

Override the default configuration file resolution with an explicit path. Equivalent to using `--config` on every command.

```bash
export PROMPTDBG_CONFIG="/home/user/.config/promptdbg/custom.toml"
promptdbg config  # Will show this config file
```

!!! note "Option Precedence"
    The `--config` command-line option takes precedence over the `PROMPTDBG_CONFIG` environment variable.

---

### NO_COLOR

When set to any non-empty value, disables colored output in pretty format mode. Follows the [NO_COLOR](https://no-color.org/) convention.

```bash
NO_COLOR=1 promptdbg analyze prompt.md
```

---

## Option Precedence

When the same setting is configurable through multiple mechanisms, the following precedence order applies (highest to lowest):

1. Command-line flags (e.g., `--format json`)
2. Environment variables (e.g., `PROMPTDBG_CONFIG`)
3. Configuration file settings
4. Built-in defaults

## Examples

### Combine Global and Command Options

```bash
promptdbg --format json run prompt.md --context '{"name": "Alice"}'
```

!!! warning "Option Placement"
    Global options must appear before the command name. Placing them after will result in a parse error or them being interpreted as command-specific options.

### Override Config for One Command

```bash
promptdbg --config staging.toml run prompt.md
```

### Quiet Mode in Scripts

```bash
#!/bin/bash
result=$(promptdbg run prompt.md --format json --quiet)
echo "$result" | jq '.response.content'
```

### Full Debug Session

```bash
RUST_LOG=promptdbg=trace promptdbg -v debug prompt.md --stop-on-entry
```

### Environment Setup Script

```bash
# .envrc or shell profile
export OPENAI_API_KEY="sk-..."
export ANTHROPIC_API_KEY="sk-ant-..."
export PROMPTDBG_CONFIG="$HOME/.config/promptdbg/config.toml"
export RUST_LOG="promptdbg=info"
```

## Exit Codes

Global option errors produce the following exit codes:

| Code | Meaning |
|------|---------|
| `2` | Invalid option or unrecognized flag |
| `3` | Configuration file not found or invalid (when `--config` is specified) |

## See Also

- [CLI Overview](index.md) - Command listing and general usage
- [promptdbg config](config.md) - Display resolved configuration
