# Architecture Guide

> **Deeper reference:** see the full [Architecture section](../documentation/docs/architecture/index.md) on the MkDocs site for crate dependency graphs, data flow, LSP/DAP protocols, error handling, and the security model. This file is the quick in-repo snapshot.

This document explains how PromptDbg is structured end-to-end: templated prompt authoring, SLM-backed compilation, LSP services, and debug runtime orchestration.

## Goals
- Treat prompt authoring like software development with structure, diagnostics, and debugging.
- Keep editing feedback fast by outsourcing prompt parsing/IR generation to an inexpensive Small Language Model (SLM).
- Provide deterministic trace data during LLM execution to map runtime behavior back to source rules and conditions.
- Support multiple providers and models through a unified configuration story.

## Developer experience highlights
- Prompts feel like code: outlines, semantic tokens, code lenses, and diagnostics all react to every edit.
- Breakpoints and traces reveal precisely which rule fired, which condition blocked, and how template branches resolved.
- Generated tests and lints shorten feedback loops: edge cases surface instantly without expensive LLM calls.
- Provider switches require only config tweaks, so experiments with local or hosted models never disrupt the workflow.

## High-level flow
```
 Prompt file (.prompt.rtpl)
        │
        │ edit/save (LSP notifications)
        ▼
  prompt_lsp daemon
        │
        ├─ calls prompt_slm → PromptIR cache
        ├─ surfaces symbols/diagnostics/code lenses
        └─ triggers debug runs via prompt_runtime
```

1. Developers edit `.prompt.rtpl` files containing Rust-style templating, including annotations such as `// @rule RULE:...`, `// @condition ...`, and `// @breakpoint ...`.
2. Each change triggers `prompt_slm`, which acts as a prompt compiler producing a stable `PromptIR`. The IR is cached with the document version and reused for semantic features.
3. When the user starts debugging, the daemon validates provider configuration, evaluates the template, injects IR summaries into the runtime request, and streams trace data back to the client UI.

## Sequence diagram: Debug session

```
┌────────┐     ┌───────────┐     ┌───────────┐     ┌─────────────┐     ┌──────────┐
│ Editor │     │prompt_lsp │     │prompt_slm │     │prompt_runtime│     │ Provider │
└───┬────┘     └─────┬─────┘     └─────┬─────┘     └──────┬──────┘     └────┬─────┘
    │                │                 │                  │                 │
    │ textDocument/  │                 │                  │                 │
    │ didChange      │                 │                  │                 │
    │───────────────>│                 │                  │                 │
    │                │  parse(text)    │                  │                 │
    │                │────────────────>│                  │                 │
    │                │                 │                  │                 │
    │                │  PromptIR       │                  │                 │
    │                │<────────────────│                  │                 │
    │                │                 │                  │                 │
    │ diagnostics    │ [cache IR]      │                  │                 │
    │<───────────────│                 │                  │                 │
    │                │                 │                  │                 │
    │ debug/launch   │                 │                  │                 │
    │───────────────>│                 │                  │                 │
    │                │ validate config │                  │                 │
    │                │─────────────────────────────────-->│                 │
    │                │                 │                  │                 │
    │                │                 │   render(ctx)    │                 │
    │                │                 │<─────────────────│                 │
    │                │                 │                  │                 │
    │                │                 │   rendered text  │                 │
    │                │                 │─────────────────>│                 │
    │                │                 │                  │                 │
    │                │                 │                  │ complete(prompt)│
    │                │                 │                  │────────────────>│
    │                │                 │                  │                 │
    │                │                 │                  │ response+trace  │
    │                │                 │                  │<────────────────│
    │                │                 │                  │                 │
    │ trace events   │                 │                  │                 │
    │<───────────────│<────────────────────────────────────                 │
    │                │                 │                  │                 │
```

## Caching strategy

PromptDbg caches data at multiple levels to keep the editing experience responsive:

| Cache | Key | TTL | Invalidation |
|-------|-----|-----|--------------|
| IR cache | Content hash (SHA-256) | Configurable (default 1h) | Content change, LRU eviction |
| Lint results | `(uri, version)` | Session | Document change |
| Provider responses | `(prompt_hash, provider, model)` | Configurable (default 5m) | Manual, config change, LRU eviction |
| SLM connection | Singleton | Persistent | Daemon restart |

The IR cache is the most critical—every LSP feature (symbols, diagnostics, code lenses) reads from it. Cache misses trigger synchronous SLM calls, so the daemon pre-warms the cache on `textDocument/didOpen`.

### Content-addressed caching

The `cache` module implements content-addressed caching with LRU eviction:

```rust
pub struct Cache {
    config: CacheConfig,
    ir_cache: RwLock<HashMap<u64, CachedIR>>,
    response_cache: RwLock<HashMap<u64, CachedResponse>>,
}
```

Key features:
- **Content hashing** – Cache keys are derived from content hashes, not URIs, enabling cross-file deduplication
- **LRU eviction** – Automatic eviction when cache exceeds `max_ir_entries` or `max_response_entries`
- **TTL-based expiry** – Entries expire after configurable duration
- **Disk persistence** – Optional persistence for response cache across daemon restarts
- **Replay support** – Cached responses enable deterministic replay during debugging

## Telemetry and metrics

The `telemetry` module collects runtime metrics for observability:

```rust
pub struct MetricsCollector {
    template_metrics: RwLock<TemplateMetrics>,
    provider_metrics: RwLock<ProviderMetrics>,
    lint_metrics: RwLock<LintMetrics>,
    breakpoint_metrics: RwLock<BreakpointMetrics>,
    counters: MetricsCounters,
}
```

Tracked metrics include:
- **Template metrics** – Render count, success rate, average render time
- **Provider metrics** – Request count, success rate, average latency, error breakdown
- **Lint metrics** – Total diagnostics, breakdown by severity, common diagnostic codes
- **Breakpoint metrics** – Hit count, breakpoints per session, most-hit breakpoints

Metrics are exposed via `promptdbg metrics` for CLI access and can be exported to external observability systems.

## Error handling

Errors flow through a unified `PromptDbgError` type that maps to appropriate responses:

```rust
pub enum PromptDbgError {
    // Template errors → diagnostics
    TemplateParseError { range: TextRange, message: String },
    TemplateRenderError { variable: String, message: String },

    // SLM errors → degraded mode + warning
    SlmConnectionError { endpoint: String },
    SlmParseError { raw_response: String },

    // Provider errors → debug session failure
    ProviderAuthError { provider: ProviderKind },
    ProviderTimeoutError { timeout_ms: u64 },
    ProviderRateLimitError { retry_after: Option<u64> },

    // Config errors → actionable user message
    ConfigMissingField { field: &'static str },
    ConfigInvalidValue { field: &'static str, value: String },
}
```

**Recovery strategies:**
- Template errors: Show inline diagnostics, allow partial IR generation
- SLM errors: Fall back to regex-based IR extraction, warn user
- Provider errors: Surface in debug console with suggested fixes
- Config errors: Block debug launch, show quickfix actions

## Modules
- **prompt_template** – Parses and evaluates templated prompt files. Supports interpolation (`{{ expr }}`), logic blocks (`{% if ... %}`), loops, and includes. Emits precise errors with ranges for diagnostics.
- **prompt_slm** – Client library for the SLM powering IR generation, linting, breakpoint suggestions, lint autofixes, and automated test generation. Guarantees deterministic node IDs and records engine metadata (version, confidence).
- **prompt_ir** – Shared serde-friendly definitions for IR nodes, diagnostics, test cases, traces, and autofix types.
- **prompt_runtime** – Executes prompts against configured providers. Responsibilities include template evaluation, IR attachment, breakpoint handling, stepping controls, trace aggregation, caching, and telemetry collection.
  - **cache** – Content-addressed IR and response caching with LRU eviction, TTL expiry, and optional disk persistence.
  - **telemetry** – Metrics collection for template rendering, provider requests, lint diagnostics, and breakpoint usage.
- **prompt_lsp** – Language Server implementation that wires document events to the SLM, publishes diagnostics, serves semantic information, and bridges to debugging capabilities.
- **prompt_dap** – Debug Adapter (or custom LSP request handlers) exposing `launch`, `setBreakpoints`, `continue`, `next`, and `evaluate` semantics tailored for prompts.
- **prompt_config** – Library that merges configuration sources (launch configs, file annotations, workspace files, editor settings, environment variables) into a `ProviderConfig`. Supports zero-config via auto-detection of API keys.
- **prompt_tests** – Regression test suites covering IR stability, runtime traces, template rendering, and provider adapter behavior.
- **promptdbg** – CLI binary exposing commands for running, debugging, analyzing, testing, and fixing prompts.

## Provider abstraction

The `ProviderClient` trait abstracts all LLM providers behind a common interface. See the [README](../README.md#provider-configuration) for configuration details and [Provider Configuration](providers.md) for setup guides.

```rust
#[async_trait]
pub trait ProviderClient: Send + Sync {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, ProviderError>;
    async fn stream(&self, request: CompletionRequest) -> Result<CompletionStream, ProviderError>;
    fn supports_streaming(&self) -> bool;
}
```

Available adapters: `OpenAiClient`, `AnthropicClient`, `CustomHttpClient`, `LocalClient`.

## Templating format
- File extension: `*.prompt.rtpl`.
- Interpolation: `{{ variable }}`.
- Logic: `{% if condition %} ... {% else %} ... {% endif %}`.
- Loops and includes supported for reusable rule lists.
- Inline annotations allow explicit rule/condition/breakpoint tagging:
  ```
  // @rule RULE:STYLE_CASUAL category=style
  // @condition CONDITION:EDGECASE_AB
  // @breakpoint BREAKPOINT:EDGECASE_AB conditionRef=CONDITION:EDGECASE_AB
  ```
- The SLM can infer nodes when annotations are absent, marking them as `inferred` in metadata.

## Prompt compiler (SLM) responsibilities

> **Note:** "SLM" refers to the analysis role, not necessarily a small model. The `prompt_slm` crate abstracts the analysis engine and can use any LLM provider (OpenAI, Anthropic, etc.) with specialized prompts. This allows bootstrapping with existing providers before optimizing with dedicated small models later.

**Core responsibilities:**
- Parse edited documents (temperature 0) and emit JSON that matches the `PromptIR` schema.
- Provide confidence scores, parser version, and warnings to help the UI flag uncertain analyses.
- Offer additional services:
  - `lint` – detect conflicting instructions, unreachable conditions, malformed annotations, or template errors.
  - `suggest_breakpoints` – recommend strategic breakpoint nodes.
  - `generate_tests` – create positive/negative/edge input scenarios for targeted rules.
- Gracefully degrade: when parsing fails, return a best-effort IR with a single top-level section so the editor remains usable.

**Implementation options:**
| Approach | Pros | Cons |
|----------|------|------|
| Use target LLM (GPT-4, Claude) | No extra setup, high quality | Higher cost, slower |
| Use fast model (GPT-4o-mini, Haiku) | Lower cost, faster | May need prompt tuning |
| Dedicated fine-tuned model | Optimized for task, lowest latency | Requires training data |
| Local model (Ollama) | Free, private | Quality varies by model |

See [Analysis Prompts](analysis-prompts.md) for the prompts used by each service.

## Runtime responsibilities
1. **Template evaluation**
   - Load the `.prompt.rtpl` file.
   - Render with the provided `templateContext` and configuration overrides.
   - Surface syntax/value errors as diagnostics without hitting a provider.
2. **LLM execution**
   - Combine the rendered prompt with the IR summary.
   - Send the request to the configured provider (OpenAI, Anthropic, custom HTTP, local).
   - Enforce timeouts and report network or model errors in debugger-friendly format.
3. **Trace instrumentation**
   - Instruct the LLM to output JSON trace blocks referencing IR node IDs (`rules_used`, `rules_considered`, `breakpoints_hit`).
   - Preserve per-step timestamps, explanations, and partial answers for timeline views.
4. **Breakpoint handling**
   - Map user-specified breakpoints to IR node IDs from the cache.
   - Pause execution (emit DAP `stopped` events) when a breakpoint ID appears in the runtime trace.
   - Support `continue`, `next`, and `evaluate` commands across template-only and full modes.

## Debug modes
- **Template-only** – Runs solely inside `prompt_template`, allowing inspection of evaluated branches, loop expansions, and intermediate variable values without network calls.
- **Full prompt** – Executes the entire pipeline (template + IR + LLM). Breakpoints can be set on explicit breakpoint nodes or any rule/condition. Runtime evidence maps back to source ranges for accurate highlighting.

## Example workflow
1. Author a new `system.prompt.rtpl` file with annotated rules and conditions.
2. Configure provider/model via `promptdbg.toml` or VS Code settings.
3. Watch document symbols populate in the outline tree and respond to lint warnings inline.
4. Use code lenses above rules to run generated tests or toggle breakpoints.
5. Launch a debug session with sample user input, step through breakpoint hits, inspect the rendered prompt, and review the trace.
6. Iterate on the prompt, re-run the tests, and commit when diagnostics pass.

## See also

- [Getting Started](getting-started.md) – Installation and first prompt walkthrough
- [Data Models](data-models.md) – Type definitions for IR, traces, and config
- [Analysis Prompts](analysis-prompts.md) – LLM prompts used by `prompt_slm`
- [Provider Configuration](providers.md) – Setup guides for each provider
- [Roadmap](roadmap.md) – Development milestones
- [Contributing](contributing.md) – Development setup and PR guidelines
