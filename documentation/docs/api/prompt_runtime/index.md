# prompt_runtime

The `prompt_runtime` crate is the execution engine for PromptDbg. It orchestrates template rendering, LLM provider communication, debugging, caching, and telemetry collection.

## Overview

This crate provides:

- **Execution** -- Run prompts through template rendering and LLM providers
- **Debugging** -- Breakpoints, step-through execution, and variable inspection
- **Caching** -- IR and response caching for development efficiency
- **Telemetry** -- Metrics collection for template, provider, and breakpoint operations
- **Provider Client** -- Abstraction for LLM communication

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `execute()` | Function | Execute a prompt with optional debugging | [execute.md](execute.md) |
| `execute_with_details()` | Function | Execute with full detail reporting | [execute.md](execute.md#execute_with_details) |
| `DebugConfig` | Struct | Debug execution configuration | [debug-config.md](debug-config.md) |
| `BreakpointLocation` | Struct | Breakpoint specification | [debug-config.md](debug-config.md#breakpointlocation) |
| `ExecutionResult` | Struct | Detailed execution output | [debug-config.md](debug-config.md#executionresult) |
| `BreakpointHit` | Struct | Breakpoint hit information | [debug-config.md](debug-config.md#breakpointhit) |
| `RuntimeError` | Enum | Runtime error types | [execute.md](execute.md#runtimeerror) |
| `Cache` | Struct | IR and response caching | [cache.md](cache.md) |
| `CacheConfig` | Struct | Cache configuration | [cache.md](cache.md#cacheconfig) |
| `MetricsCollector` | Struct | Telemetry collection | [telemetry.md](telemetry.md) |
| `ProviderClient` | Trait | LLM provider abstraction | [provider-client.md](provider-client.md) |
| `create_client()` | Function | Create a provider client | [provider-client.md](provider-client.md#create_client) |

## Quick Example

```rust
use prompt_runtime::{execute, DebugConfig, BreakpointLocation};
use prompt_ir::{ProviderConfig, ProviderKind};
use serde_json::json;

// Configure the LLM provider
let provider_config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(30000),
};

// Configure debugging
let debug_config = DebugConfig {
    context: json!({
        "user_name": "Alice",
        "role": "admin"
    }),
    breakpoints: vec![
        BreakpointLocation::at_line(10),
        BreakpointLocation::at_line(25).with_condition("role == \"admin\""),
    ],
    template_only: false,
    stop_on_entry: false,
};

// Execute the prompt
let trace = execute(
    &prompt_content,
    &ir,
    &provider_config,
    &debug_config,
).await?;

println!("Completed: {}", trace.completed);
if let Some(answer) = &trace.final_answer {
    println!("Answer: {}", answer);
}
```

## Architecture

```
execute() / execute_with_details()
    |
    +-- Template Rendering (prompt_template)
    |       |
    |       v
    |   RenderResult
    |
    +-- Provider Client
    |       |
    |       v
    |   LLM Response
    |
    +-- Debug Engine
    |       |
    |       v
    |   BreakpointHit / Step Control
    |
    +-- Cache Layer
    |       |
    |       v
    |   IR Cache / Response Cache
    |
    +-- Metrics Collector
            |
            v
        Telemetry Data
```

## Execution Modes

| Mode | Description | Use Case |
|------|-------------|----------|
| Full execution | Template + LLM call | Production, integration testing |
| Template-only | Template rendering without LLM | Template debugging, offline development |
| Debug with breakpoints | Pauses at specified locations | Interactive debugging |
| Stop on entry | Pauses before any execution | Initial state inspection |

## Dependencies

- `prompt_ir` -- Shared types (`PromptIR`, `ProviderConfig`, `PromptTrace`)
- `prompt_template` -- Template rendering
- `prompt_slm` -- AI analysis integration
- `prompt_config` -- Configuration resolution
- `reqwest` -- HTTP client for LLM providers
- `tokio` -- Async runtime
- `serde` / `serde_json` -- Serialization
