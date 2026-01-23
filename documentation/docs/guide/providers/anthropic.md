# Anthropic Provider

The Anthropic provider connects PromptDbg to Anthropic's Claude model family, offering strong performance for analysis, reasoning, and long-context tasks.

## Basic Setup

Set the environment variable for auto-detection:

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
promptdbg run my_prompt.toml
```

PromptDbg detects `ANTHROPIC_API_KEY` and defaults to `claude-sonnet-4-20250514`.

!!! note "Detection Priority"

    If both `OPENAI_API_KEY` and `ANTHROPIC_API_KEY` are set, OpenAI takes priority in auto-detection. Use explicit configuration to select Anthropic in this case.

### Explicit Configuration

```toml title="promptdbg.toml"
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 60000
```

## Supported Models

| Model | Context Window | Best For |
|-------|---------------|----------|
| `claude-sonnet-4-20250514` | 200,000 tokens | Balanced quality and speed, general use |
| `claude-opus-4-20250514` | 200,000 tokens | Highest quality, complex analysis |
| `claude-3-5-sonnet-20241022` | 200,000 tokens | Previous-gen balanced model |
| `claude-3-5-haiku-20241022` | 200,000 tokens | Fast responses, cost-efficient |

!!! tip "Model Selection"

    `claude-sonnet-4-20250514` is the recommended default for most PromptDbg workflows. Use `claude-opus-4-20250514` when you need the highest quality analysis, and `claude-3-5-haiku-20241022` for rapid iteration during development.

## Configuration Examples

=== "Default (Sonnet)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Anthropic"
    model = "claude-sonnet-4-20250514"
    api_key_env = "ANTHROPIC_API_KEY"
    timeout_ms = 60000
    ```

=== "High Quality (Opus)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Anthropic"
    model = "claude-opus-4-20250514"
    api_key_env = "ANTHROPIC_API_KEY"
    timeout_ms = 120000
    ```

=== "Fast Iteration (Haiku)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Anthropic"
    model = "claude-3-5-haiku-20241022"
    api_key_env = "ANTHROPIC_API_KEY"
    timeout_ms = 30000
    ```

## Configuration Notes

### Longer Timeouts

Anthropic models, particularly Opus, can take longer to respond than similarly-positioned OpenAI models. This is especially true for long-context inputs or complex reasoning tasks.

| Model | Recommended Timeout | Notes |
|-------|-------------------|-------|
| `claude-3-5-haiku-20241022` | 30,000 ms | Fastest Claude model |
| `claude-sonnet-4-20250514` | 60,000 ms | Good balance of speed and quality |
| `claude-3-5-sonnet-20241022` | 60,000 ms | Previous-gen, similar latency |
| `claude-opus-4-20250514` | 120,000 ms | Slower but highest quality |

!!! warning "Timeout Considerations"

    When using Claude models with long context windows (up to 200K tokens), responses may take significantly longer for large inputs. Increase `timeout_ms` accordingly if you are debugging prompts with extensive context.

### Auto Headers

PromptDbg automatically includes the required Anthropic-specific headers when using the Anthropic provider kind:

- `anthropic-version` -- Set to the latest supported API version
- `x-api-key` -- Populated from your configured API key
- `content-type` -- Set to `application/json`

You do not need to configure these manually. They are handled internally by the Anthropic provider implementation.

### Anthropic-Specific Features

The Anthropic provider in PromptDbg supports:

- **Extended thinking** -- For models that support it, PromptDbg captures and displays thinking blocks in debug output
- **System prompts** -- Mapped correctly to Anthropic's system parameter format
- **Multi-turn conversations** -- Proper role alternation as required by the Anthropic API

## Using as Analysis Provider

Claude models excel at prompt analysis due to their strong instruction-following and reasoning capabilities:

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"

[analysis]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 60000
```

!!! tip "Cross-Model Analysis"

    Using a different provider for analysis than for runtime execution can reveal prompt issues that are model-specific. For example, a prompt that works well with GPT-4 might have ambiguities that Claude's analysis can detect.

## API Key Management

The recommended approach is to use `api_key_env` to reference your environment variable:

```toml title="promptdbg.toml"
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
```

For team environments, consider using a secrets manager and injecting the key at runtime:

```bash
export ANTHROPIC_API_KEY=$(vault kv get -field=key secret/anthropic)
promptdbg run my_prompt.toml
```
