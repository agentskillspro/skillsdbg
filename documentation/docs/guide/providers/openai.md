# OpenAI Provider

The OpenAI provider connects PromptDbg to OpenAI's API, supporting the full GPT model family including GPT-4, GPT-4o, and the o1 reasoning models.

## Basic Setup

The simplest way to use OpenAI is through environment variable auto-detection:

```bash
export OPENAI_API_KEY="sk-..."
promptdbg run my_prompt.toml
```

PromptDbg automatically detects `OPENAI_API_KEY` and defaults to `gpt-4`.

### Explicit Configuration

For more control, define the provider in your project config:

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"
model = "gpt-4"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000
```

## Supported Models

| Model | Context Window | Best For |
|-------|---------------|----------|
| `gpt-4` | 8,192 tokens | High-quality reasoning, complex prompts |
| `gpt-4-turbo` | 128,000 tokens | Long-context tasks, faster than gpt-4 |
| `gpt-4o` | 128,000 tokens | Balanced speed and quality, multimodal |
| `gpt-3.5-turbo` | 16,385 tokens | Fast iteration, cost-sensitive tasks |
| `o1-preview` | 128,000 tokens | Advanced reasoning, chain-of-thought |
| `o1-mini` | 128,000 tokens | Lightweight reasoning tasks |

!!! tip "Model Selection"

    For debugging workflows, `gpt-4o` offers the best balance of speed and quality. Use `gpt-3.5-turbo` for rapid iteration during prompt development, then validate with `gpt-4` before production.

## Configuration Examples

=== "Development"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "OpenAI"
    model = "gpt-4o"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 30000
    ```

=== "Cost-Optimized"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "OpenAI"
    model = "gpt-3.5-turbo"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 15000
    ```

=== "Reasoning Tasks"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "OpenAI"
    model = "o1-preview"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 120000
    ```

## Azure OpenAI

For Azure OpenAI deployments, use the `CustomHttp` provider kind with your Azure endpoint:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "my-gpt4-deployment"
endpoint = "https://my-resource.openai.azure.com/openai/deployments/my-gpt4-deployment/chat/completions?api-version=2024-02-01"
api_key_env = "AZURE_OPENAI_API_KEY"
timeout_ms = 30000

[provider.headers]
"api-key" = "${AZURE_OPENAI_API_KEY}"
```

!!! info "Azure Deployment Names"

    The `model` field should match your Azure deployment name, not the underlying OpenAI model name. The `endpoint` must include the full deployment path and API version query parameter.

See the [Custom HTTP](custom-http.md) page for more details on Azure OpenAI configuration.

## Timeout Recommendations

| Model | Recommended Timeout | Notes |
|-------|-------------------|-------|
| `gpt-3.5-turbo` | 15,000 ms | Fast responses, rarely needs more |
| `gpt-4` | 30,000 ms | Slower but higher quality |
| `gpt-4-turbo` | 30,000 ms | Similar latency to gpt-4 |
| `gpt-4o` | 30,000 ms | Generally fast, occasional spikes |
| `o1-preview` | 120,000 ms | Reasoning takes significantly longer |
| `o1-mini` | 60,000 ms | Faster than o1-preview |

!!! warning "Reasoning Model Timeouts"

    The `o1-preview` and `o1-mini` models perform internal chain-of-thought reasoning that can take considerably longer than standard completions. Set timeouts of at least 60 seconds for these models.

## Endpoint Override

To point at a custom OpenAI-compatible endpoint (such as a proxy or gateway):

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"
model = "gpt-4"
endpoint = "https://my-proxy.internal.company.com/v1/chat/completions"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000
```

## Using as Analysis Provider

OpenAI models work well as the analysis provider for IR generation and linting:

```toml title="promptdbg.toml"
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"

[analysis]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000
```

This configuration uses Anthropic for runtime execution and OpenAI for analysis, which can be useful for cross-model validation of prompt quality.
