# Providers

PromptDbg supports multiple LLM providers through a unified configuration interface. The provider system is designed around a **zero-config philosophy** -- in most cases, you only need to set an environment variable and PromptDbg handles the rest.

## Zero-Config Philosophy

PromptDbg follows the principle of least configuration. Rather than requiring explicit setup files for every project, the tool automatically detects your available providers by scanning environment variables at startup.

```bash
# This is all you need for most setups
export OPENAI_API_KEY="sk-..."
promptdbg run my_prompt.toml
```

No provider block, no TOML config, no endpoint URLs. PromptDbg detects the key, selects an appropriate default model, and connects.

## Auto-Detection

When no explicit provider configuration is found, PromptDbg scans environment variables in the following order:

| Priority | Environment Variable | Provider | Default Model |
|----------|---------------------|----------|---------------|
| 1 | `OPENAI_API_KEY` | OpenAI | `gpt-4` |
| 2 | `ANTHROPIC_API_KEY` | Anthropic | `claude-sonnet-4-20250514` |
| 3 | `TOGETHER_API_KEY` | CustomHttp (Together AI) | Auto-detected |
| 4 | `GROQ_API_KEY` | CustomHttp (Groq) | Auto-detected |

!!! info "First Match Wins"

    Auto-detection stops at the first matching environment variable. If you have both `OPENAI_API_KEY` and `ANTHROPIC_API_KEY` set, OpenAI will be used by default. Use explicit configuration to override this behavior.

## Runtime vs Analysis Providers

PromptDbg uses two provider slots:

- **`[provider]`** -- The runtime provider used for executing prompts during debugging sessions.
- **`[analysis]`** -- The provider used for IR generation, linting suggestions, and quality analysis.

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"
model = "gpt-4"
api_key_env = "OPENAI_API_KEY"

[analysis]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
```

!!! note "Analysis Defaults"

    If `[analysis]` is omitted, PromptDbg defaults to using the same provider configured in `[provider]`. This is perfectly fine for most workflows.

## Configuration Sources

Provider settings are resolved from multiple sources with the following precedence (highest to lowest):

1. **CLI flags** -- `--provider`, `--model`, `--api-key`
2. **Project config** -- `promptdbg.toml` in the project root
3. **User config** -- `~/.config/promptdbg/config.toml`
4. **Environment variables** -- Auto-detection as described above

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"           # OpenAI | Anthropic | CustomHttp | Local
model = "gpt-4"
endpoint = ""             # Optional endpoint override
api_key = ""              # Literal key (not recommended)
api_key_env = "KEY_VAR"   # Environment variable name
timeout_ms = 30000
```

!!! warning "API Key Security"

    Avoid using the `api_key` field with literal keys in config files that may be committed to version control. Prefer `api_key_env` to reference an environment variable by name.

## Quick Setup

=== "OpenAI"

    ```bash
    export OPENAI_API_KEY="sk-..."
    promptdbg run my_prompt.toml
    ```

=== "Anthropic"

    ```bash
    export ANTHROPIC_API_KEY="sk-ant-..."
    promptdbg run my_prompt.toml
    ```

=== "Local (Ollama)"

    ```bash
    ollama serve &
    ollama pull llama3

    # Explicit config required for local models
    promptdbg run my_prompt.toml --provider local --model llama3
    ```

## Provider Types

Explore each provider type in detail:

- **[OpenAI](openai.md)** -- GPT-4, GPT-4o, and Azure OpenAI deployments
- **[Anthropic](anthropic.md)** -- Claude model family
- **[Custom HTTP](custom-http.md)** -- OpenAI-compatible endpoints (Together, Groq, OpenRouter)
- **[Local Models](local.md)** -- Ollama, LM Studio, and vLLM
- **[Comparison](comparison.md)** -- Feature comparison and recommendations
