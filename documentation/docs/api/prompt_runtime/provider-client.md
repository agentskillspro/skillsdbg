# ProviderClient Trait and create_client()

Abstraction for LLM provider communication. The `ProviderClient` trait defines the interface for sending prompts to language models, and `create_client()` constructs the appropriate implementation based on configuration.

## ProviderClient Trait

### Definition

```rust
#[async_trait]
pub trait ProviderClient: Send + Sync {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String>;
    fn supports_streaming(&self) -> bool;
}
```

### Methods

#### `complete`

Send a prompt to the LLM and receive the completion response.

```rust
async fn complete(&self, prompt: &str) -> RuntimeResult<String>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `prompt` | `&str` | The fully rendered prompt text to send |

**Returns:** `RuntimeResult<String>` -- The LLM's response text, or a runtime error.

**Possible errors:**

- `RuntimeError::ConnectionError` -- Network failure
- `RuntimeError::Timeout` -- Request exceeded configured timeout
- `RuntimeError::ProviderError` -- Provider returned an error (rate limit, invalid request, etc.)

---

#### `supports_streaming`

Check whether this provider client supports streaming responses.

```rust
fn supports_streaming(&self) -> bool;
```

**Returns:** `bool` -- `true` if the client supports streaming; `false` otherwise.

!!! info "Streaming Support"
    Currently, streaming is used for progress indication in the DAP layer.
    The `complete()` method always returns the full response regardless of
    streaming capability.

### Example Implementation

```rust
use prompt_runtime::{ProviderClient, RuntimeResult, RuntimeError};
use async_trait::async_trait;

struct MockClient {
    responses: Vec<String>,
    call_count: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl ProviderClient for MockClient {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String> {
        let idx = self.call_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.responses.get(idx)
            .cloned()
            .ok_or_else(|| RuntimeError::ProviderError("No more mock responses".to_string()))
    }

    fn supports_streaming(&self) -> bool {
        false
    }
}
```

---

## create_client()

Factory function that creates the appropriate `ProviderClient` implementation based on the provider configuration.

### Signature

```rust
pub fn create_client(config: &ProviderConfig) -> RuntimeResult<Box<dyn ProviderClient>>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `config` | `&ProviderConfig` | Provider configuration specifying the backend |

### Returns

`RuntimeResult<Box<dyn ProviderClient>>` -- A boxed trait object implementing the provider interface.

### Provider Implementations

| `ProviderKind` | Implementation | Notes |
|----------------|---------------|-------|
| `OpenAI` | `OpenAIClient` | Uses the OpenAI Chat Completions API |
| `Anthropic` | `AnthropicClient` | Uses the Anthropic Messages API |
| `CustomHttp` | `CustomHttpClient` | OpenAI-compatible HTTP endpoint |
| `Local` | `LocalClient` | Connects to local model servers (Ollama, llama.cpp) |

### Example

```rust
use prompt_runtime::create_client;
use prompt_ir::{ProviderConfig, ProviderKind};

// Create an OpenAI client
let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(30000),
};

let client = create_client(&config)?;

// Use the client
let response = client.complete("What is 2+2?").await?;
println!("Response: {}", response);

// Check capabilities
if client.supports_streaming() {
    println!("This client supports streaming");
}
```

### Error Cases

```rust
use prompt_runtime::{create_client, RuntimeError};
use prompt_ir::{ProviderConfig, ProviderKind};

// Missing API key
let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: None, // No key configured!
    timeout_ms: None,
};

match create_client(&config) {
    Err(RuntimeError::ConfigError(msg)) => {
        eprintln!("Config error: {}", msg);
        // "No API key configured for OpenAI provider"
    }
    _ => {}
}

// Custom HTTP without endpoint
let config = ProviderConfig {
    provider: ProviderKind::CustomHttp,
    model: Some("custom-model".to_string()),
    endpoint: None, // Required for CustomHttp!
    api_key: None,
    api_key_env: None,
    timeout_ms: None,
};

match create_client(&config) {
    Err(RuntimeError::ConfigError(msg)) => {
        eprintln!("Config error: {}", msg);
        // "CustomHttp provider requires an endpoint"
    }
    _ => {}
}
```

## Provider-Specific Details

### OpenAI

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4-turbo".to_string()), // or "gpt-3.5-turbo", "gpt-4o", etc.
    endpoint: None, // Default: https://api.openai.com/v1/chat/completions
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(30000),
};
```

- Uses the Chat Completions API
- Supports streaming
- Sends prompt as a `user` message

### Anthropic

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None, // Default: https://api.anthropic.com/v1/messages
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    timeout_ms: Some(30000),
};
```

- Uses the Messages API
- Supports streaming
- Sets appropriate `anthropic-version` header

### CustomHttp

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::CustomHttp,
    model: Some("my-model".to_string()),
    endpoint: Some("https://my-api.example.com/v1/chat/completions".to_string()),
    api_key: None,
    api_key_env: Some("CUSTOM_API_KEY".to_string()),
    timeout_ms: Some(60000),
};
```

- Expects OpenAI-compatible API format
- Streaming support depends on the endpoint
- API key sent as `Bearer` token in `Authorization` header

### Local

```rust
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::Local,
    model: Some("llama3".to_string()),
    endpoint: Some("http://localhost:11434/v1/chat/completions".to_string()),
    api_key: None, // Local models typically don't need keys
    api_key_env: None,
    timeout_ms: Some(120000), // Local models may be slower
};
```

- Connects to local model servers
- No API key required by default
- Longer default timeout for slower hardware

## Using with the Execution Engine

The `ProviderClient` is used internally by `execute()` and `execute_with_details()`:

```rust
use prompt_runtime::{execute, create_client, DebugConfig};
use prompt_ir::ProviderConfig;

// The execute function creates and uses a client internally:
let trace = execute(&content, &ir, &provider_config, &debug_config).await?;

// Or create and use a client directly for custom workflows:
let client = create_client(&provider_config)?;
let response = client.complete(&rendered_prompt).await?;
```

## Related Types

- [`ProviderConfig`](../prompt_ir/provider-config.md) -- Configuration type
- [`ProviderKind`](../prompt_ir/provider-config.md#providerkind) -- Provider enumeration
- [`execute()`](execute.md) -- Uses `ProviderClient` internally
- [`RuntimeError`](execute.md#runtimeerror) -- Error types from provider calls
- [`ProviderMetrics`](telemetry.md#providermetrics) -- Metrics for provider calls
