# prompt_config

The `prompt_config` crate handles configuration resolution, validation, and provider auto-detection for PromptDbg. It resolves configuration from multiple sources (explicit parameters, workspace files, environment variables) into a unified provider configuration.

## Overview

This crate provides:

- **Configuration Resolution** -- Merge multiple config sources with priority ordering
- **Provider Auto-Detection** -- Detect available providers from environment variables
- **API Key Resolution** -- Safely resolve API keys from various sources
- **Validation** -- Verify configuration completeness and correctness

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `resolve_config()` | Function | Resolve final provider configuration | [resolve-config.md](resolve-config.md) |
| `resolve_analysis_config()` | Function | Resolve analysis-specific configuration | [resolve-config.md](resolve-config.md#resolve_analysis_config) |
| `load_workspace_config()` | Function | Load workspace configuration file | [resolve-config.md](resolve-config.md#load_workspace_config) |
| `auto_detect_provider()` | Function | Detect available providers | [auto-detect.md](auto-detect.md) |
| `resolve_api_key()` | Function | Resolve API key from config | [auto-detect.md](auto-detect.md#resolve_api_key) |
| `validate_config()` | Function | Validate a provider configuration | [validate.md](validate.md) |
| `ValidationResult` | Struct | Validation output | [validate.md](validate.md#validationresult) |
| `ConfigError` | Enum | Configuration error types | [validate.md](validate.md#configerror) |

## Configuration Sources

PromptDbg resolves configuration from multiple sources, in priority order:

| Priority | Source | Description |
|----------|--------|-------------|
| 1 (highest) | Explicit parameters | Passed directly in code or CLI flags |
| 2 | Workspace config | `.promptdbg.toml` or `.promptdbg.json` in workspace root |
| 3 | Environment variables | `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, etc. |
| 4 (lowest) | Defaults | Built-in default values |

## Quick Example

```rust
use prompt_config::{resolve_config, auto_detect_provider, validate_config};

// Auto-detect provider from environment
if let Some(detected) = auto_detect_provider() {
    println!("Detected provider: {:?}", detected.provider);
}

// Resolve full configuration
let config = resolve_config(
    None, // No explicit config
    Some("/workspace/my-project"), // Workspace path
)?;

// Validate the resolved config
let validation = validate_config(&config)?;
for warning in &validation.warnings {
    eprintln!("Config warning: {}", warning);
}
```

## Configuration File Format

### TOML (`.promptdbg.toml`)

```toml
[provider]
kind = "anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 30000

[analysis]
temperature = 0.1
timeout_ms = 45000

[cache]
max_ir_entries = 200
max_response_entries = 100
ttl_seconds = 7200
cache_dir = ".promptdbg/cache"

[lint]
on_save = true
on_type = false
```

### JSON (`.promptdbg.json`)

```json
{
  "provider": {
    "kind": "anthropic",
    "model": "claude-sonnet-4-20250514",
    "api_key_env": "ANTHROPIC_API_KEY",
    "timeout_ms": 30000
  },
  "analysis": {
    "temperature": 0.1,
    "timeout_ms": 45000
  },
  "cache": {
    "max_ir_entries": 200,
    "max_response_entries": 100,
    "ttl_seconds": 7200,
    "cache_dir": ".promptdbg/cache"
  }
}
```

## WorkspaceConfig

The deserialized workspace configuration structure.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    pub provider: Option<ProviderSection>,
    pub analysis: Option<AnalysisSection>,
    pub cache: Option<CacheSection>,
    pub lint: Option<LintSection>,
}
```

## Dependencies

- `prompt_ir` -- For `ProviderConfig`, `ProviderKind`, `AnalysisConfig`
- `serde` / `serde_json` -- Configuration deserialization
- `toml` -- TOML configuration file parsing

## Related Documentation

- [`ProviderConfig`](../prompt_ir/provider-config.md) -- The resolved configuration type
- [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) -- Analysis configuration
- [Configuration Guide](../../guide/providers/index.md) -- User-facing configuration guide
