# AnalysisConfig

The `AnalysisConfig` defines the configuration for the analysis engine in PromptDbg. It extends the concepts from [`ProviderConfig`](provider-config.md) with additional parameters specific to prompt analysis, such as temperature control.

## Rust Type Definitions

```rust
/// Configuration for the prompt analysis engine.
pub struct AnalysisConfig {
    /// The type of LLM provider to use for analysis
    provider: ProviderKind,
    /// Model identifier for analysis requests
    model: String,
    /// API key value (direct, not recommended for production)
    api_key: Option<String>,
    /// Environment variable name containing the API key
    api_key_env: Option<String>,
    /// Custom endpoint URL (overrides provider default)
    endpoint: Option<String>,
    /// Sampling temperature for analysis (0.0 = deterministic, 1.0 = creative)
    temperature: f32,
    /// Request timeout in milliseconds
    timeout_ms: u64,
}

/// Supported LLM provider types (shared with ProviderConfig).
pub enum ProviderKind {
    OpenAI,
    Anthropic,
    CustomHttp,
    Local,
}
```

## Field Descriptions

| Field | Type | Required | Default | Description |
|-------|------|----------|---------|-------------|
| `provider` | `ProviderKind` | Yes | -- | LLM provider type for analysis |
| `model` | `String` | Yes | -- | Model identifier |
| `api_key` | `Option<String>` | No | `None` | Direct API key (not recommended) |
| `api_key_env` | `Option<String>` | No | `None` | Env var name for API key |
| `endpoint` | `Option<String>` | No | Provider default | Custom endpoint URL |
| `temperature` | `f32` | Yes | `0.1` | Sampling temperature (0.0-1.0) |
| `timeout_ms` | `u64` | Yes | `60000` | Request timeout in milliseconds |

## Inheritance from ProviderConfig

`AnalysisConfig` shares several fields with [`ProviderConfig`](provider-config.md). When both are present in a project configuration, the resolution works as follows:

```
AnalysisConfig fields (if set)
        |
        v  (fallback)
ProviderConfig fields
        |
        v  (fallback)
System defaults
```

| Field | AnalysisConfig Default | ProviderConfig Default | Notes |
|-------|----------------------|----------------------|-------|
| `provider` | Must be set | Must be set | No inheritance; each must specify |
| `model` | Must be set | Must be set | Analysis may use a different model |
| `api_key` | Falls back to ProviderConfig | -- | Shared if not overridden |
| `api_key_env` | Falls back to ProviderConfig | -- | Shared if not overridden |
| `endpoint` | Falls back to ProviderConfig | Provider default | Shared if not overridden |
| `temperature` | `0.1` | N/A | Analysis-specific field |
| `timeout_ms` | `60000` | `30000` | Analysis typically needs longer |

!!! info "Why Separate Configs?"
    The analysis engine often benefits from different settings than general provider usage. For example, analysis typically uses a lower temperature for more deterministic results and a longer timeout to accommodate complex reasoning.

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "AnalysisConfig",
  "type": "object",
  "required": ["provider", "model", "temperature", "timeout_ms"],
  "properties": {
    "provider": {
      "enum": ["openai", "anthropic", "custom_http", "local"]
    },
    "model": { "type": "string" },
    "api_key": { "type": "string" },
    "api_key_env": { "type": "string" },
    "endpoint": { "type": "string", "format": "uri" },
    "temperature": {
      "type": "number",
      "minimum": 0.0,
      "maximum": 2.0
    },
    "timeout_ms": {
      "type": "integer",
      "minimum": 1000
    }
  }
}
```

## Configuration Examples

=== "JSON (OpenAI)"

    ```json
    {
      "provider": "openai",
      "model": "gpt-4-turbo",
      "api_key": null,
      "api_key_env": "OPENAI_API_KEY",
      "endpoint": null,
      "temperature": 0.1,
      "timeout_ms": 60000
    }
    ```

=== "JSON (Anthropic)"

    ```json
    {
      "provider": "anthropic",
      "model": "claude-3-opus-20240229",
      "api_key": null,
      "api_key_env": "ANTHROPIC_API_KEY",
      "endpoint": null,
      "temperature": 0.0,
      "timeout_ms": 90000
    }
    ```

=== "JSON (Local)"

    ```json
    {
      "provider": "local",
      "model": "llama3:70b",
      "api_key": null,
      "api_key_env": null,
      "endpoint": "http://localhost:11434",
      "temperature": 0.2,
      "timeout_ms": 180000
    }
    ```

=== "TOML"

    ```toml
    [analysis]
    provider = "openai"
    model = "gpt-4-turbo"
    api_key_env = "OPENAI_API_KEY"
    temperature = 0.1
    timeout_ms = 60000
    ```

=== "TOML (Full)"

    ```toml
    [analysis]
    provider = "anthropic"
    model = "claude-3-opus-20240229"
    api_key_env = "ANTHROPIC_API_KEY"
    endpoint = "https://api.anthropic.com/v1"
    temperature = 0.0
    timeout_ms = 90000
    ```

## Combined Configuration Example

A complete project configuration showing both `ProviderConfig` and `AnalysisConfig`:

=== "TOML"

    ```toml
    # General provider config (used for quick operations)
    [provider]
    provider = "openai"
    model = "gpt-3.5-turbo"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 15000

    # Analysis-specific config (used for deep analysis)
    [analysis]
    provider = "anthropic"
    model = "claude-3-opus-20240229"
    api_key_env = "ANTHROPIC_API_KEY"
    temperature = 0.0
    timeout_ms = 120000
    ```

=== "JSON"

    ```json
    {
      "provider": {
        "provider": "openai",
        "model": "gpt-3.5-turbo",
        "api_key_env": "OPENAI_API_KEY",
        "timeout_ms": 15000
      },
      "analysis": {
        "provider": "anthropic",
        "model": "claude-3-opus-20240229",
        "api_key_env": "ANTHROPIC_API_KEY",
        "temperature": 0.0,
        "timeout_ms": 120000
      }
    }
    ```

## Temperature Guidelines

| Use Case | Recommended Temperature | Rationale |
|----------|------------------------|-----------|
| Deterministic analysis | `0.0` | Reproducible results for CI/CD |
| Standard analysis | `0.1` | Slight variation for robustness |
| Exploratory analysis | `0.3-0.5` | More creative interpretation |
| Brainstorming | `0.7-1.0` | Maximum diversity of insights |

!!! tip "Deterministic Mode"
    For CI/CD pipelines and automated testing, set `temperature` to `0.0` to ensure consistent, reproducible analysis results across runs.

!!! warning "Timeout Considerations"
    Analysis operations typically involve multi-step reasoning and longer prompts. The default `timeout_ms` of `60000` (60 seconds) should be increased for:

    - Large prompt files with many nodes
    - Local models with slower inference
    - Complex analysis involving multiple reasoning steps

## Usage Notes

- The `AnalysisConfig` is consumed by the analysis engine during `promptdbg analyze` and `promptdbg trace` commands
- When used within the VS Code extension, the config is read from the workspace's `.promptdbg.toml` file
- API key resolution follows the same priority as [`ProviderConfig`](provider-config.md#api-key-resolution-order)
- The `temperature` field is specific to `AnalysisConfig` and does not exist in `ProviderConfig`
