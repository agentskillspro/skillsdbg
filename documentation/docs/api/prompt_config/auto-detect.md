# auto_detect_provider() and resolve_api_key()

Functions for automatic provider detection and API key resolution from environment variables.

## auto_detect_provider()

Detect available LLM providers by checking for known environment variables.

### Signature

```rust
pub fn auto_detect_provider() -> Option<ProviderConfig>
```

### Returns

`Option<ProviderConfig>` -- A provider configuration if a provider was detected, or `None` if no known environment variables are set.

### Detection Order

The function checks environment variables in the following priority order:

| Priority | Environment Variable | Detected Provider | Default Model |
|----------|---------------------|-------------------|---------------|
| 1 | `ANTHROPIC_API_KEY` | `ProviderKind::Anthropic` | `claude-sonnet-4-20250514` |
| 2 | `OPENAI_API_KEY` | `ProviderKind::OpenAI` | `gpt-4` |
| 3 | `PROMPTDBG_PROVIDER_ENDPOINT` | `ProviderKind::CustomHttp` | None |
| 4 | `OLLAMA_HOST` | `ProviderKind::Local` | `llama3` |

The first match wins -- if both `ANTHROPIC_API_KEY` and `OPENAI_API_KEY` are set, Anthropic is selected.

### Example

```rust
use prompt_config::auto_detect_provider;

match auto_detect_provider() {
    Some(config) => {
        println!("Detected provider: {:?}", config.provider);
        println!("Model: {:?}", config.model);
        println!("API key env: {:?}", config.api_key_env);
    }
    None => {
        eprintln!("No provider detected.");
        eprintln!("Set one of: ANTHROPIC_API_KEY, OPENAI_API_KEY, OLLAMA_HOST");
    }
}
```

### Detected Configuration Details

When a provider is detected, the returned `ProviderConfig` includes:

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

// Example: ANTHROPIC_API_KEY is set
let detected = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None, // Uses provider default
    api_key: None,  // Not stored directly
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    timeout_ms: Some(30000),
};
```

!!! info "Security"
    `auto_detect_provider()` never reads or stores the actual API key value.
    It only records which environment variable contains the key.

### Custom Endpoint Detection

```bash
# Set custom endpoint for auto-detection
export PROMPTDBG_PROVIDER_ENDPOINT="http://my-proxy.internal:8080/v1"
export PROMPTDBG_PROVIDER_MODEL="my-custom-model"
```

```rust
use prompt_config::auto_detect_provider;

// If PROMPTDBG_PROVIDER_ENDPOINT is set:
let config = auto_detect_provider().unwrap();
assert_eq!(config.provider, ProviderKind::CustomHttp);
assert_eq!(config.endpoint, Some("http://my-proxy.internal:8080/v1".to_string()));
```

### Local Model Detection

```bash
# Ollama running on custom host
export OLLAMA_HOST="http://gpu-server:11434"
```

```rust
use prompt_config::auto_detect_provider;

// If OLLAMA_HOST is set:
let config = auto_detect_provider().unwrap();
assert_eq!(config.provider, ProviderKind::Local);
assert_eq!(config.endpoint, Some("http://gpu-server:11434/v1".to_string()));
```

---

## resolve_api_key()

Resolve the actual API key value from a `ProviderConfig`, checking both direct values and environment variables.

### Signature

```rust
pub fn resolve_api_key(config: &ProviderConfig) -> Result<String, ConfigError>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `config` | `&ProviderConfig` | Configuration containing key or key environment variable |

### Returns

`Result<String, ConfigError>` -- The resolved API key string, or an error.

### Resolution Order

1. If `config.api_key` is `Some(key)`, return that key directly
2. If `config.api_key_env` is `Some(var)`, read the environment variable
3. If neither is set, return `ConfigError::NoApiKey`

### Example

```rust
use prompt_config::resolve_api_key;
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: None,
};

match resolve_api_key(&config) {
    Ok(key) => {
        println!("Resolved API key: {}...", &key[..8]);
        // Use the key for authentication
    }
    Err(e) => {
        eprintln!("Failed to resolve API key: {:?}", e);
    }
}
```

### Error Cases

```rust
use prompt_config::{resolve_api_key, ConfigError};
use prompt_ir::{ProviderConfig, ProviderKind};

// No key configured at all
let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: None,
    endpoint: None,
    api_key: None,
    api_key_env: None,
    timeout_ms: None,
};

match resolve_api_key(&config) {
    Err(ConfigError::NoApiKey { provider }) => {
        eprintln!("No API key for {:?}. Set OPENAI_API_KEY.", provider);
    }
    _ => {}
}

// Environment variable set but empty
let config = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: None,
    endpoint: None,
    api_key: None,
    api_key_env: Some("EMPTY_VAR".to_string()), // Set to ""
    timeout_ms: None,
};

match resolve_api_key(&config) {
    Err(ConfigError::EmptyApiKey { variable }) => {
        eprintln!("Environment variable '{}' is set but empty", variable);
    }
    _ => {}
}
```

### Local Provider (No Key Required)

```rust
use prompt_config::resolve_api_key;
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::Local,
    model: Some("llama3".to_string()),
    endpoint: Some("http://localhost:11434/v1".to_string()),
    api_key: None,
    api_key_env: None,
    timeout_ms: None,
};

// For Local provider, resolve_api_key returns Ok("") (empty is acceptable)
let key = resolve_api_key(&config)?;
assert_eq!(key, "");
```

!!! warning "Key Security"
    The resolved API key is returned as a plain `String`. Handle it securely:

    - Do not log the full key value
    - Do not include it in error messages
    - Do not serialize it to disk
    - Clear it from memory when no longer needed

## Environment Variable Reference

| Variable | Provider | Description |
|----------|----------|-------------|
| `ANTHROPIC_API_KEY` | Anthropic | Anthropic API key |
| `OPENAI_API_KEY` | OpenAI | OpenAI API key |
| `PROMPTDBG_PROVIDER_ENDPOINT` | CustomHttp | Custom endpoint URL |
| `PROMPTDBG_PROVIDER_MODEL` | CustomHttp | Custom model name |
| `PROMPTDBG_API_KEY` | CustomHttp | Custom provider API key |
| `OLLAMA_HOST` | Local | Ollama server URL |
| `PROMPTDBG_TIMEOUT_MS` | Any | Override timeout for all providers |

## Related Types

- [`ProviderConfig`](../prompt_ir/provider-config.md) -- Configuration type
- [`ProviderKind`](../prompt_ir/provider-config.md#providerkind) -- Provider enumeration
- [`resolve_config()`](resolve-config.md) -- Full configuration resolution
- [`validate_config()`](validate.md) -- Configuration validation
- [`ConfigError`](validate.md#configerror) -- Error types
