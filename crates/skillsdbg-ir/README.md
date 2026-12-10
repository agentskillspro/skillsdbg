# skillsdbg_ir

[![crates.io](https://img.shields.io/crates/v/skillsdbg_ir.svg?logo=rust)](https://crates.io/crates/skillsdbg_ir)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_ir?logo=docs.rs)](https://docs.rs/skillsdbg_ir)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Shared intermediate representation (IR), traces, diagnostics, and provider config for LLM prompts.

`skillsdbg_ir` is the data-model crate at the bottom of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. Every other crate in the workspace (`skillsdbg_template`, `skillsdbg_slm`, `skillsdbg_runtime`, `skillsdbg_lsp`, `skillsdbg_dap`, `skillsdbg_config`) builds on these types.

## What this crate provides

- **`PromptIR` and `IRNode`** — the stable, serde-friendly representation of a compiled prompt: rules, conditions, breakpoints, sections, skill instructions, directives.
- **`PromptTrace` and `TraceStep`** — structured execution traces with timestamps, partial answers, and `rules_used` / `rules_considered` / `breakpoints_hit` arrays.
- **`PromptDiagnostic`** — lint/analysis output with severity, code, range, and human-readable message.
- **`ProviderConfig` and `AnalysisConfig`** — provider-agnostic LLM configuration with OpenAI, Anthropic, custom HTTP, and local-backend kinds.
- **`GeneratedTestCase` and `SuggestedBreakpoint`** — outputs from the SLM-powered analyzer.
- **`TextRange`** — line/column source ranges for editor mapping.

The crate has no business logic — it is types, serde derives, small constructors, and a tiny set of helpers. That keeps it cheap to depend on and easy to embed in adjacent tools.

## Install

```toml
[dependencies]
skillsdbg_ir = "0.1"
```

## Example

Build a `PromptIR` by hand and round-trip it through JSON — exactly what the language server does after the SLM compiles a `.prompt.rtpl` file:

```rust
use skillsdbg_ir::{IRKind, IRNode, PromptIR, TextRange};

fn main() {
    let ir = PromptIR {
        uri: "file:///hello.prompt.rtpl".into(),
        version: 1,
        nodes: vec![
            IRNode {
                id: "RULE:GREETING".into(),
                kind: IRKind::Rule,
                label: Some("Friendly assistant".into()),
                range: TextRange::new(0, 0, 0, 28),
                meta: Default::default(),
            },
            IRNode {
                id: "BREAKPOINT:BEFORE_ANSWER".into(),
                kind: IRKind::Breakpoint,
                label: None,
                range: TextRange::new(5, 0, 5, 40),
                meta: Default::default(),
            },
        ],
        meta: None,
    };

    let json = serde_json::to_string_pretty(&ir).unwrap();
    println!("{json}");

    let parsed: PromptIR = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.rules().len(), 1);
    assert_eq!(parsed.breakpoints().len(), 1);
}
```

## Key types

| Type | Role |
|---|---|
| `PromptIR` | The full compiled representation of one prompt file. |
| `IRNode` / `IRKind` | A single element (rule, condition, breakpoint, section, directive, skill instruction or constraint). |
| `TextRange` | Source range with `start_line`, `start_col`, `end_line`, `end_col`. |
| `PromptTrace` / `TraceStep` / `TraceStepKind` | Ordered execution record produced by the runtime. |
| `PromptDiagnostic` / `DiagnosticSeverity` | Lint and analysis output. |
| `ProviderConfig` / `ProviderKind` | Provider/model/endpoint/timeout/api key. |
| `AnalysisConfig` | Configuration for the analyzer model (typically a faster/cheaper model than the runtime). |
| `GeneratedTestCase` / `SuggestedBreakpoint` | SLM-generated artifacts. |

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_template`](https://crates.io/crates/skillsdbg_template) — Rust-style templating with branch/variable tracing.
- [`skillsdbg_slm`](https://crates.io/crates/skillsdbg_slm) — the LLM-powered analyzer that produces `PromptIR`.
- [`skillsdbg_runtime`](https://crates.io/crates/skillsdbg_runtime) — runtime that consumes `PromptIR` and emits `PromptTrace`.
- [`skillsdbg_lsp`](https://crates.io/crates/skillsdbg_lsp) — language server that surfaces `IRNode`s as document symbols.
- [Architecture guide](https://skillsdbg.agentskillspro.com/architecture/) — how these pieces fit together.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
