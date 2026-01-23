# resolve_config(), resolve_analysis_config(), and load_workspace_config()

Functions for resolving configuration from multiple sources into final, usable configuration structs.

## resolve_config()

Resolve a complete `ProviderConfig` by merging explicit parameters, workspace configuration, and environment variables.

### Signature

```rust
pub fn resolve_config(
    explicit: Option<&ProviderConfig>,
    workspace_path: Option<&str>,
) -> Result<ProviderConfig, ConfigError>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `explicit` | `Option<&ProviderConfig>` | Explicitly provided configuration (highest priority) |
| `workspace_path` | `Option<&str>` | Path to the workspace root for finding config files |

### Returns

`Result<ProviderConfig, ConfigError>` -- The resolved configuration, or an error if no valid configuration can be determined.

### Resolution Order

1. **Explicit config** -- Fields from the explicitly provided config take precedence
2. **Workspace config** -- Fields from `.promptdbg.toml` / `.promptdbg.json` fill gaps
3. **Auto-detection** -- Environment variables determine provider if not specified
4. **Defaults** -- Built-in defaults for remaining fields

### Example

```rust
use prompt_config::resolve_config;
use prompt_ir::{ProviderConfig, ProviderKind};

// With explicit config (partial)
let explicit = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None, // Will be filled from defaults
    api_key: None,
    api_key_env: None, // Will be filled from workspace config
    timeout_ms: None,  // Will use default
};

let resolved = resolve_config(
    Some(&explicit),
    Some("/workspace/my-project"),
)?;

// Result has all fields populated
assert_eq!(resolved.provider, ProviderKind::Anthropic);
assert!(resolved.model.is_some());
assert!(resolved.api_key_env.is_some() || resolved.api_key.is_some());
```

### Without Explicit Config

```rust
use prompt_config::resolve_config;

// Resolve purely from workspace config + environment
let resolved = resolve_config(None, Some("/workspace/my-project"))?;
println!("Resolved provider: {:?}", resolved.provider);
```

### Without Workspace

```rust
use prompt_config::resolve_config;

// Resolve purely from environment (auto-detection)
let resolved = resolve_config(None, None)?;
println!("Auto-detected provider: {:?}", resolved.provider);
```

### Error Cases

```rust
use prompt_config::{resolve_config, ConfigError};

match resolve_config(None, None) {
    Ok(config) => println!("Resolved: {:?}", config.provider),
    Err(ConfigError::NoProvider) => {
        eprintln!("No provider configured and none detected from environment");
        eprintln!("Set OPENAI_API_KEY or ANTHROPIC_API_KEY, or create .promptdbg.toml");
    }
    Err(ConfigError::NoApiKey { provider }) => {
        eprintln!("Provider {:?} configured but no API key found", provider);
    }
    Err(e) => eprintln!("Config error: {:?}", e),
}
```

---

## resolve_analysis_config()

Resolve an `AnalysisConfig` for the AI analysis engine, starting from a base `ProviderConfig` and applying analysis-specific overrides.

### Signature

```rust
pub fn resolve_analysis_config(
    provider_config: &ProviderConfig,
    explicit: Option<&AnalysisConfig>,
    workspace_path: Option<&str>,
) -> AnalysisConfig
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `provider_config` | `&ProviderConfig` | Base provider configuration to derive from |
| `explicit` | `Option<&AnalysisConfig>` | Explicit analysis config overrides |
| `workspace_path` | `Option<&str>` | Workspace path for reading `[analysis]` section |

### Returns

`AnalysisConfig` -- The resolved analysis configuration.

### Behavior

1. Starts with the `provider_config` as the base (provider, model, key, endpoint)
2. Applies the `[analysis]` section from workspace config (temperature, timeout)
3. Applies explicit overrides (highest priority)
4. Sets analysis-appropriate defaults (e.g., temperature: 0.2)

### Example

```rust
use prompt_config::resolve_analysis_config;
use prompt_ir::{ProviderConfig, ProviderKind, AnalysisConfig};

let provider = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    timeout_ms: Some(30000),
};

// Resolve with workspace overrides
let analysis = resolve_analysis_config(
    &provider,
    None,
    Some("/workspace/project"),
);

// Analysis config inherits provider settings but may have different temperature
assert_eq!(analysis.provider, ProviderKind::Anthropic);
assert!(analysis.temperature <= 0.3); // Low temperature for analysis
```

### With Explicit Overrides

```rust
use prompt_config::resolve_analysis_config;
use prompt_ir::{AnalysisConfig, ProviderKind};

let explicit_analysis = AnalysisConfig {
    provider: ProviderKind::OpenAI, // Override provider for analysis
    model: Some("gpt-4".to_string()),
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    endpoint: None,
    temperature: 0.05, // Very low for maximum consistency
    timeout_ms: Some(60000),
};

let analysis = resolve_analysis_config(
    &provider_config,
    Some(&explicit_analysis),
    Some("/workspace"),
);

// Explicit settings take precedence
assert_eq!(analysis.provider, ProviderKind::OpenAI);
assert_eq!(analysis.temperature, 0.05);
```

---

## load_workspace_config()

Load and parse a workspace configuration file.

### Signature

```rust
pub fn load_workspace_config(
    path: impl AsRef<Path>,
) -> Result<WorkspaceConfig, ConfigError>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `path` | `impl AsRef<Path>` | Path to the workspace root directory |

### Returns

`Result<WorkspaceConfig, ConfigError>` -- The parsed workspace configuration, or an error.

### File Discovery

The function searches for configuration files in this order:

1. `{path}/.promptdbg.toml`
2. `{path}/.promptdbg.json`
3. `{path}/promptdbg.toml`
4. `{path}/promptdbg.json`

The first file found is used.

### Example

```rust
use prompt_config::load_workspace_config;

let config = load_workspace_config("/workspace/my-project")?;

if let Some(ref provider) = config.provider {
    println!("Workspace provider: {:?}", provider.kind);
    println!("Workspace model: {:?}", provider.model);
}

if let Some(ref analysis) = config.analysis {
    println!("Analysis temperature: {:?}", analysis.temperature);
}

if let Some(ref cache) = config.cache {
    println!("Cache dir: {:?}", cache.cache_dir);
}
```

### Error Cases

```rust
use prompt_config::{load_workspace_config, ConfigError};

match load_workspace_config("/workspace") {
    Ok(config) => println!("Loaded workspace config"),
    Err(ConfigError::FileNotFound(path)) => {
        println!("No config file found in workspace (this is ok)");
    }
    Err(ConfigError::ParseError { file, message }) => {
        eprintln!("Error parsing {}: {}", file, message);
    }
    Err(e) => eprintln!("Error: {:?}", e),
}
```

## WorkspaceConfig Sections

### ProviderSection

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderSection {
    pub kind: Option<String>,
    pub model: Option<String>,
    pub endpoint: Option<String>,
    pub api_key_env: Option<String>,
    pub timeout_ms: Option<u64>,
}
```

### AnalysisSection

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSection {
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub timeout_ms: Option<u64>,
}
```

### CacheSection

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheSection {
    pub max_ir_entries: Option<usize>,
    pub max_response_entries: Option<usize>,
    pub ttl_seconds: Option<u64>,
    pub cache_dir: Option<String>,
}
```

### LintSection

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintSection {
    pub on_save: Option<bool>,
    pub on_type: Option<bool>,
}
```

## Full Resolution Example

```rust
use prompt_config::{resolve_config, resolve_analysis_config, load_workspace_config};
use prompt_ir::{ProviderConfig, ProviderKind};

// 1. Load workspace configuration
let workspace_config = load_workspace_config("/workspace/project").ok();

// 2. Resolve provider configuration
let provider_config = resolve_config(
    None, // No explicit override
    Some("/workspace/project"),
)?;

println!("Provider: {:?}", provider_config.provider);
println!("Model: {:?}", provider_config.model);

// 3. Resolve analysis configuration
let analysis_config = resolve_analysis_config(
    &provider_config,
    None, // No explicit analysis override
    Some("/workspace/project"),
);

println!("Analysis temperature: {}", analysis_config.temperature);
println!("Analysis timeout: {:?}ms", analysis_config.timeout_ms);
```

## Related Types

- [`ProviderConfig`](../prompt_ir/provider-config.md) -- Resolved provider configuration
- [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) -- Resolved analysis configuration
- [`auto_detect_provider()`](auto-detect.md) -- Provider auto-detection
- [`validate_config()`](validate.md) -- Configuration validation
- [`ConfigError`](validate.md#configerror) -- Error types
