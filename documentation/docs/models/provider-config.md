# ProviderConfig

The `ProviderConfig` defines the connection parameters for an LLM provider used by PromptDbg. It specifies which provider to use, the model, endpoint, authentication, and timeout settings.

## Rust Type Definitions

```rust
/// Configuration for connecting to an LLM provider.
pub struct ProviderConfig {
    /// The type of LLM provider
    provider: ProviderKind,
    /// Model identifier (e.g., "gpt-4", "claude-3-opus")
    model: String,
    /// Custom endpoint URL (overrides provider default)
    endpoint: Option<String>,
    /// API key value (direct, not recommended for production)
    api_key: Option<String>,
    /// Environment variable name containing the API key
    api_key_env: Option<String>,
    /// Request timeout in milliseconds
    timeout_ms: u64,
}

/// Supported LLM provider types.
pub enum ProviderKind {
    /// OpenAI-compatible API (GPT models)
    OpenAI,
    /// Anthropic API (Claude models)
    Anthropic,
    /// Custom HTTP endpoint with OpenAI-compatible interface
    CustomHttp,
    /// Local model server (e.g., ollama, llama.cpp)
    Local,
}
```

## Field Descriptions

### ProviderConfig

| Field | Type | Required | Default | Description |
|-------|------|----------|---------|-------------|
| `provider` | `ProviderKind` | Yes | -- | The LLM provider type |
| `model` | `String` | Yes | -- | Model identifier string |
| `endpoint` | `Option<String>` | No | Provider default | Custom API endpoint URL |
| `api_key` | `Option<String>` | No | `None` | Direct API key value |
| `api_key_env` | `Option<String>` | No | `None` | Env var name for API key |
| `timeout_ms` | `u64` | Yes | `30000` | Request timeout (ms) |

### ProviderKind

| Variant | Default Endpoint | Description |
|---------|-----------------|-------------|
| `OpenAI` | `https://api.openai.com/v1` | OpenAI API or compatible |
| `Anthropic` | `https://api.anthropic.com/v1` | Anthropic Claude API |
| `CustomHttp` | Must be specified | Custom OpenAI-compatible endpoint |
| `Local` | `http://localhost:11434` | Local model server |

## API Key Resolution Order

PromptDbg resolves the API key using the following priority (highest to lowest):

1. **`api_key`** field -- Direct value in configuration (not recommended for production)
2. **`api_key_env`** field -- Named environment variable
3. **Provider-specific env var** -- Fallback based on `ProviderKind`:
    - `OpenAI` -> `OPENAI_API_KEY`
    - `Anthropic` -> `ANTHROPIC_API_KEY`
    - `CustomHttp` -> `PROMPTDBG_CUSTOM_API_KEY`
    - `Local` -> Not required

!!! warning "Security"
    Avoid storing API keys directly in configuration files. Use `api_key_env` to reference an environment variable, or rely on the provider-specific fallback environment variables.

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "ProviderConfig",
  "type": "object",
  "required": ["provider", "model", "timeout_ms"],
  "properties": {
    "provider": {
      "enum": ["openai", "anthropic", "custom_http", "local"]
    },
    "model": { "type": "string" },
    "endpoint": { "type": "string", "format": "uri" },
    "api_key": { "type": "string" },
    "api_key_env": { "type": "string" },
    "timeout_ms": { "type": "integer", "minimum": 1000 }
  }
}
```

## Configuration Examples

=== "JSON"

    ```json
    {
      "provider": "openai",
      "model": "gpt-4",
      "endpoint": null,
      "api_key_env": "OPENAI_API_KEY",
      "timeout_ms": 30000
    }
    ```

=== "TOML"

    ```toml
    [provider]
    provider = "openai"
    model = "gpt-4"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 30000
    ```

=== "TOML (Anthropic)"

    ```toml
    [provider]
    provider = "anthropic"
    model = "claude-3-opus-20240229"
    api_key_env = "ANTHROPIC_API_KEY"
    timeout_ms = 60000
    ```

=== "TOML (Local)"

    ```toml
    [provider]
    provider = "local"
    model = "llama3:8b"
    endpoint = "http://localhost:11434"
    timeout_ms = 120000
    ```

=== "TOML (Custom HTTP)"

    ```toml
    [provider]
    provider = "custom_http"
    model = "my-fine-tuned-model"
    endpoint = "https://my-llm-server.internal.company.com/v1"
    api_key_env = "CUSTOM_LLM_KEY"
    timeout_ms = 45000
    ```

## Complete JSON Examples

### OpenAI Configuration

```json
{
  "provider": "openai",
  "model": "gpt-4-turbo",
  "endpoint": null,
  "api_key": null,
  "api_key_env": "OPENAI_API_KEY",
  "timeout_ms": 30000
}
```

### Anthropic Configuration

```json
{
  "provider": "anthropic",
  "model": "claude-3-opus-20240229",
  "endpoint": null,
  "api_key": null,
  "api_key_env": "ANTHROPIC_API_KEY",
  "timeout_ms": 60000
}
```

### Custom HTTP Configuration

```json
{
  "provider": "custom_http",
  "model": "my-model-v2",
  "endpoint": "https://llm.internal.example.com/v1",
  "api_key": null,
  "api_key_env": "INTERNAL_LLM_KEY",
  "timeout_ms": 45000
}
```

### Local Configuration

```json
{
  "provider": "local",
  "model": "codellama:13b",
  "endpoint": "http://localhost:11434",
  "api_key": null,
  "api_key_env": null,
  "timeout_ms": 120000
}
```

## Usage Notes

!!! tip "Timeout Tuning"
    For complex prompts or large models, increase `timeout_ms`. Local models typically require longer timeouts (60-120 seconds) compared to cloud APIs (15-30 seconds).

!!! info "Endpoint Override"
    When `endpoint` is set, it completely overrides the provider's default URL. This is useful for Azure OpenAI deployments, proxy servers, or self-hosted API-compatible servers.

!!! note "Relationship to AnalysisConfig"
    [`AnalysisConfig`](analysis-config.md) extends `ProviderConfig` with additional analysis-specific settings like `temperature`. If both are specified, `AnalysisConfig` takes precedence for analysis operations.

### Provider-Specific Notes

- **OpenAI**: Supports all GPT-4 and GPT-3.5 model variants. The endpoint can be overridden for Azure OpenAI Service deployments.
- **Anthropic**: Supports Claude 3 model family. Requires the `anthropic-version` header which is handled automatically.
- **CustomHttp**: Must implement the OpenAI Chat Completions API format. The `endpoint` field is required for this provider.
- **Local**: Designed for Ollama, llama.cpp server, or similar local inference engines. No API key is required.
