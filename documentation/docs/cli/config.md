# promptdbg config

## Synopsis

```
promptdbg config [OPTIONS]
```

## Description

Display the resolved PromptDbg configuration, including detected LLM providers, configuration file locations, and effective settings. The `config` command is useful for verifying that API keys are detected, understanding which configuration file is active, and troubleshooting provider connectivity issues.

This command does not require a prompt file argument. It inspects the environment and configuration files to report the current state.

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file (overrides auto-detection) |

## Output

The configuration display includes:

| Section | Description |
|---------|-------------|
| **Config File** | Path to the resolved configuration file (or "none") |
| **Providers** | Detected LLM providers and their status |
| **Defaults** | Default settings (format, model, temperature) |
| **Paths** | Resolved paths for templates and output |
| **Environment** | Relevant environment variables detected |

### Provider Auto-Detection

PromptDbg detects providers by checking for API key environment variables:

| Provider | Environment Variable | Status Values |
|----------|---------------------|---------------|
| OpenAI | `OPENAI_API_KEY` | `available`, `not_configured` |
| Anthropic | `ANTHROPIC_API_KEY` | `available`, `not_configured` |

!!! tip "Verifying Provider Setup"
    Run `promptdbg config` after setting up API keys to confirm that PromptDbg can detect them. The `available` status confirms the key is set but does not validate it against the provider's API.

## Examples

### Basic Configuration Display

```bash
promptdbg config
```

??? example "Pretty Output"
    ```
    PromptDbg Configuration
    =======================

    Config File: /home/user/project/.promptdbg.toml

    Providers:
      openai:    available (OPENAI_API_KEY set)
      anthropic: available (ANTHROPIC_API_KEY set)

    Defaults:
      format:      pretty
      model:       gpt-4 (from config file)
      temperature: 0.7

    Paths:
      config:    /home/user/project/.promptdbg.toml
      templates: /home/user/project/prompts/

    Environment:
      OPENAI_API_KEY:    [set] (sk-...abc)
      ANTHROPIC_API_KEY: [set] (sk-ant-...xyz)
      PROMPTDBG_CONFIG:  [not set]
      RUST_LOG:          [not set]
      NO_COLOR:          [not set]
    ```

### JSON Output

```bash
promptdbg config --format json
```

??? example "JSON Output"
    ```json
    {
      "config_file": "/home/user/project/.promptdbg.toml",
      "providers": {
        "openai": {
          "status": "available",
          "env_var": "OPENAI_API_KEY",
          "key_prefix": "sk-...abc"
        },
        "anthropic": {
          "status": "available",
          "env_var": "ANTHROPIC_API_KEY",
          "key_prefix": "sk-ant-...xyz"
        }
      },
      "defaults": {
        "format": "pretty",
        "model": "gpt-4",
        "temperature": 0.7
      },
      "paths": {
        "config": "/home/user/project/.promptdbg.toml",
        "templates": "/home/user/project/prompts/"
      },
      "environment": {
        "OPENAI_API_KEY": { "set": true, "prefix": "sk-...abc" },
        "ANTHROPIC_API_KEY": { "set": true, "prefix": "sk-ant-...xyz" },
        "PROMPTDBG_CONFIG": { "set": false },
        "RUST_LOG": { "set": false },
        "NO_COLOR": { "set": false }
      }
    }
    ```

!!! note "Security"
    API keys are never displayed in full. Only a prefix and suffix are shown for identification purposes.

### With Custom Config Path

Verify a specific configuration file:

```bash
promptdbg config --config /path/to/custom-config.toml
```

### No Configuration Found

When no configuration file or providers are detected:

```bash
promptdbg config
```

```
PromptDbg Configuration
=======================

Config File: none (no .promptdbg.toml found)

Providers:
  openai:    not_configured (OPENAI_API_KEY not set)
  anthropic: not_configured (ANTHROPIC_API_KEY not set)

Defaults:
  format:      pretty
  model:       (none - no provider available)
  temperature: 0.7

WARNING: No providers configured. Set OPENAI_API_KEY or ANTHROPIC_API_KEY.
```

### Troubleshooting Provider Issues

```bash
# Check configuration with verbose logging
promptdbg config -v

# Verify specific config file is being loaded
PROMPTDBG_CONFIG=/path/to/config.toml promptdbg config
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Configuration displayed successfully |
| `2` | Invalid arguments |
| `3` | Configuration file specified but not found or invalid |

## See Also

- [CLI Overview](index.md) - Configuration file resolution order
- [Global Options](global-options.md) - Environment variables reference
- [promptdbg run](run.md) - Execute prompts using configured providers
