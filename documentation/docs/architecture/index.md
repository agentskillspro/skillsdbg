---
description: PromptDbg architecture — the crate dependency graph, LSP and DAP protocol details, error handling model, data flow, and the security boundary between local code and provider APIs.
---

# Architecture

PromptDbg is a developer toolchain that brings IDE-grade editing, debugging, and analysis to LLM prompt engineering. This section documents the internal architecture, design decisions, and protocol implementations that make this possible.

## Design Goals

PromptDbg was designed around five core goals:

| Goal | Description |
|------|-------------|
| **IDE-native experience** | Prompt engineers should get the same quality of tooling (autocomplete, diagnostics, debugging) that software engineers enjoy for traditional code. |
| **Provider agnosticism** | The toolchain must work with any LLM provider -- OpenAI, Anthropic, Azure, local models -- without coupling to vendor-specific APIs. |
| **Privacy first** | User prompts, API keys, and telemetry must never leave the local machine unless the user explicitly invokes a provider call. |
| **Incremental adoption** | Users can start with syntax highlighting alone and gradually adopt templates, debugging, and analysis without rewriting their workflow. |
| **Performance** | All editor interactions must feel instant (<50ms latency), even for large prompt files with complex template logic. |

## Design Principles

### Separation of Concerns

Each architectural layer has a single responsibility:

- **Parsing and IR** -- Transform prompt source text into a structured intermediate representation.
- **Configuration** -- Manage provider settings, model parameters, and workspace preferences.
- **Template Engine** -- Resolve variables, conditionals, and loops into concrete prompt text.
- **SLM Compiler** -- Use a small language model for semantic understanding of prompt structure.
- **Runtime** -- Execute prompt calls against configured providers and collect traces.
- **LSP Daemon** -- Expose editor features via the Language Server Protocol.
- **DAP Daemon** -- Expose debugging features via the Debug Adapter Protocol.
- **CLI** -- Provide command-line access to all functionality.

### Protocol-First Communication

PromptDbg communicates with editors exclusively through standardized protocols (LSP and DAP). This means:

- Any editor with LSP/DAP support works out of the box.
- The server process is stateless between requests where possible.
- Testing can be done against protocol messages without a real editor.

### Content-Addressed Caching

Expensive operations (SLM compilation, template expansion, provider calls) are cached using content-addressed hashing (SHA-256). This ensures:

- Identical inputs always hit the cache.
- No stale results -- if the input changes, the hash changes.
- Cache entries can be evicted safely without correctness issues.

### Graceful Degradation

Every feature has a fallback path:

- If the SLM is unavailable, regex-based parsing provides basic functionality.
- If a provider times out, the debug console shows actionable hints.
- If configuration is missing fields, quickfix actions offer to fill them in.

!!! info "Workspace Crate Structure"
    PromptDbg is organized as a Rust workspace with 9 crates. Each crate maps to one of the architectural layers described above. See the [Crate Graph](crate-graph.md) page for the full dependency structure.

## Technology Stack

| Technology | Role |
|-----------|------|
| **Rust** | Implementation language for all crates |
| **Tokio** | Async runtime for concurrent LSP/DAP handling |
| **tower-lsp** | LSP server framework |
| **reqwest** | HTTP client for LLM provider communication |
| **serde** | Serialization/deserialization of configs and protocol messages |
| **clap** | CLI argument parsing |
| **tracing** | Structured logging and diagnostics |

## Section Contents

- [System Overview](overview.md) -- High-level component diagram and interaction summary.
- [Data Flow](data-flow.md) -- Sequence diagrams for editing, debugging, and analysis flows.
- [Crate Graph](crate-graph.md) -- Dependency graph, compilation order, and crate exports.
- [LSP Protocol](lsp-protocol.md) -- Lifecycle, document sync, and custom prompt methods.
- [DAP Protocol](dap-protocol.md) -- Debug commands, breakpoint handling, and trace delivery.
- [Error Handling](error-handling.md) -- Error taxonomy, recovery strategies, and user surfaces.
- [Security Model](security.md) -- API key handling, privacy guarantees, and HTTPS enforcement.
