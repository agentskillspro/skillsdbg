---
icon: material/road-variant
---

# Roadmap

This page tracks the development phases of PromptDbg and outlines future directions.

---

## Current Status

!!! success "v0.1.0 -- All phases complete"

    All five development phases have been completed. PromptDbg is ready for use with full template editing, debugging, analysis, and multi-provider support.

**Last Updated:** 2025-12-25

---

## Development Phases

### Phase 0 -- Foundations :white_check_mark:

Workspace scaffolding, shared types, and basic CLI.

- [x] Stand up the Rust workspace with crate scaffolding (`prompt_ir`, `prompt_template`, `prompt_slm`, `prompt_runtime`, `prompt_lsp`, `prompt_dap`, `prompt_config`)
- [x] Define shared data models (IR, diagnostics, traces, provider config) and publish as a reusable crate
- [x] Implement a CLI that renders `.prompt.rtpl` files with static context
- [x] Establish baseline unit-test harnesses for each crate (CI-ready)
- [x] Seed the documentation directory with architecture and contribution guides

---

### Phase 1 -- Prompt Compiler (SLM) Loop :white_check_mark:

SLM-powered IR generation and basic LSP features.

- [x] Build the `prompt_slm` client with deterministic PromptIR generation
- [x] Integrate IR caching into `prompt_lsp` and surface document symbols + semantic tokens
- [x] Add lint diagnostics (conflicts, unreachable rules, malformed annotations) sourced from the SLM
- [x] Provide a VS Code extension that drives basic LSP features (outline, diagnostics, code lenses)
- [x] Document the prompt IR schema, SLM prompts, and configuration samples
- [x] Extend unit tests to cover IR caching, LSP symbol mapping, and lint plumbing

---

### Phase 2 -- Runtime and Template Debugging :white_check_mark:

Template evaluation, debugging hooks, and provider abstraction.

- [x] Complete the `prompt_template` evaluator with branch inspection hooks
- [x] Implement template-only debugging mode: render prompts, expose evaluated branches/variables
- [x] Finalize `ProviderConfig` resolution (launch configs, annotations, workspace files, editor settings)
- [x] Create the `ProviderClient` trait plus OpenAI and Anthropic adapters
- [x] Add comprehensive unit tests for template rendering and provider resolution
- [x] Document template debugging workflows and troubleshooting steps

---

### Phase 3 -- Full Prompt Debugging (DAP) :white_check_mark:

Complete Debug Adapter Protocol support with trace mapping.

- [x] Implement `prompt_runtime` orchestration: render template, attach IR summary, call provider, capture traces
- [x] Add DAP endpoints (`launch`, `setBreakpoints`, `continue`, `next`, `evaluate`)
- [x] Wire DAP into the VS Code extension's debug UI
- [x] Map runtime trace data back to IR node ranges for breakpoint hits and rule usage overlays
- [x] Support runtime error surfaces (template failure, provider/network errors)
- [x] Expand integration tests to cover runtime trace mapping, breakpoint verification, and DAP flows
- [x] Author end-to-end documentation for debug configuration, breakpoints, and trace inspection

---

### Phase 4 -- Automation and Quality :white_check_mark:

Test generation, breakpoint suggestions, and telemetry.

- [x] Implement `generate_tests`, `suggest_breakpoints`, and lint autofixes in `prompt_slm`
- [x] Integrate generated tests into code lenses with one-click execution
- [x] Add regression suites covering IR stability, runtime traces, and provider adapter behavior
- [x] Ship telemetry/metrics hooks for lint coverage, breakpoint usage, and runtime success rates
- [x] Produce best-practice guides for authoring prompts and interpreting generated tests

---

### Phase 5 -- Provider Ecosystem and Polish :white_check_mark:

Multi-provider support, performance optimization, and release tooling.

- [x] Add adapters for Anthropic, custom HTTP/OpenAI-spec endpoints, and local providers
- [x] Provide workspace-level provider templates and onboarding guides
- [x] Optimize performance: incremental IR generation, streaming traces, response caching for replay
- [x] Harden release tooling (CI, binary distribution, VS Code marketplace packaging)
- [x] Publish migration guide for template authors
- [x] Maintain comprehensive documentation for each provider adapter
- [x] Enforce per-adapter unit/integration tests before release

---

## Phase Summary

| Phase | Focus | Status |
|-------|-------|--------|
| Phase 0 | Foundations | :white_check_mark: Complete |
| Phase 1 | SLM Compiler Loop | :white_check_mark: Complete |
| Phase 2 | Template Debugging | :white_check_mark: Complete |
| Phase 3 | DAP Debugging | :white_check_mark: Complete |
| Phase 4 | Automation & Quality | :white_check_mark: Complete |
| Phase 5 | Provider Ecosystem | :white_check_mark: Complete |

---

## Future Directions

!!! note "Post-v0.1.0 planning"

    The following areas are under consideration for future development. These are not committed roadmap items -- community feedback and contributor interest will shape priorities.

### Potential Focus Areas

| Area | Description |
|------|-------------|
| **Multi-turn conversations** | Debug and trace multi-turn chat sessions with conversation history |
| **Prompt versioning** | Track prompt changes over time with diff and regression detection |
| **Team collaboration** | Shared prompt libraries, review workflows, and access control |
| **Additional editors** | Neovim, JetBrains, and Emacs plugin support |
| **Cloud-hosted analysis** | Optional hosted SLM service for teams without local GPU resources |
| **Prompt observability** | Production monitoring integration for deployed prompts |
| **A/B testing framework** | Built-in support for comparing prompt variants |

### How to Influence the Roadmap

- **Vote on issues** -- Use thumbs-up reactions on GitHub issues to signal interest
- **Open discussions** -- Start a [GitHub Discussion](https://github.com/skelf-research/lmdbg/discussions) for new feature ideas
- **Contribute** -- The best way to ensure a feature ships is to submit a PR

---

## See Also

- [Architecture Overview](../architecture/overview.md) -- System design and module responsibilities
- [Getting Started](../getting-started/index.md) -- Try the current functionality
- [Contributing Overview](index.md) -- How to get involved
