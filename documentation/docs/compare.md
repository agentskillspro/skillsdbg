---
icon: material/compare-horizontal
description: Where PromptDbg fits relative to LangSmith, Promptfoo, PromptLayer, and Helicone. A feature-by-feature comparison and guidance on when to pair them.
---

# PromptDbg vs alternatives

The prompt-engineering ecosystem clusters around three jobs:

| Job | Question it answers | Interaction model |
|---|---|---|
| **Debug** | *What is this prompt doing right now, and why?* | Editor with breakpoints. |
| **Observe** | *How is this prompt behaving in production?* | Dashboard with trace search. |
| **Evaluate** | *How does this prompt perform across many inputs?* | Test runner with assertions. |

**PromptDbg is the debug-first option.** The others are observe-first or evaluate-first. They're complementary, not competitors — most production teams end up running at least two of them.

---

## Feature comparison

| | **PromptDbg** | LangSmith | Promptfoo | PromptLayer | Helicone |
|---|---|---|---|---|---|
| **Primary job** | Debug | Observe | Evaluate | Observe | Observe |
| Breakpoints & step-debug | ✅ | — | — | — | — |
| Stable IR / structured traces | ✅ | partial | — | — | — |
| LSP / in-editor diagnostics | ✅ | — | — | — | — |
| Static lint & autofix | ✅ | — | — | — | — |
| Test generation (per-rule) | ✅ | — | ✅ | — | — |
| Sweep-style evaluation | — | partial | ✅ | — | — |
| Production trace search | — | ✅ | — | ✅ | ✅ |
| Self-hostable | ✅ | partial (cloud-first) | ✅ | partial | ✅ |
| Local-model support | ✅ | ✅ | ✅ | ✅ | ✅ |
| Claude Skills (`SKILL.md`) | ✅ | — | — | — | — |
| License | MIT | proprietary | MIT | proprietary | Apache 2.0 |
| Stack | Rust + TypeScript | Python / TS | TypeScript | Python | TS / Node |

Verified against each tool's public documentation as of 2026-05. Treat any specific row as a starting point — features ship in all of these projects.

---

## When to pick which

### Pick PromptDbg when…
- You want IDE-grade tooling to author and debug prompts *before* they ship.
- You need to step through prompt evaluation interactively (breakpoints, scoped variables, branch inspection).
- You want static lint and structural diagnostics on prompts in CI.
- You're building with Claude Skills (`SKILL.md`) and want to debug skill phases (substitution → reference load → command exec → prompt build → LLM call).
- You're running prompts against a mix of OpenAI, Anthropic, and local models and don't want vendor lock-in.

### Pair PromptDbg with LangSmith, PromptLayer, or Helicone when…
- You're running prompts in production and need ongoing observability.
- You want search across thousands of historical runs.
- You need per-customer trace filtering, redaction policies, or compliance reporting.
- A team beyond engineering (PMs, support, customers) needs read access to traces.

### Pair PromptDbg with Promptfoo when…
- You need cross-model sweeps: "how does this prompt perform on `gpt-4o` vs `gpt-4o-mini` vs `claude-haiku`?"
- You want assertion-based testing across input matrices.
- You're running prompt regression suites in CI as part of a release gate.

You can call `promptdbg analyze --format json` from a Promptfoo assertion to validate structural lint rules as part of an eval run.

---

## What PromptDbg doesn't try to be

- **A hosted dashboard.** PromptDbg is a local binary — there's no `promptdbg.cloud` to log into. If you want trace search across millions of production runs, pair it with an observability tool.
- **A prompt marketplace.** PromptDbg is concerned with the development loop, not prompt discovery or sharing.
- **A model gateway.** PromptDbg talks to providers directly. If you need request routing, rate limiting, or per-tenant quota, run a gateway (LiteLLM, OpenRouter, Helicone proxy) and point PromptDbg at it via `CustomHttp`.
- **A chat UI.** PromptDbg is for engineers debugging prompts in their editor, not end users chatting with the model.

The combinations work because each tool stays in its lane.

---

## See also

- [FAQ](faq.md) — how PromptDbg differs from each tool, with longer-form context.
- [Getting Started](getting-started/index.md) — try PromptDbg in under 5 minutes.
- [Production Use](production-use.md) — running PromptDbg alongside an observability tool in real workflows.
