# validate_config(), ValidationResult, and ConfigError

Functions and types for validating provider configurations before use.

## validate_config()

Validate a `ProviderConfig` for completeness and correctness.

### Signature

```rust
pub fn validate_config(
    config: &ProviderConfig,
) -> Result<ValidationResult, ConfigError>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `config` | `&ProviderConfig` | The configuration to validate |

### Returns

`Result<ValidationResult, ConfigError>` -- A validation result with warnings, or a hard error if the config is unusable.

### Validation Checks

| Check | Severity | Description |
|-------|----------|-------------|
| Provider set | Error | `provider` field must be specified |
| API key available | Error | Key must be resolvable (except `Local`) |
| Endpoint for CustomHttp | Error | `CustomHttp` requires `endpoint` |
| Model specified | Warning | No model may use provider default |
| Timeout reasonable | Warning | Very short (<5s) or very long (>300s) |
| Endpoint URL format | Error | Must be a valid URL if specified |
| API key env exists | Warning | Environment variable should exist |

### Example

```rust
use prompt_config::validate_config;
use prompt_ir::{ProviderConfig, ProviderKind};

let config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: None, // Will generate a warning
    endpoint: None,
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(3000), // Will generate a warning (too short)
};

match validate_config(&config) {
    Ok(result) => {
        println!("Configuration is valid");
        for warning in &result.warnings {
            eprintln!("Warning: {}", warning);
        }
        // Use result.config (the validated config)
    }
    Err(e) => {
        eprintln!("Configuration is invalid: {:?}", e);
    }
}
```

### Strict Validation

```rust
use prompt_config::validate_config;

let result = validate_config(&config)?;

// Treat warnings as errors for strict mode
if !result.warnings.is_empty() {
    eprintln!("Configuration has {} warnings:", result.warnings.len());
    for w in &result.warnings {
        eprintln!("  - {}", w);
    }
    // Optionally fail on warnings
    return Err(anyhow!("Strict validation failed"));
}
```

---

## ValidationResult

The result of a successful configuration validation.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub config: ProviderConfig,
    pub warnings: Vec<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `config` | [`ProviderConfig`](../prompt_ir/provider-config.md) | The validated configuration (may have defaults applied) |
| `warnings` | `Vec<String>` | Non-fatal warnings about the configuration |

### Example

```rust
use prompt_config::validate_config;

let result = validate_config(&config)?;

// The validated config may have had defaults filled in
let validated_config = result.config;
println!("Validated timeout: {:?}ms", validated_config.timeout_ms);

// Check warnings
if result.warnings.is_empty() {
    println!("No warnings -- configuration is optimal");
} else {
    println!("Warnings:");
    for (i, warning) in result.warnings.iter().enumerate() {
        println!("  {}. {}", i + 1, warning);
    }
}
```

### Common Warnings

| Warning | Description | Suggestion |
|---------|-------------|-----------|
| `"No model specified; provider default will be used"` | Model field is `None` | Set `model` for explicit control |
| `"Timeout is very short (< 5000ms)"` | May cause premature timeouts | Increase to >= 10000ms |
| `"Timeout is very long (> 300000ms)"` | May hang indefinitely | Reduce to <= 60000ms |
| `"Environment variable 'X' is not set"` | Key env var not found | Set the variable or use `api_key` |
| `"Using direct api_key (consider api_key_env)"` | Key in config directly | Use `api_key_env` for security |

---

## ConfigError

Error types for configuration operations.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConfigError {
    NoProvider,
    NoApiKey { provider: ProviderKind },
    EmptyApiKey { variable: String },
    InvalidEndpoint { url: String, reason: String },
    MissingEndpoint { provider: ProviderKind },
    FileNotFound(String),
    ParseError { file: String, message: String },
    InvalidValue { field: String, value: String, reason: String },
}
```

### Variants

#### `NoProvider`

No provider could be determined from any source.

```rust
use prompt_config::ConfigError;

let err = ConfigError::NoProvider;
// "No provider configured. Set a provider in .promptdbg.toml or
//  configure an environment variable (OPENAI_API_KEY, ANTHROPIC_API_KEY)"
```

---

#### `NoApiKey`

A provider is configured but no API key is available.

```rust
use prompt_config::ConfigError;
use prompt_ir::ProviderKind;

let err = ConfigError::NoApiKey {
    provider: ProviderKind::OpenAI,
};
// "No API key found for OpenAI. Set OPENAI_API_KEY or configure api_key/api_key_env"
```

---

#### `EmptyApiKey`

An environment variable is set but contains an empty string.

```rust
use prompt_config::ConfigError;

let err = ConfigError::EmptyApiKey {
    variable: "OPENAI_API_KEY".to_string(),
};
// "Environment variable 'OPENAI_API_KEY' is set but empty"
```

---

#### `InvalidEndpoint`

The endpoint URL is malformed.

```rust
use prompt_config::ConfigError;

let err = ConfigError::InvalidEndpoint {
    url: "not-a-url".to_string(),
    reason: "missing scheme (http:// or https://)".to_string(),
};
// "Invalid endpoint URL 'not-a-url': missing scheme"
```

---

#### `MissingEndpoint`

A provider that requires an explicit endpoint doesn't have one.

```rust
use prompt_config::ConfigError;
use prompt_ir::ProviderKind;

let err = ConfigError::MissingEndpoint {
    provider: ProviderKind::CustomHttp,
};
// "CustomHttp provider requires an endpoint URL"
```

---

#### `FileNotFound`

Configuration file not found at the specified path.

```rust
use prompt_config::ConfigError;

let err = ConfigError::FileNotFound(
    "/workspace/.promptdbg.toml".to_string()
);
// "Configuration file not found: /workspace/.promptdbg.toml"
```

---

#### `ParseError`

Configuration file exists but cannot be parsed.

```rust
use prompt_config::ConfigError;

let err = ConfigError::ParseError {
    file: ".promptdbg.toml".to_string(),
    message: "expected '=' after key at line 3".to_string(),
};
// "Error parsing .promptdbg.toml: expected '=' after key at line 3"
```

---

#### `InvalidValue`

A configuration value is set but invalid.

```rust
use prompt_config::ConfigError;

let err = ConfigError::InvalidValue {
    field: "timeout_ms".to_string(),
    value: "-1".to_string(),
    reason: "timeout must be a positive integer".to_string(),
};
// "Invalid value for 'timeout_ms': '-1' (timeout must be a positive integer)"
```

## Error Handling Patterns

### Comprehensive Error Handling

```rust
use prompt_config::{resolve_config, validate_config, ConfigError};

fn setup_provider(workspace: Option<&str>) -> Result<ProviderConfig, String> {
    let config = resolve_config(None, workspace).map_err(|e| match e {
        ConfigError::NoProvider => {
            "No LLM provider configured.\n\
             Options:\n\
             1. Set OPENAI_API_KEY or ANTHROPIC_API_KEY\n\
             2. Create .promptdbg.toml in your workspace\n\
             3. Pass --provider flag to the CLI".to_string()
        }
        ConfigError::NoApiKey { provider } => {
            format!("Provider {:?} needs an API key.\n\
                     Set the appropriate environment variable.", provider)
        }
        ConfigError::ParseError { file, message } => {
            format!("Configuration file error in {}:\n  {}", file, message)
        }
        other => format!("Configuration error: {:?}", other),
    })?;

    let validated = validate_config(&config).map_err(|e| {
        format!("Configuration validation failed: {:?}", e)
    })?;

    for warning in &validated.warnings {
        eprintln!("[config] warning: {}", warning);
    }

    Ok(validated.config)
}
```

### Display Implementation

```rust
use prompt_config::ConfigError;

let err = ConfigError::NoApiKey {
    provider: ProviderKind::Anthropic,
};

println!("{}", err);
// "No API key found for Anthropic provider"
```

## Related Types

- [`resolve_config()`](resolve-config.md) -- Configuration resolution
- [`auto_detect_provider()`](auto-detect.md) -- Provider auto-detection
- [`resolve_api_key()`](auto-detect.md#resolve_api_key) -- API key resolution
- [`ProviderConfig`](../prompt_ir/provider-config.md) -- The configuration type being validated
