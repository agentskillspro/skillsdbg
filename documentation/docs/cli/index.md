---
description: PromptDbg CLI reference — all 14 subcommands for running, debugging, analyzing, linting, testing, and stepping through LLM prompts and Claude Skills from the terminal.
---

# CLI Reference

## Synopsis

```
promptdbg [OPTIONS] <COMMAND> [ARGS...]
```

## Description

`promptdbg` is the command-line interface for PromptDbg, a debugging and analysis toolkit for LLM prompt files. It provides commands for executing prompts, interactive debugging, static analysis, template rendering, test generation, and editor integration via LSP and DAP protocols.

The CLI is built with Rust using clap derive macros and follows standard Unix conventions for option parsing, exit codes, and output formatting.

## Installation

### From Cargo

```bash
cargo install promptdbg
```

### From Source

```bash
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg
cargo build --release
```

The binary is located at `target/release/promptdbg`.

### Verify Installation

```bash
promptdbg --version
```

## Command Pattern

All commands follow the general pattern:

```
promptdbg [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS] [ARGS]
```

Global options must appear before the command name. Command-specific options can appear after the command and its positional arguments.

## Commands

| Command | Description |
|---------|-------------|
| [`run`](run.md) | Execute a prompt file with an LLM provider |
| [`debug`](debug.md) | Start an interactive debugging session |
| [`analyze`](analyze.md) | Generate IR and run lint diagnostics |
| [`render`](render.md) | Render a template without LLM execution |
| [`test`](test.md) | Generate test cases for prompt rules |
| [`breakpoints`](breakpoints.md) | Suggest breakpoint locations in a prompt file |
| [`fix`](fix.md) | Preview or apply lint fix suggestions |
| [`config`](config.md) | Display detected provider configuration |
| [`lsp`](lsp.md) | Start the Language Server Protocol daemon |
| [`dap`](dap.md) | Start the Debug Adapter Protocol daemon |
| [`analyze-skill`](analyze-skill.md) | Analyze a single `SKILL.md` file |
| [`validate-skill`](validate-skill.md) | Validate a full skill directory and its references |
| [`run-skill`](run-skill.md) | Execute a skill end-to-end with an LLM provider |
| [`debug-skill`](debug-skill.md) | Step through a skill with phase-by-phase tracing |

## JSON Output Mode

Most commands support structured JSON output via the `--format json` flag. This is useful for scripting, piping into other tools, or programmatic consumption of results.

```bash
# Human-readable output (default)
promptdbg analyze prompt.md

# Machine-readable JSON output
promptdbg analyze prompt.md --format json

# Pipe JSON into jq for filtering
promptdbg analyze prompt.md --format json | jq '.diagnostics[] | select(.severity == "error")'
```

!!! tip "Scripting Best Practice"
    Always use `--format json` when integrating `promptdbg` into scripts or CI pipelines. The JSON schema is stable across minor versions.

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General error (runtime failure, invalid input) |
| `2` | Usage error (invalid arguments, missing required options) |
| `3` | Configuration error (missing API keys, invalid config) |
| `4` | Provider error (LLM API failure, timeout, rate limit) |
| `5` | Analysis error (lint failures with severity "error") |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `OPENAI_API_KEY` | API key for OpenAI provider |
| `ANTHROPIC_API_KEY` | API key for Anthropic provider |
| `PROMPTDBG_CONFIG` | Path to configuration file (overrides default resolution) |
| `RUST_LOG` | Controls log verbosity (e.g., `debug`, `promptdbg=trace`) |
| `NO_COLOR` | Disables colored output when set to any value |

!!! note "Provider Auto-Detection"
    PromptDbg automatically detects available providers by checking for the presence of API key environment variables. Use `promptdbg config` to verify which providers are detected.

## Configuration File

PromptDbg looks for configuration in the following locations (in order of priority):

1. Path specified by `--config` option
2. Path specified by `PROMPTDBG_CONFIG` environment variable
3. `.promptdbg.toml` in the current directory
4. `.promptdbg.toml` in parent directories (walking up to root)
5. `~/.config/promptdbg/config.toml`

## See Also

- [Global Options](global-options.md) - Detailed reference for all global options
- [Getting Started](../getting-started/index.md) - Introductory tutorial
