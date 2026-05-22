---
description: PromptDbg Rust API reference — public types and functions across the eight workspace crates (prompt_ir, prompt_template, prompt_slm, prompt_runtime, prompt_lsp, prompt_dap, prompt_config, promptdbg).
---

# API Reference

This section provides comprehensive documentation for all public APIs in the PromptDbg workspace. The project is organized as a Rust workspace with eight crates, each responsible for a distinct layer of functionality.

## Crate Map

| Crate | Purpose | Key Exports |
|-------|---------|-------------|
| [`prompt_ir`](prompt_ir/index.md) | Shared data types and intermediate representation | `PromptIR`, `IRNode`, `PromptTrace`, `ProviderConfig` |
| [`prompt_template`](prompt_template/index.md) | Template parsing, rendering, and annotation extraction | `render()`, `parse_annotations()`, `RenderResult` |
| [`prompt_slm`](prompt_slm/index.md) | AI-powered analysis via language models | `AnalysisProvider`, `AnalysisClient` |
| [`prompt_runtime`](prompt_runtime/index.md) | Prompt execution, debugging, caching, and telemetry | `execute()`, `DebugConfig`, `Cache`, `MetricsCollector` |
| [`prompt_lsp`](prompt_lsp/index.md) | Language Server Protocol implementation | `PromptDbgServer`, custom `prompt/*` methods |
| [`prompt_dap`](prompt_dap/index.md) | Debug Adapter Protocol implementation | `DebugSession`, `DebugServer` |
| [`prompt_config`](prompt_config/index.md) | Configuration resolution and validation | `resolve_config()`, `auto_detect_provider()` |
| [`prompt_tests`](prompt_tests/index.md) | Test utilities and regression suites | `load_fixture()`, stability and regression suites |

## Architecture Overview

```
prompt_lsp / prompt_dap        (protocol layers)
        |           |
        v           v
    prompt_runtime             (execution engine)
        |       |
        v       v
prompt_template  prompt_slm   (template + analysis)
        \       /
         v     v
        prompt_ir              (shared types)
            |
            v
      prompt_config            (configuration)
```

## Dependency Graph

- **`prompt_ir`** -- No internal dependencies. Defines all shared types.
- **`prompt_template`** -- Depends on `prompt_ir` for `TextRange`, `IRNode`, annotations.
- **`prompt_slm`** -- Depends on `prompt_ir` for `PromptIR`, `AnalysisConfig`, diagnostics.
- **`prompt_runtime`** -- Depends on `prompt_ir`, `prompt_template`, `prompt_slm`, `prompt_config`.
- **`prompt_lsp`** -- Depends on `prompt_runtime`, `prompt_ir`.
- **`prompt_dap`** -- Depends on `prompt_runtime`, `prompt_ir`.
- **`prompt_config`** -- Depends on `prompt_ir` for `ProviderConfig`.
- **`prompt_tests`** -- Dev-dependency; depends on all other crates.

## Conventions

Throughout this documentation:

- Rust type signatures are shown in fenced code blocks with `rust` syntax highlighting.
- Required fields are listed first in struct tables; optional fields are marked with `Option<T>`.
- Methods are documented with their full signature and a brief description.
- Examples demonstrate common usage patterns.

!!! note "Version"
    This API reference documents the current `main` branch. APIs may change before the 1.0 release.
