# ProviderConfig, ProviderKind, and AnalysisConfig

Configuration types for LLM provider connections. These types are used by the runtime, DAP, and analysis subsystems to connect to language models.

## ProviderConfig

Configuration for connecting to an LLM provider for prompt execution.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub provider: ProviderKind,
    pub model: Option<String>,
    pub endpoint: Option<String>,
    pub api_key: Option<String>,
    pub api_key_env: Option<String>,
    pub timeout_ms: Option<u64>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `provider` | [`ProviderKind`](#providerkind) | The LLM provider to use |
| `model` | `Option<String>` | Model identifier (e.g., `"gpt-4"`, `"claude-sonnet-4-20250514"`) |
| `endpoint` | `Option<String>` | Custom API endpoint URL (overrides provider defaults) |
| `api_key` | `Option<String>` | API key value (use `api_key_env` in production) |
| `api_key_env` | `Option<String>` | Environment variable name containing the API key |
| `timeout_ms` | `Option<u64>` | Request timeout in milliseconds (default: 30000) |

### Example

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

// OpenAI configuration using environment variable
let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None, // Uses default OpenAI endpoint
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(60000),
};

// Anthropic configuration with explicit key
let anthropic_config = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None,
    api_key: Some("sk-ant-...".to_string()),
    api_key_env: None,
    timeout_ms: None, // Uses default timeout
};

// Custom HTTP endpoint (e.g., local proxy or self-hosted model)
let custom_config = ProviderConfig {
    provider: ProviderKind::CustomHttp,
    model: Some("my-model".to_string()),
    endpoint: Some("http://localhost:8080/v1/completions".to_string()),
    api_key: None,
    api_key_env: None,
    timeout_ms: Some(120000),
};
```

!!! warning "API Key Security"
    Prefer `api_key_env` over `api_key` in configuration files. The `api_key` field
    is primarily for programmatic use; never commit API keys to source control.

---

## ProviderKind

Enumeration of supported LLM providers.

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProviderKind {
    OpenAI,
    Anthropic,
    CustomHttp,
    Local,
}
```

### Variants

| Variant | Description | Default Endpoint |
|---------|-------------|-----------------|
| `OpenAI` | OpenAI API (GPT models) | `https://api.openai.com/v1` |
| `Anthropic` | Anthropic API (Claude models) | `https://api.anthropic.com/v1` |
| `CustomHttp` | Any OpenAI-compatible HTTP endpoint | Must be specified via `endpoint` |
| `Local` | Local model (e.g., llama.cpp, Ollama) | `http://localhost:11434/v1` |

### Example

```rust
use prompt_ir::ProviderKind;

let kind = ProviderKind::OpenAI;

match kind {
    ProviderKind::OpenAI => println!("Using OpenAI API"),
    ProviderKind::Anthropic => println!("Using Anthropic API"),
    ProviderKind::CustomHttp => println!("Using custom endpoint"),
    ProviderKind::Local => println!("Using local model"),
}
```

---

## AnalysisConfig

Configuration specifically for the AI analysis engine (`prompt_slm`). Extends `ProviderConfig` with analysis-specific settings.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub provider: ProviderKind,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub api_key_env: Option<String>,
    pub endpoint: Option<String>,
    pub temperature: f32,
    pub timeout_ms: Option<u64>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `provider` | [`ProviderKind`](#providerkind) | The LLM provider for analysis |
| `model` | `Option<String>` | Model identifier for analysis tasks |
| `api_key` | `Option<String>` | API key value |
| `api_key_env` | `Option<String>` | Environment variable name for the API key |
| `endpoint` | `Option<String>` | Custom API endpoint URL |
| `temperature` | `f32` | Sampling temperature (0.0 = deterministic, 1.0 = creative). Default: `0.2` |
| `timeout_ms` | `Option<u64>` | Request timeout in milliseconds |

### Example

```rust
use prompt_ir::{AnalysisConfig, ProviderKind};

let analysis_config = AnalysisConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    endpoint: None,
    temperature: 0.1, // Low temperature for consistent analysis
    timeout_ms: Some(45000),
};
```

!!! tip "Temperature Guidelines"
    - **0.0 - 0.2** -- Recommended for linting and IR generation (consistent results)
    - **0.3 - 0.5** -- Suitable for test generation and fix suggestions
    - **0.6 - 1.0** -- Not recommended for analysis tasks

### Relationship to ProviderConfig

`AnalysisConfig` can be constructed from a `ProviderConfig` using [`resolve_analysis_config()`](../prompt_config/resolve-config.md):

```rust
use prompt_config::resolve_analysis_config;

let analysis = resolve_analysis_config(&provider_config, None, Some(workspace_path));
```

## Related Types

- [`PromptIR`](prompt-ir.md) -- Uses `ProviderConfig` indirectly via runtime
- [`AnalysisProvider`](../prompt_slm/analysis-provider.md) -- Consumes `AnalysisConfig`
- [`resolve_config()`](../prompt_config/resolve-config.md) -- Configuration resolution
- [`auto_detect_provider()`](../prompt_config/auto-detect.md) -- Automatic provider detection
