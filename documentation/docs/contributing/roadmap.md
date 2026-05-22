---
icon: material/road-variant
description: PromptDbg 0.1.0 is the stable, production-ready release. This page tracks compatibility guarantees, post-0.1 priorities, and the completed milestone history.
---

# Roadmap

!!! success "0.1.0 — Stable / production-ready"

    The full feature set described in the [README](https://github.com/skelf-research/lmdbg) ships in PromptDbg 0.1.x. The public Rust API, `.prompt.rtpl` and `SKILL.md` formats, and LSP/DAP wire protocols are all stable across the 0.1.x series. Breaking changes will batch into a 0.2 bump and be called out in [CHANGELOG.md](../changelog.md).

**Status as of 2026-05:** 0.1.0 stable. CI green on `cargo build`, `cargo test` (151+), `cargo clippy -D warnings`, `cargo fmt --check`, `cargo doc -D warnings`, and `mkdocs build --strict`.

---

## What's stable today (0.1.x)

- **Template engine** — `{{ }}` interpolation, `{% if %}` / `{% else %}` / `{% for %}` control flow, `// @rule` / `// @condition` / `// @breakpoint` / `// @provider` annotations, branch + variable tracing.
- **Language Server** — outline tree, semantic tokens, code lenses, diagnostics, document symbols for `.prompt.rtpl` and `SKILL.md`.
- **Debug Adapter** — gutter breakpoints, step-debug, conditional breakpoints, scoped variables, skill-phase stepping.
- **Runtime + providers** — OpenAI, Anthropic, Ollama, vLLM, LM Studio, custom OpenAI-compatible HTTP. Content-addressed response caching. Telemetry hooks.
- **Skills** — Claude `SKILL.md` parsing, validation, substitution, command execution, full DAP debugging.

## Compatibility guarantees

- **Public Rust API** — stable across 0.1.x. Breaking changes bump to 0.2 and ship with a migration note.
- **`.prompt.rtpl` format** — stable across 0.1.x. New annotation kinds may be added; existing ones won't change semantics.
- **`SKILL.md` format** — tracks the Claude Skills spec; stable across 0.1.x.
- **LSP and DAP wire protocols** — additive within 0.1.x. New methods may appear; existing requests/responses keep their schema.
- **CLI flags** — stable. New subcommands may be added; existing flags stay backwards-compatible.

## Next up (post-0.1)

| Area | What | Why |
|---|---|---|
| **Distribution** | VS Code Marketplace + Open VSX listings | One-click install for editor users. |
| **Editor reach** | JetBrains plugin via the existing LSP | Same engine, IntelliJ-family editors. |
| **DAP** | Streaming traces (server-sent events) | Live trace timeline instead of post-run dump. |
| **Providers** | Gemini, Mistral, Cohere, AWS Bedrock adapters | Cover the remaining frontier-model APIs. |
| **Analysis** | Semantic IR diffing for regression detection | Detect prompt behaviour changes across runs. |
| **Privacy** | Trace PII redaction policies | Safe to commit traces / share for debugging. |
| **Onboarding** | Web playground at `promptdbg.dev/play` | Try without install. |
| **Embedding** | First-class SDK for embedding the runtime | Use PromptDbg as a library in app code. |

These items aren't all promises — they're the directions where contributor interest and user requests are clustering. Priority will shift with community feedback.

## How to influence the roadmap

- 👍 **Vote on issues** — thumbs-up reactions on [GitHub issues](https://github.com/skelf-research/lmdbg/issues) signal interest.
- 💬 **Start a discussion** — [GitHub Discussions](https://github.com/skelf-research/lmdbg/discussions) is the right place for new feature ideas before they're issues.
- 🚀 **Submit a PR** — the fastest way to ship a roadmap item is to write it.

---

## Completed milestones

The five development phases that brought 0.1.0 to stable. Preserved for historical context and so links into past discussion still resolve.

### Phase 0 — Foundations :white_check_mark:

Workspace scaffolding, shared types, and basic CLI.

- [x] Stand up the Rust workspace with crate scaffolding (`prompt_ir`, `prompt_template`, `prompt_slm`, `prompt_runtime`, `prompt_lsp`, `prompt_dap`, `prompt_config`)
- [x] Define shared data models (IR, diagnostics, traces, provider config) and publish as a reusable crate
- [x] Implement a CLI that renders `.prompt.rtpl` files with static context
- [x] Establish baseline unit-test harnesses for each crate (CI-ready)
- [x] Seed the documentation directory with architecture and contribution guides

### Phase 1 — Prompt Compiler (SLM) Loop :white_check_mark:

SLM-powered IR generation and basic LSP features.

- [x] Build the `prompt_slm` client with deterministic PromptIR generation
- [x] Integrate IR caching into `prompt_lsp` and surface document symbols + semantic tokens
- [x] Add lint diagnostics (conflicts, unreachable rules, malformed annotations) sourced from the SLM
- [x] Provide a VS Code extension that drives basic LSP features (outline, diagnostics, code lenses)
- [x] Document the prompt IR schema, SLM prompts, and configuration samples
- [x] Extend unit tests to cover IR caching, LSP symbol mapping, and lint plumbing

### Phase 2 — Runtime and Template Debugging :white_check_mark:

Template evaluation, debugging hooks, and provider abstraction.

- [x] Complete the `prompt_template` evaluator with branch inspection hooks
- [x] Implement template-only debugging mode: render prompts, expose evaluated branches/variables
- [x] Finalize `ProviderConfig` resolution (launch configs, annotations, workspace files, editor settings)
- [x] Create the `ProviderClient` trait plus OpenAI and Anthropic adapters
- [x] Add comprehensive unit tests for template rendering and provider resolution
- [x] Document template debugging workflows and troubleshooting steps

### Phase 3 — Full Prompt Debugging (DAP) :white_check_mark:

Complete Debug Adapter Protocol support with trace mapping.

- [x] Implement `prompt_runtime` orchestration: render template, attach IR summary, call provider, capture traces
- [x] Add DAP endpoints (`launch`, `setBreakpoints`, `continue`, `next`, `evaluate`)
- [x] Wire DAP into the VS Code extension's debug UI
- [x] Map runtime trace data back to IR node ranges for breakpoint hits and rule usage overlays
- [x] Support runtime error surfaces (template failure, provider/network errors)
- [x] Expand integration tests to cover runtime trace mapping, breakpoint verification, and DAP flows
- [x] Author end-to-end documentation for debug configuration, breakpoints, and trace inspection

### Phase 4 — Automation and Quality :white_check_mark:

Test generation, breakpoint suggestions, and telemetry.

- [x] Implement `generate_tests`, `suggest_breakpoints`, and lint autofixes in `prompt_slm`
- [x] Integrate generated tests into code lenses with one-click execution
- [x] Add regression suites covering IR stability, runtime traces, and provider adapter behavior
- [x] Ship telemetry/metrics hooks for lint coverage, breakpoint usage, and runtime success rates
- [x] Produce best-practice guides for authoring prompts and interpreting generated tests

### Phase 5 — Provider Ecosystem and Polish :white_check_mark:

Multi-provider support, performance optimization, and release tooling.

- [x] Add adapters for Anthropic, custom HTTP/OpenAI-spec endpoints, and local providers
- [x] Provide workspace-level provider templates and onboarding guides
- [x] Optimize performance: incremental IR generation, streaming traces, response caching for replay
- [x] Harden release tooling (CI, binary distribution, VS Code marketplace packaging)
- [x] Publish migration guide for template authors
- [x] Maintain comprehensive documentation for each provider adapter
- [x] Enforce per-adapter unit/integration tests before release

---

## See also

- [Architecture overview](../architecture/overview.md) — system design and module responsibilities.
- [Changelog](../changelog.md) — release history in Keep a Changelog format.
- [Getting started](../getting-started/index.md) — try the current functionality.
- [Contributing overview](index.md) — how to get involved.
