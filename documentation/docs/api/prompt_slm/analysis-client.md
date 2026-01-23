# AnalysisClient

The concrete implementation of the [`AnalysisProvider`](analysis-provider.md) trait that connects to LLM providers for AI-powered prompt analysis.

## Definition

```rust
pub struct AnalysisClient {
    config: AnalysisConfig,
    // Internal HTTP client and state
}
```

## Constructor

### `new`

Create a new `AnalysisClient` with the provided configuration.

```rust
impl AnalysisClient {
    pub fn new(config: AnalysisConfig) -> Result<Self, AnalysisError>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `config` | [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) | Configuration specifying provider, model, and credentials |

**Returns:** `Result<Self, AnalysisError>` -- The client instance, or a configuration error.

**Errors:**

- `AnalysisError::Config` -- If the configuration is invalid (e.g., missing required fields)

**Example:**

```rust
use prompt_slm::AnalysisClient;
use prompt_ir::{AnalysisConfig, ProviderKind};

let config = AnalysisConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    endpoint: None,
    temperature: 0.1,
    timeout_ms: Some(30000),
};

let client = AnalysisClient::new(config)?;
```

## Methods

`AnalysisClient` implements all methods from the [`AnalysisProvider`](analysis-provider.md) trait:

| Method | Description |
|--------|-------------|
| `generate_ir(uri, content)` | Generate IR from prompt content |
| `lint(ir)` | Produce diagnostics for an IR |
| `suggest_breakpoints(ir)` | Suggest optimal breakpoint locations |
| `generate_tests(ir)` | Generate test cases |
| `suggest_fixes(ir, diagnostics)` | Suggest code fixes for diagnostics |

See [`AnalysisProvider`](analysis-provider.md) for full method documentation.

## Usage Examples

### Complete Analysis Workflow

```rust
use prompt_slm::AnalysisClient;
use prompt_ir::{AnalysisConfig, ProviderKind, DiagnosticSeverity};

let config = AnalysisConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    endpoint: None,
    temperature: 0.1,
    timeout_ms: Some(45000),
};

let client = AnalysisClient::new(config)?;

// Step 1: Generate IR
let content = std::fs::read_to_string("system.prompt")?;
let ir = client.generate_ir("file:///system.prompt", &content).await?;
println!("Found {} nodes", ir.nodes.len());

// Step 2: Lint
let diagnostics = client.lint(&ir).await?;
let has_errors = diagnostics.iter().any(|d| d.severity == DiagnosticSeverity::Error);

// Step 3: Get fixes for any issues
if !diagnostics.is_empty() {
    let fixes = client.suggest_fixes(&ir, &diagnostics).await?;
    for fix in &fixes {
        println!("Suggested fix: {}", fix.title);
    }
}

// Step 4: Suggest breakpoints
let breakpoints = client.suggest_breakpoints(&ir).await?;
println!("Suggested {} breakpoints", breakpoints.len());

// Step 5: Generate tests
let tests = client.generate_tests(&ir).await?;
println!("Generated {} test cases", tests.len());
```

### Error Handling

```rust
use prompt_slm::{AnalysisClient, AnalysisError};

let client = AnalysisClient::new(config)?;

match client.generate_ir("file:///test.prompt", content).await {
    Ok(ir) => println!("Success: {} nodes", ir.nodes.len()),
    Err(AnalysisError::Connection(msg)) => {
        eprintln!("Cannot reach provider: {}", msg);
    }
    Err(AnalysisError::Timeout) => {
        eprintln!("Analysis timed out -- try a simpler prompt or increase timeout");
    }
    Err(AnalysisError::Parse(msg)) => {
        eprintln!("Failed to parse LLM response: {}", msg);
    }
    Err(AnalysisError::Provider(msg)) => {
        eprintln!("Provider error: {}", msg);
    }
    Err(AnalysisError::Config(msg)) => {
        eprintln!("Configuration error: {}", msg);
    }
}
```

### Using with Different Providers

```rust
use prompt_slm::AnalysisClient;
use prompt_ir::{AnalysisConfig, ProviderKind};

// Local model (e.g., Ollama)
let local_config = AnalysisConfig {
    provider: ProviderKind::Local,
    model: Some("llama3".to_string()),
    api_key: None,
    api_key_env: None,
    endpoint: Some("http://localhost:11434/v1".to_string()),
    temperature: 0.1,
    timeout_ms: Some(120000), // Local models may be slower
};

let local_client = AnalysisClient::new(local_config)?;

// Custom HTTP endpoint (e.g., Azure OpenAI)
let azure_config = AnalysisConfig {
    provider: ProviderKind::CustomHttp,
    model: Some("gpt-4".to_string()),
    api_key: None,
    api_key_env: Some("AZURE_OPENAI_KEY".to_string()),
    endpoint: Some("https://myinstance.openai.azure.com/openai/deployments/gpt-4/chat/completions?api-version=2024-02-15-preview".to_string()),
    temperature: 0.1,
    timeout_ms: Some(30000),
};

let azure_client = AnalysisClient::new(azure_config)?;
```

---

## AnalysisError

Error types that can occur during analysis operations.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnalysisError {
    Connection(String),
    Parse(String),
    Timeout,
    Provider(String),
    Config(String),
}
```

### Variants

| Variant | Description | Retryable |
|---------|-------------|-----------|
| `Connection(String)` | Network connection failure | Yes |
| `Parse(String)` | Failed to parse the LLM response into expected format | Sometimes |
| `Timeout` | Request exceeded the configured timeout | Yes |
| `Provider(String)` | Provider returned an error (e.g., rate limit, invalid request) | Depends on error |
| `Config(String)` | Invalid configuration (e.g., missing API key) | No (fix config) |

### Example

```rust
use prompt_slm::AnalysisError;

fn handle_error(err: AnalysisError) -> bool {
    match err {
        AnalysisError::Connection(msg) => {
            eprintln!("Connection failed: {}. Retrying...", msg);
            true // retryable
        }
        AnalysisError::Timeout => {
            eprintln!("Request timed out. Retrying with longer timeout...");
            true // retryable
        }
        AnalysisError::Parse(msg) => {
            eprintln!("Response parse error: {}. May retry.", msg);
            true // sometimes retryable
        }
        AnalysisError::Provider(msg) => {
            eprintln!("Provider error: {}", msg);
            msg.contains("rate_limit") // only retry rate limits
        }
        AnalysisError::Config(msg) => {
            eprintln!("Config error: {}", msg);
            false // not retryable
        }
    }
}
```

### Error Display

`AnalysisError` implements `std::fmt::Display` and `std::error::Error`:

```rust
use prompt_slm::AnalysisError;

let err = AnalysisError::Connection("connection refused".to_string());
println!("{}", err);
// Output: "Analysis connection error: connection refused"
```

## Related Types

- [`AnalysisProvider`](analysis-provider.md) -- The trait this client implements
- [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) -- Configuration type
- [`SuggestedFix`](suggested-fix.md) -- Fix suggestions returned by `suggest_fixes()`
- [Analysis Prompts](prompts.md) -- Internal prompts used by the client
