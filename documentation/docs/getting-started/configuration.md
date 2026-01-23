---
icon: material/cog
---

# Configuration

PromptDbg is designed to work with zero configuration for common setups, but offers fine-grained control when you need it. This page covers environment variables, the `promptdbg.toml` config file, per-file annotations, and configuration precedence.

---

## Zero-Config Setup

!!! success "Just set an API key and go"

    PromptDbg auto-detects your provider by checking for known environment variables. If you have `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` set, the tool will automatically configure itself.

```bash title="Minimal setup"
export OPENAI_API_KEY="sk-..."
promptdbg run hello.prompt.rtpl --context '{"name": "World"}'
```

Auto-detection checks the following in order:

1. `OPENAI_API_KEY` -- selects OpenAI with default model `gpt-4`
2. `ANTHROPIC_API_KEY` -- selects Anthropic with default model `claude-sonnet-4-20250514`
3. Local endpoint at `http://localhost:11434` -- selects Ollama/local model

---

## Environment Variables

| Variable | Purpose | Example |
|----------|---------|---------|
| `OPENAI_API_KEY` | OpenAI provider authentication | `sk-abc123...` |
| `ANTHROPIC_API_KEY` | Anthropic provider authentication | `sk-ant-abc123...` |
| `PROMPTDBG_PROVIDER` | Override auto-detected provider | `openai`, `anthropic`, `local` |
| `PROMPTDBG_MODEL` | Override default model | `gpt-4`, `claude-sonnet-4-20250514` |
| `PROMPTDBG_CONFIG` | Path to config file | `./promptdbg.toml` |
| `PROMPTDBG_CACHE_DIR` | Cache directory location | `~/.cache/promptdbg` |
| `PROMPTDBG_LOG_LEVEL` | Logging verbosity | `debug`, `info`, `warn`, `error` |
| `PROMPTDBG_TIMEOUT` | Default request timeout (seconds) | `30` |

!!! warning "Keep API keys secure"

    Never commit API keys to version control. Use `.env` files (added to `.gitignore`) or your system's secret manager.

---

## Config File: `promptdbg.toml`

For persistent configuration, create a `promptdbg.toml` file in your project root or home directory.

### Full Example

```toml title="promptdbg.toml"
[provider]
name = "openai"                    # Provider name: openai, anthropic, local, custom
model = "gpt-4"                    # Model identifier
api_key_env = "OPENAI_API_KEY"     # Env var holding the API key (1)
base_url = ""                      # Custom endpoint URL (optional)
timeout = 30                       # Request timeout in seconds
max_retries = 3                    # Retry count on transient failures

[provider.parameters]              # (2)!
temperature = 0.7
max_tokens = 2048
top_p = 1.0

[analysis]
enabled = true                     # Enable SLM analysis
provider = "openai"                # Provider for the analysis SLM (3)
model = "gpt-4"
auto_lint = true                   # Lint on file save
auto_ir = true                     # Generate IR on file save
suggest_breakpoints = true         # Auto-suggest breakpoints
suggest_tests = true               # Auto-suggest test cases

[cache]
enabled = true                     # Enable content-addressed caching
directory = ".promptdbg/cache"     # Cache storage location
ttl = 3600                         # Cache entry TTL in seconds
max_size_mb = 500                  # Maximum cache size

[telemetry]
enabled = true                     # Collect local metrics
metrics_file = ".promptdbg/metrics.json"
```

1. The API key is read from this environment variable at runtime -- the key itself is never stored in the config file.
2. Provider-specific parameters passed directly to the LLM API.
3. The analysis engine can use a different provider/model than the runtime execution provider.

### The `[provider]` Section

=== "OpenAI"

    ```toml
    [provider]
    name = "openai"
    model = "gpt-4"
    api_key_env = "OPENAI_API_KEY"
    ```

=== "Anthropic"

    ```toml
    [provider]
    name = "anthropic"
    model = "claude-sonnet-4-20250514"
    api_key_env = "ANTHROPIC_API_KEY"
    ```

=== "Local (Ollama)"

    ```toml
    [provider]
    name = "local"
    model = "llama3"
    base_url = "http://localhost:11434"
    ```

=== "Custom HTTP"

    ```toml
    [provider]
    name = "custom"
    model = "my-model"
    base_url = "https://my-llm-api.example.com/v1"
    api_key_env = "CUSTOM_API_KEY"
    ```

### The `[analysis]` Section

The analysis section configures the SLM (Small Language Model) engine used for IR generation, linting, test generation, and breakpoint suggestions.

```toml
[analysis]
enabled = true
provider = "openai"          # Can differ from runtime provider
model = "gpt-4"
auto_lint = true             # Run lint on file save
auto_ir = true               # Generate IR on file save
suggest_breakpoints = true   # Suggest breakpoints for rules
suggest_tests = true         # Generate test case suggestions
```

!!! tip "Use a cheaper model for analysis"

    The analysis engine works well with smaller, faster models. Consider using `gpt-3.5-turbo` or a local model for analysis while using `gpt-4` for runtime execution:

    ```toml
    [provider]
    name = "openai"
    model = "gpt-4"

    [analysis]
    provider = "openai"
    model = "gpt-3.5-turbo"
    ```

---

## Configuration Precedence

When multiple configuration sources are present, PromptDbg resolves them in the following order (highest priority first):

```mermaid
graph TD
    A["1. Launch config (VS Code)"] --> B["2. File annotations (// @provider)"]
    B --> C["3. Workspace config (./promptdbg.toml)"]
    C --> D["4. Editor settings (VS Code settings.json)"]
    D --> E["5. User config (~/.config/promptdbg/config.toml)"]
    E --> F["6. Environment variables"]
    F --> G["7. Auto-detection"]
```

| Priority | Source | Scope |
|----------|--------|-------|
| 1 (highest) | VS Code launch configuration | Per debug session |
| 2 | File annotations (`// @provider`) | Per file |
| 3 | Workspace `promptdbg.toml` | Per project |
| 4 | VS Code `settings.json` | Per editor |
| 5 | User config `~/.config/promptdbg/config.toml` | Per user |
| 6 | Environment variables | Per shell session |
| 7 (lowest) | Auto-detection | Global fallback |

!!! note "Precedence in practice"

    A `// @provider anthropic` annotation in a file overrides the workspace `promptdbg.toml` setting, but a VS Code launch configuration overrides both.

---

## Per-File Annotations

Override configuration on a per-file basis using annotations at the top of your `.prompt.rtpl` file:

```text title="annotations.prompt.rtpl"
// @provider openai model=gpt-4 temperature=0.9
// @analysis model=gpt-3.5-turbo
// @cache ttl=7200
// @timeout 60
```

### Available Annotation Keys

| Annotation | Parameters | Description |
|------------|-----------|-------------|
| `@provider` | `<name> [model=...] [temperature=...] [max_tokens=...]` | Set provider and model parameters |
| `@analysis` | `[model=...] [enabled=true\|false]` | Override analysis settings |
| `@cache` | `[enabled=true\|false] [ttl=...]` | Override cache settings |
| `@timeout` | `<seconds>` | Set request timeout |

??? example "Complete annotated template"

    ```text title="example.prompt.rtpl"
    // @provider anthropic model=claude-sonnet-4-20250514 temperature=0.3
    // @analysis model=claude-haiku-4-20250514 enabled=true
    // @cache ttl=1800
    // @timeout 45
    // @context ./example.context.json

    // @rule RULE:SYSTEM_PROMPT
    You are a coding assistant specializing in Rust.

    // @condition COND:HAS_CODE code_snippet != ""
    {% if code_snippet %}
    Review this code:
    {{ code_snippet }}
    {% endif %}
    ```

---

## Validating Configuration

Use the `config` command to inspect and validate your resolved configuration:

```bash title="Show resolved config"
promptdbg config show
```

```bash title="Validate config file"
promptdbg config validate
```

```text title="Example output of config show"
Provider:
  name: openai
  model: gpt-4
  timeout: 30s

Analysis:
  enabled: true
  provider: openai
  model: gpt-3.5-turbo

Cache:
  enabled: true
  directory: .promptdbg/cache
  ttl: 3600s

Source: ./promptdbg.toml (workspace)
```

---

## Next Steps

- [Troubleshooting](troubleshooting.md) -- Fix common configuration issues
- [Providers Guide](../guide/providers/index.md) -- Detailed provider setup and comparison
