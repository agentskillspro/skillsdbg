---
description: PromptDbg data model reference — PromptIR, PromptTrace, ProviderConfig, AnalysisConfig, diagnostics, cache config, and telemetry schemas with JSON examples.
---

# Data Models

This section documents the shared JSON schemas and Rust type definitions used throughout PromptDbg. These data models form the communication contract between the CLI, VS Code extension, language server, and provider integrations.

## Overview

PromptDbg uses a set of well-defined data models that flow through the system at various stages of prompt debugging and analysis. All models are serializable to JSON and are used for inter-process communication, caching, and persistence.

## Data Flow

```
+------------------+       +----------------+       +------------------+
|  Prompt Source   | ----> |   Parser/IR    | ----> |   PromptIR       |
|  (.prompt file)  |       |   Generation   |       |   (AST output)   |
+------------------+       +----------------+       +------------------+
                                                           |
                           +----------------+              |
                           | ProviderConfig | --+          v
                           +----------------+   |   +------------------+
                                                +-->|   Analysis       |
                           +----------------+   |   |   Engine         |
                           | AnalysisConfig | --+   +------------------+
                           +----------------+              |
                                                           v
                           +----------------+       +------------------+
                           |  CacheConfig   | <---> |   PromptTrace    |
                           +----------------+       |   (step output)  |
                                                    +------------------+
                                                           |
                                                           v
                           +----------------+       +------------------+
                           |   Telemetry    | <---- |   Diagnostics    |
                           |   Metrics      |       |   & Fixes        |
                           +----------------+       +------------------+
```

## Model Categories

| Category | Models | Purpose |
|----------|--------|---------|
| **IR** | `PromptIR`, `IRNode`, `IRKind`, `TextRange`, `IRNodeMeta`, `IRMeta` | Intermediate representation of parsed prompts |
| **Configuration** | `ProviderConfig`, `AnalysisConfig`, `CacheConfig` | System and provider configuration |
| **Execution** | `PromptTrace`, `TraceStep`, `TraceStepKind` | Debugging trace and step recording |
| **Diagnostics** | `PromptDiagnostic`, `SuggestedFix`, `TextEdit`, `DiagnosticSeverity` | Error reporting and code fixes |
| **Telemetry** | `TemplateMetrics`, `ProviderMetrics`, `LintMetrics`, `BreakpointMetrics` | Runtime performance metrics |

## Shared Types

Several types are shared across multiple models:

- **`TextRange`** -- Used by both `IRNode` and `PromptDiagnostic` to represent source locations
- **`ProviderKind`** -- Used by both `ProviderConfig` and `AnalysisConfig` to identify LLM providers
- **`IRKind`** / `TraceStepKind` / `DiagnosticSeverity` -- Enumerations that categorize entities

## Serialization

All models support:

- **JSON** -- Primary serialization format for IPC, API responses, and caching
- **TOML** -- Used for configuration files (`ProviderConfig`, `AnalysisConfig`, `CacheConfig`)
- **Rust structs** -- Native in-memory representation with `serde` derive macros

!!! info "Serde Conventions"
    All Rust types use `#[serde(rename_all = "snake_case")]` for JSON field naming.
    Optional fields are omitted from JSON output when `None` using `#[serde(skip_serializing_if = "Option::is_none")]`.

## Pages in This Section

- [PromptIR](prompt-ir.md) -- Intermediate representation schema for parsed prompts
- [ProviderConfig](provider-config.md) -- LLM provider configuration
- [AnalysisConfig](analysis-config.md) -- Analysis engine configuration
- [PromptTrace](prompt-trace.md) -- Execution trace and step recording
- [Diagnostics](diagnostics.md) -- Diagnostic messages and suggested fixes
- [CacheConfig](cache-config.md) -- Cache layer configuration
- [Telemetry](telemetry.md) -- Runtime metrics schemas
- [JSON Examples](json-examples.md) -- Complete end-to-end JSON examples
