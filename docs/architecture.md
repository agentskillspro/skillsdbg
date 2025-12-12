# Architecture Guide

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

## Modules
- **prompt_template** – Parses and evaluates templated prompt files. Supports interpolation (`{{ expr }}`), logic blocks (`{% if ... %}`), loops, and includes. Emits precise errors with ranges for diagnostics.
- **prompt_slm** – Client library for the SLM powering IR generation, linting, breakpoint suggestions, and automated test generation. Guarantees deterministic node IDs and records engine metadata (version, confidence).
- **prompt_ir** – Shared serde-friendly definitions for IR nodes, diagnostics, test cases, and traces.
- **prompt_runtime** – Executes prompts against configured providers. Responsibilities include template evaluation, IR attachment, breakpoint handling, stepping controls, and trace aggregation.
- **prompt_lsp** – Language Server implementation that wires document events to the SLM, publishes diagnostics, serves semantic information, and bridges to debugging capabilities.
- **prompt_dap** – Debug Adapter (or custom LSP request handlers) exposing `launch`, `setBreakpoints`, `continue`, `next`, and `evaluate` semantics tailored for prompts.
- **prompt_config** – Library that merges configuration sources (launch configs, file annotations, workspace files, editor settings) into a `ProviderConfig`.
- **prompt_tests** – CLI utilities and regression suites for IR generation, linting, and runtime behavior.

## Templating format
- File extensions: `*.prompt.rsx` or `*.prompt.rtpl`.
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
- Parse edited documents quickly (temperature 0) and emit JSON that matches the `PromptIR` schema.
- Provide confidence scores, parser version, and warnings to help the UI flag uncertain analyses.
- Offer additional services:
  - `lint` – detect conflicting instructions, unreachable conditions, malformed annotations, or template errors.
  - `suggest_breakpoints` – recommend strategic breakpoint nodes.
  - `generate_tests` – create positive/negative/edge input scenarios for targeted rules.
- Gracefully degrade: when parsing fails, return a best-effort IR with a single top-level section so the editor remains usable.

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
