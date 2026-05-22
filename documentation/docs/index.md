---
hide:
  - navigation
  - toc
description: PromptDbg is the IDE-grade debugger, language server, and static analyzer for LLM prompts. Breakpoints, traces, lint, and test generation — local-first, open-source, Rust-powered.
---

# PromptDbg

**The IDE-grade debugger, language server, and static analyzer for LLM prompts.**
Breakpoints, structured traces, lint, and test generation for `.prompt.rtpl` files and Claude-style `SKILL.md` directories. Works with OpenAI, Anthropic, Ollama, and any OpenAI-compatible endpoint.

[Quick start :material-arrow-right-thin:](getting-started/index.md){ .md-button .md-button--primary }
[See the comparison :material-arrow-right-thin:](compare.md){ .md-button }
[Read the FAQ :material-arrow-right-thin:](faq.md){ .md-button }

---

## What is PromptDbg?

PromptDbg is a debugger for large-language-model prompts. It treats prompts as programs: you write them in structured `.prompt.rtpl` files (Rust-style templates with inline `@rule`, `@condition`, and `@breakpoint` annotations), the toolchain compiles them to a stable intermediate representation, and you debug them with the same primitives you use for code — breakpoints, stepping, scoped variable inspection, and structured execution traces. A `tower-lsp`-based language server powers in-editor diagnostics, outline trees, and code lenses. A Debug Adapter Protocol server drives the same debugger from VS Code, the CLI, or any DAP-aware editor. PromptDbg is written in Rust, ships as a single static binary, and runs entirely on your machine.

---

## Key Features

<div class="grid cards" markdown>

-   :material-monitor-edit: **Structured Editing**

    ---

    Outline trees, semantic tokens, code lenses, and diagnostics for `.prompt.rtpl` files and `SKILL.md` directories — just like Rust or TypeScript in your editor.

-   :material-bug-check: **Deterministic Debugging**

    ---

    Set breakpoints on rules and conditions, step through template branches, inspect scoped variables, and replay traces when regressions appear.

-   :material-magnify-scan: **LLM-Powered Analysis**

    ---

    A fast model (gpt-4o-mini, Claude Haiku) handles IR generation, lint, autofix, breakpoint suggestion, and per-rule test generation.

-   :material-swap-horizontal: **Provider Flexibility**

    ---

    OpenAI, Anthropic, Ollama, vLLM, LM Studio, or any OpenAI-compatible HTTP endpoint. Local-first; no third-party telemetry.

</div>

---

## Quick Start

### 1. Install

```bash
cargo install promptdbg
```

Or build from source: `git clone https://github.com/skelf-research/lmdbg.git && cd lmdbg && cargo build --release`.

### 2. Set your API key

```bash
export OPENAI_API_KEY="sk-..."   # or ANTHROPIC_API_KEY, or PROMPTDBG_PROVIDER=local
```

### 3. Create a prompt

```rtpl title="hello.prompt.rtpl"
// @rule RULE:GREETING
You are a friendly assistant.

{{ user_input }}
```

### 4. Debug

=== "VS Code"

    Open the file and press ++f5++. PromptDbg auto-detects your provider.

=== "CLI"

    ```bash
    promptdbg debug hello.prompt.rtpl --context '{"user_input": "Hello!"}'
    ```

---

## How It Works

```mermaid
graph LR
    A[.prompt.rtpl file] --> B[prompt_template]
    B --> C[prompt_slm<br/>SLM compiler]
    C --> D[Prompt IR]
    D --> E[prompt_lsp<br/>editor features]
    D --> F[prompt_runtime]
    F --> G[Provider client]
    G --> H[PromptTrace]
    F --> I[prompt_dap<br/>debug session]
```

1. **Template evaluation** — `prompt_template` renders the file against your context, tracking every branch, variable access, and loop iteration.
2. **IR generation** — `prompt_slm` calls a small fast model to compile rules, conditions, and breakpoints into a stable `PromptIR`.
3. **Runtime execution** — `prompt_runtime` orchestrates the LLM call, instruments breakpoints, and produces a `PromptTrace`. The DAP server streams it to the editor; the CLI prints it.

---

## How does PromptDbg compare to LangSmith / Promptfoo / PromptLayer / Helicone?

| | **PromptDbg** | LangSmith | Promptfoo | PromptLayer | Helicone |
|---|---|---|---|---|---|
| Primary job | Debug | Observe | Evaluate | Observe | Observe |
| Breakpoints & step-debug | ✅ | — | — | — | — |
| LSP / in-editor diagnostics | ✅ | — | — | — | — |
| Self-hostable | ✅ | partial | ✅ | partial | ✅ |
| License | MIT | proprietary | MIT | proprietary | Apache 2.0 |

PromptDbg is debug-first; the others are observe-first or evaluate-first. They pair well — PromptDbg in development, an observability tool in production. See [Compare](compare.md) for the full table and per-tool guidance.

---

## Next Steps

- [Getting Started](getting-started/index.md) — full installation, first prompt, troubleshooting.
- [User Guide](guide/index.md) — templates, debugging, providers, analysis, caching.
- [CLI Reference](cli/index.md) — all 14 subcommands with options and examples.
- [VS Code Extension](vscode/index.md) — editor integration features.
- [API Reference](api/index.md) — Rust library docs for embedding the runtime in your app.
- [FAQ](faq.md) — common questions with detailed answers.
- [Production use](production-use.md) — CI, caching, secrets, telemetry, redaction.
- [Compare](compare.md) — feature-by-feature comparison with alternatives.
