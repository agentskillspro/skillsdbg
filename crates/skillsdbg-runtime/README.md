# skillsdbg_runtime

[![crates.io](https://img.shields.io/crates/v/skillsdbg_runtime.svg?logo=rust)](https://crates.io/crates/skillsdbg_runtime)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_runtime?logo=docs.rs)](https://docs.rs/skillsdbg_runtime)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Execute LLM prompts with structured tracing, breakpoint instrumentation, content-addressed caching, and a provider-agnostic client trait.

`skillsdbg_runtime` is the execution layer of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It renders templates, drives the LLM call, instruments breakpoints, captures a structured `PromptTrace`, caches responses for deterministic replay, and exposes telemetry hooks. The DAP server in [`skillsdbg_dap`](https://crates.io/crates/skillsdbg_dap) drives this same engine in stepwise mode.

## What this crate provides

- **`execute(content, &ir, &provider, &debug_cfg)`** — one call to render, instrument, invoke the LLM, and return a full `ExecutionResult`.
- **`execute_template_only(content, &ctx)`** — fast path that stops after template rendering (no LLM call).
- **`StepwiseExecutor`** — pausable executor used by the DAP server; `step()`, `continue_execution()`, scoped variable inspection.
- **`ProviderClient` trait** — async `complete(prompt)` + `supports_streaming()`. Implementations ship for OpenAI, Anthropic, custom HTTP / OpenAI-spec endpoints, and local providers (Ollama et al).
- **`create_client(&provider_config)`** — factory returning a boxed `ProviderClient`.
- **`cache::Cache`** — content-addressed LRU cache for IR and provider responses, with optional on-disk persistence and TTL-based expiration.
- **`telemetry::MetricsCollector`** — lint, breakpoint, template, and per-provider metrics.
- **`skill_executor::SkillExecutor`** — multi-phase Claude skill execution (substitution → reference load → command exec → prompt build → LLM call).

## Install

```toml
[dependencies]
skillsdbg_runtime = "0.1"
skillsdbg_ir = "0.1"
skillsdbg_config = "0.1"
tokio = { version = "1", features = ["full"] }
serde_json = "1"
```

## Example

Render, call the LLM, and inspect the trace:

```rust
use skillsdbg_config::auto_detect_provider;
use skillsdbg_ir::{PromptIR, TextRange};
use skillsdbg_runtime::{execute, DebugConfig};
use serde_json::json;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let content = "// @rule RULE:GREETING\nYou are a helpful assistant. {{ question }}";

    // In a real app, get this from skillsdbg_slm::AnalysisClient::generate_ir(...).
    let ir = PromptIR {
        uri: "memory://demo".into(),
        version: 1,
        nodes: vec![/* … */],
        meta: None,
    };

    let provider = auto_detect_provider()?;
    let debug_cfg = DebugConfig {
        context: json!({ "question": "What is the capital of France?" }),
        breakpoints: vec![],
        template_only: false,
        stop_on_entry: false,
    };

    let trace = execute(content, &ir, &provider, &debug_cfg).await?;

    for step in &trace.steps {
        println!("{:?}: {}", step.kind, step.explanation.as_deref().unwrap_or(""));
    }

    Ok(())
}
```

Run template-only (no API key required, useful for CI and tests):

```rust
use skillsdbg_runtime::execute_template_only;
use serde_json::json;

let result = execute_template_only(
    "Hello, {{ name }}!",
    &json!({ "name": "World" }),
)?;
assert_eq!(result.output, "Hello, World!");
```

## Caching for replay

Wrap any run with the on-disk cache for deterministic, free re-runs:

```rust
use skillsdbg_runtime::cache::{init_global_cache, Cache};
use std::path::PathBuf;

init_global_cache(Cache::persistent(PathBuf::from(".skillsdbg-cache")));
// Subsequent identical (prompt, provider, model) tuples hit the cache.
```

## Provider support

| Provider | Backend | Notes |
|---|---|---|
| OpenAI | [`async-openai`](https://crates.io/crates/async-openai) | Default. Supports streaming. |
| Anthropic | raw [`reqwest`](https://crates.io/crates/reqwest) | Talks to `api.anthropic.com/v1/messages`. |
| CustomHttp | raw `reqwest` | Any OpenAI-compatible chat-completions endpoint (vLLM, LM Studio, gateways). |
| Local | `CustomHttp` wrapper | Defaults to `http://localhost:11434` for Ollama. |

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir) — `PromptIR`, `PromptTrace`, `ProviderConfig`.
- [`skillsdbg_dap`](https://crates.io/crates/skillsdbg_dap) — DAP server driving `StepwiseExecutor`.
- [`skillsdbg_slm`](https://crates.io/crates/skillsdbg_slm) — analyzer that produces the IR consumed here.
- [Debugging guide](https://skillsdbg.agentskillspro.com/guide/debugging/) — debug modes, breakpoints, traces.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
