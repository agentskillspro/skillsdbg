# prompt_ir

The `prompt_ir` crate defines the shared intermediate representation (IR) and data types used across the entire PromptDbg workspace. It contains no business logic -- only type definitions, simple constructors, and convenience methods.

## Overview

This crate provides:

- **Intermediate Representation** -- `PromptIR` and `IRNode` for representing parsed prompt structure
- **Configuration Types** -- `ProviderConfig` and `AnalysisConfig` for LLM provider settings
- **Trace Types** -- `PromptTrace` and `TraceStep` for execution recording
- **Diagnostic Types** -- `PromptDiagnostic` for linting and analysis results
- **Test Types** -- `GeneratedTestCase` and `SuggestedBreakpoint` for AI-generated outputs

## Modules

| Module | Description | Documentation |
|--------|-------------|---------------|
| IR Core | `PromptIR`, `IRNode`, `IRKind`, `TextRange` | [prompt-ir.md](prompt-ir.md), [ir-node.md](ir-node.md) |
| Provider Config | `ProviderConfig`, `ProviderKind`, `AnalysisConfig` | [provider-config.md](provider-config.md) |
| Trace | `PromptTrace`, `TraceStep`, `TraceStepKind` | [prompt-trace.md](prompt-trace.md) |
| Diagnostics | `PromptDiagnostic`, `DiagnosticSeverity` | [diagnostics.md](diagnostics.md) |
| Test Cases | `GeneratedTestCase`, `TestKind` | [test-case.md](test-case.md) |
| Breakpoints | `SuggestedBreakpoint` | [suggested-breakpoint.md](suggested-breakpoint.md) |

## Quick Example

```rust
use prompt_ir::{PromptIR, IRNode, IRKind, TextRange};

// Create a simple IR
let ir = PromptIR {
    uri: "file:///prompts/example.prompt".to_string(),
    version: 1,
    nodes: vec![
        IRNode {
            id: "rule-1".to_string(),
            kind: IRKind::Rule,
            label: Some("safety-check".to_string()),
            range: TextRange { start_line: 1, start_col: 0, end_line: 3, end_col: 0 },
            meta: Default::default(),
        },
    ],
    meta: None,
};

// Query nodes by kind
let rules = ir.rules();
assert_eq!(rules.len(), 1);
```

## Re-exports

All public types are re-exported from the crate root:

```rust
pub use ir::{PromptIR, IRNode, IRKind, IRNodeMeta, IRMeta, TextRange};
pub use config::{ProviderConfig, ProviderKind, AnalysisConfig};
pub use trace::{PromptTrace, TraceStep, TraceStepKind};
pub use diagnostics::{PromptDiagnostic, DiagnosticSeverity};
pub use test_case::{GeneratedTestCase, TestKind};
pub use breakpoint::SuggestedBreakpoint;
```

## Dependencies

This crate has minimal external dependencies:

- `serde` -- Serialization/deserialization for all types
- `serde_json` -- JSON support for `Value` fields
