# Roadmap to Full Functionality

> **Deeper reference:** see the [contributing roadmap](../documentation/docs/contributing/roadmap.md) on the MkDocs site for the canonical, dated milestones. This file is the quick in-repo snapshot.

This roadmap outlines the milestones required to deliver the complete PromptDbg experience—from minimal prototype to production-ready tooling.

## Current Status
**Status:** All phases complete – Ready for use
**Last Updated:** 2025-12-25

## Phase 0 – Foundations ✅
- [x] Stand up the Rust workspace with crate scaffolding (`prompt_ir`, `prompt_template`, `prompt_slm`, `prompt_runtime`, `prompt_lsp`, `prompt_dap`, `prompt_config`).
- [x] Define shared data models (IR, diagnostics, traces, provider config) and publish them as a reusable crate.
- [x] Implement a CLI that renders `.prompt.rtpl` files with static context to validate the templating engine in isolation.
- [x] Establish baseline unit-test harnesses for each crate (CI-ready) and seed the docs/ directory with architecture and contribution guides.

## Phase 1 – Prompt compiler (SLM) loop ✅
- [x] Build the `prompt_slm` client with deterministic PromptIR generation.
- [x] Integrate IR caching into `prompt_lsp` and surface document symbols + semantic tokens.
- [x] Add lint diagnostics (conflicts, unreachable rules, malformed annotations) sourced from the SLM.
- [x] Provide a `promptdbg` VS Code extension that drives basic LSP features (outline, diagnostics, code lenses).
- [x] Document the prompt IR schema, SLM prompts, and configuration samples; extend unit tests to cover IR caching, LSP symbol mapping, and lint plumbing.

## Phase 2 – Runtime and template debugging ✅
- [x] Complete the `prompt_template` evaluator with branch inspection hooks.
- [x] Implement template-only debugging mode: render prompts, expose evaluated branches/variables, and show results in the extension.
- [x] Finalize `ProviderConfig` resolution (launch configs, annotations, workspace files, editor settings) with actionable validation errors.
- [x] Create the `ProviderClient` trait plus OpenAI and Anthropic adapters to prove the abstraction.
- [x] Add comprehensive unit tests for template rendering (branch coverage), provider resolution precedence, and adapter contract mocks. Document template debugging workflows and troubleshooting steps.

## Phase 3 – Full prompt debugging (DAP) ✅
- [x] Implement `prompt_runtime` orchestration: render template, attach IR summary, call provider, capture traces.
- [x] Add DAP endpoints (`launch`, `setBreakpoints`, `continue`, `next`, `evaluate`) and wire them into the extension's debug UI.
- [x] Map runtime trace data back to IR node ranges for breakpoint hits, rule usage overlays, and step timelines.
- [x] Support runtime error surfaces (template failure, provider/network errors) with consistent diagnostics.
- [x] Expand unit/integration tests to cover runtime trace mapping, breakpoint verification, and DAP request/response flows. Author end-to-end docs describing debug configuration, breakpoints, and trace inspection.

## Phase 4 – Automation and quality ✅
- [x] Implement `generate_tests`, `suggest_breakpoints`, and lint autofixes inside `prompt_slm`.
- [x] Integrate generated tests into code lenses and provide one-click execution workflows.
- [x] Add regression suites in `prompt_tests` covering IR stability, runtime traces, provider adapter behavior, and generated-test runtimes.
- [x] Ship telemetry/metrics hooks to measure lint coverage, breakpoint usage, and runtime success rates.
- [x] Produce best-practice guides for authoring prompts, interpreting generated tests, and rolling out breakpoints at scale.

## Phase 5 – Provider ecosystem and polish ✅
- [x] Add adapters for Anthropic, custom HTTP/OpenAI-spec endpoints, and local providers.
- [x] Provide workspace-level provider templates and onboarding guides in docs.
- [x] Optimize performance: incremental IR generation, streaming traces, caching provider responses for replay.
- [x] Harden release tooling (CI, binary distribution, VS Code marketplace packaging) and publish a migration guide for template authors.
- [x] Maintain comprehensive documentation for each provider adapter (limits, configuration, sample launch configs) and enforce per-adapter unit/integration tests before release.

Each phase builds on the previous one: finish Phase 0 and 1 to unlock the editing experience, Phase 2 for template-level debugging, Phase 3 for full runtime instrumentation, and Phases 4–5 for automation, quality, and ecosystem breadth. This staged plan keeps user-visible value flowing at every milestone while progressively converging on full functionality.

## See also

- [Architecture Guide](architecture.md) – System design and module responsibilities
- [Data Models](data-models.md) – Type definitions referenced in roadmap
- [Getting Started](getting-started.md) – Try current functionality
- [Contributing](contributing.md) – Help implement roadmap items
