# Custom HTTP Provider

The `CustomHttp` provider allows PromptDbg to connect to any OpenAI-compatible API endpoint. This includes hosted inference platforms like Together AI, Groq, and OpenRouter, as well as enterprise deployments like Azure OpenAI.

## Overview

Any service that implements the OpenAI chat completions API format can be used with `CustomHttp`:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "model-name"
endpoint = "https://api.example.com/v1/chat/completions"
api_key_env = "API_KEY_VAR"
timeout_ms = 30000
```

The provider sends standard OpenAI-format requests and parses standard OpenAI-format responses, making it compatible with the vast majority of inference services.

## OpenAI-Compatible Endpoints

Most hosted inference providers expose an OpenAI-compatible API. The key differences are typically:

- **Endpoint URL** -- Each provider has its own base URL
- **API key** -- Each provider issues its own keys
- **Model names** -- Model identifiers vary by provider

PromptDbg handles the request/response format automatically; you only need to configure these three values.

## Custom Headers

Some providers require additional headers beyond the standard `Authorization: Bearer` token. Use the `[provider.headers]` table to add them:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "my-model"
endpoint = "https://api.example.com/v1/chat/completions"
api_key_env = "EXAMPLE_API_KEY"
timeout_ms = 30000

[provider.headers]
"X-Custom-Header" = "value"
"X-Request-Source" = "promptdbg"
```

!!! info "Environment Variable Expansion"

    Header values support environment variable expansion using `${VAR_NAME}` syntax. This is useful for dynamic values like API keys that should not be stored in config files.

    ```toml
    [provider.headers]
    "api-key" = "${AZURE_OPENAI_API_KEY}"
    ```

## Provider Examples

### Together AI

[Together AI](https://together.ai) hosts a wide range of open-source models with an OpenAI-compatible API.

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "meta-llama/Llama-3-70b-chat-hf"
endpoint = "https://api.together.xyz/v1/chat/completions"
api_key_env = "TOGETHER_API_KEY"
timeout_ms = 30000
```

!!! tip "Together AI Auto-Detection"

    If `TOGETHER_API_KEY` is set and no higher-priority provider is detected, PromptDbg automatically configures a CustomHttp provider pointing to Together AI.

Popular Together AI models:

| Model | Identifier |
|-------|-----------|
| Llama 3 70B | `meta-llama/Llama-3-70b-chat-hf` |
| Llama 3 8B | `meta-llama/Llama-3-8b-chat-hf` |
| Mixtral 8x7B | `mistralai/Mixtral-8x7B-Instruct-v0.1` |
| Qwen 2 72B | `Qwen/Qwen2-72B-Instruct` |

### Groq

[Groq](https://groq.com) provides ultra-low-latency inference using custom LPU hardware.

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "llama3-70b-8192"
endpoint = "https://api.groq.com/openai/v1/chat/completions"
api_key_env = "GROQ_API_KEY"
timeout_ms = 10000
```

!!! tip "Groq Auto-Detection"

    If `GROQ_API_KEY` is set and no higher-priority provider is detected, PromptDbg automatically configures a CustomHttp provider pointing to Groq.

Popular Groq models:

| Model | Identifier | Context |
|-------|-----------|---------|
| Llama 3 70B | `llama3-70b-8192` | 8,192 tokens |
| Llama 3 8B | `llama3-8b-8192` | 8,192 tokens |
| Mixtral 8x7B | `mixtral-8x7b-32768` | 32,768 tokens |
| Gemma 7B | `gemma-7b-it` | 8,192 tokens |

!!! note "Groq Timeouts"

    Groq's LPU inference is significantly faster than GPU-based providers. A timeout of 10,000 ms is usually sufficient even for large models.

### OpenRouter

[OpenRouter](https://openrouter.ai) provides a unified API for accessing models from multiple providers with automatic fallback.

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "openai/gpt-4o"
endpoint = "https://openrouter.ai/api/v1/chat/completions"
api_key_env = "OPENROUTER_API_KEY"
timeout_ms = 45000

[provider.headers]
"HTTP-Referer" = "https://your-app.com"
"X-Title" = "PromptDbg Session"
```

!!! info "OpenRouter Headers"

    OpenRouter recommends including `HTTP-Referer` and `X-Title` headers for better request attribution and priority routing.

Popular OpenRouter model identifiers:

| Provider/Model | Identifier |
|---------------|-----------|
| OpenAI GPT-4o | `openai/gpt-4o` |
| Anthropic Claude Sonnet | `anthropic/claude-sonnet-4-20250514` |
| Meta Llama 3 70B | `meta-llama/llama-3-70b-instruct` |
| Google Gemini Pro | `google/gemini-pro` |

## Azure OpenAI

Azure OpenAI uses a different URL structure and authentication method than the standard OpenAI API.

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

!!! warning "Azure Authentication"

    Azure OpenAI uses the `api-key` header instead of the standard `Authorization: Bearer` format. You must explicitly set this header in the `[provider.headers]` section.

### Azure Configuration Details

| Field | Value |
|-------|-------|
| `model` | Your Azure deployment name |
| `endpoint` | Full deployment URL with API version |
| `api-key` header | Your Azure OpenAI resource key |

To find your endpoint URL:

1. Navigate to your Azure OpenAI resource in the Azure Portal
2. Go to **Keys and Endpoint**
3. Copy the endpoint (e.g., `https://my-resource.openai.azure.com/`)
4. Append `/openai/deployments/{deployment-name}/chat/completions?api-version=2024-02-01`

### Azure with Managed Identity

For Azure environments using managed identity instead of API keys:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "my-gpt4-deployment"
endpoint = "https://my-resource.openai.azure.com/openai/deployments/my-gpt4-deployment/chat/completions?api-version=2024-02-01"
api_key_env = "AZURE_OPENAI_TOKEN"
timeout_ms = 30000

[provider.headers]
"Authorization" = "Bearer ${AZURE_OPENAI_TOKEN}"
```

Obtain the token via Azure CLI before running PromptDbg:

```bash
export AZURE_OPENAI_TOKEN=$(az account get-access-token --resource https://cognitiveservices.azure.com --query accessToken -o tsv)
promptdbg run my_prompt.toml
```

## Advanced Configuration

### Retry and Timeout

For unreliable endpoints or high-latency services, increase the timeout:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "my-model"
endpoint = "https://api.example.com/v1/chat/completions"
api_key_env = "API_KEY"
timeout_ms = 120000
```

### Multiple Custom Providers

Use different custom providers for runtime and analysis:

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "llama3-70b-8192"
endpoint = "https://api.groq.com/openai/v1/chat/completions"
api_key_env = "GROQ_API_KEY"
timeout_ms = 10000

[analysis]
kind = "CustomHttp"
model = "meta-llama/Llama-3-70b-chat-hf"
endpoint = "https://api.together.xyz/v1/chat/completions"
api_key_env = "TOGETHER_API_KEY"
timeout_ms = 30000
```
