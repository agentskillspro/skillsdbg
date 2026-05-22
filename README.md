<!-- TODO: drop hero PNG / demo GIF here when assets land. Keep everything below working without it. -->

# PromptDbg

> **The IDE-grade debugger, language server, and static analyzer for LLM prompts.**
> Breakpoints, structured traces, lint, and test generation for `.prompt.rtpl` files and Claude-style `SKILL.md` directories. Works with OpenAI, Anthropic, Ollama, and any OpenAI-compatible endpoint.

[![CI](https://github.com/skelf-research/lmdbg/actions/workflows/ci.yml/badge.svg)](https://github.com/skelf-research/lmdbg/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/promptdbg.svg?logo=rust)](https://crates.io/crates/promptdbg)
[![npm](https://img.shields.io/npm/v/promptdbg.svg?logo=npm)](https://www.npmjs.com/package/promptdbg)
[![docs.rs](https://img.shields.io/docsrs/prompt_ir?logo=docs.rs&label=docs.rs)](https://docs.rs/prompt_ir)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![GitHub Discussions](https://img.shields.io/github/discussions/skelf-research/lmdbg)](https://github.com/skelf-research/lmdbg/discussions)
[![GitHub stars](https://img.shields.io/github/stars/skelf-research/lmdbg?style=social)](https://github.com/skelf-research/lmdbg/stargazers)

**[Quick start ↓](#quick-start) · [Documentation →](https://promptdbg.dev) · [VS Code extension →](editors/vscode/) · [Compare ↓](#promptdbg-vs-alternatives)**

---

## What is PromptDbg?

PromptDbg is a debugger for large-language-model prompts. It treats prompts as programs: you write them in structured `.prompt.rtpl` files (Rust-style templates with inline `@rule`, `@condition`, and `@breakpoint` annotations), the toolchain compiles them to a stable intermediate representation, and you debug them with the same primitives you use for code — breakpoints, stepping, scoped variable inspection, and structured execution traces. A `tower-lsp`-based language server powers in-editor diagnostics, outline trees, and code lenses. A Debug Adapter Protocol server drives the same debugger from VS Code, the CLI, or any DAP-aware editor. PromptDbg is written in Rust, ships as a single static binary, and runs entirely on your machine.

## Why PromptDbg?

- *"My prompts drift silently between runs and I don't know why."*
  PromptDbg compiles each prompt to a stable IR and records exactly which rules fired, which conditions evaluated, and which branches were taken. Behaviour changes show up in a diffable trace, not in production.

- *"I debug prompts by adding `print` statements and re-running."*
  Set breakpoints on rules and conditions like any other debugger. Pause on entry, step through template branches, inspect rendered intermediate state, then resume with the LLM call attached.

- *"Switching providers means rewriting my tooling."*
  One `ProviderClient` trait sits in front of OpenAI, Anthropic, Ollama, vLLM, LM Studio, and any OpenAI-compatible HTTP endpoint. Change a config value, not your prompts.

- *"My prompt engineering doesn't have regression tests."*
  PromptDbg generates targeted positive / negative / edge-case tests per rule, caches LLM responses content-addressed for replay, and exposes lint diagnostics for conflicts, unreachable rules, and malformed annotations.

- *"My prompts have no structure I can review or version."*
  `.prompt.rtpl` files are plain text with explicit annotations. They diff cleanly in git, lint cleanly in CI, and produce stable IR you can snapshot — so prompt review feels like code review.

## See it in action

A prompt file with annotations and template logic:

```rtpl
// hello.prompt.rtpl
// @rule RULE:GREETING category=style
// @provider openai model=gpt-4o-mini

You are a friendly assistant.

{% if user.role == "admin" %}
  // @rule RULE:ADMIN_TONE
  Address the user with full technical detail.
{% else %}
  // @rule RULE:CASUAL_TONE
  Keep responses light and conversational.
{% endif %}

// @breakpoint BREAKPOINT:BEFORE_ANSWER conditionRef=RULE:ADMIN_TONE
Now answer: {{ user.message }}
```

What VS Code shows once the language server attaches:

```
hello.prompt.rtpl                                        ─ PROMPTDBG ──
  ●  1   // @rule RULE:GREETING category=style                ▸ Debug
  ▸  2   // @provider openai model=gpt-4o-mini
     4   You are a friendly assistant.
     6 ⊕ {% if user.role == "admin" %}                       ▸ Run tests
  ●  7      // @rule RULE:ADMIN_TONE
     8      Address the user with full technical detail.
     9 ⊖ {% else %}
    10      // @rule RULE:CASUAL_TONE
    11      Keep responses light and conversational.
    12   {% endif %}
  ◉ 14   // @breakpoint BREAKPOINT:BEFORE_ANSWER             ▶ stopped
    15   Now answer: {{ user.message }}

OUTLINE                              VARIABLES (paused at line 14)
├─ RULE:GREETING            method   user.role     = "admin"
├─ RULE:ADMIN_TONE          method   user.message  = "How do I..."
├─ RULE:CASUAL_TONE         method   _rendered     = "You are a frie…"
└─ BREAKPOINT:BEFORE_ANSWER bool     _rules_used   = [GREETING, ADMIN]
```

A `PromptTrace` snippet showing what fired during the run:

```json
{
  "session_id": "trc-2026-05-22-…",
  "steps": [
    { "kind": "Plan",      "explanation": "Compiling 3 rules, 1 condition" },
    { "kind": "Execution", "explanation": "Branch user.role == 'admin' taken",
      "rules_used": ["RULE:GREETING", "RULE:ADMIN_TONE"],
      "rules_considered": ["RULE:CASUAL_TONE"] },
    { "kind": "Breakpoint", "explanation": "BEFORE_ANSWER hit at line 14",
      "breakpoints_hit": ["BREAKPOINT:BEFORE_ANSWER"] },
    { "kind": "Llm",       "partial_answer": "To configure the…" }
  ]
}
```

## Quick start

### Install

```bash
# Single command — fetches and builds the CLI from crates.io.
cargo install promptdbg

# Or build from source.
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg && cargo build --release
```

The VS Code extension installs from the marketplace once published; until then:

```bash
code --install-extension promptdbg-0.1.0.vsix
```

### Configure a provider

PromptDbg auto-detects providers from environment variables. Set one of these and you're done:

```bash
export OPENAI_API_KEY="sk-..."
# or
export ANTHROPIC_API_KEY="sk-ant-..."
# or for local models (Ollama)
export PROMPTDBG_PROVIDER=local
```

Verify the detected configuration:

```bash
promptdbg config
```

### Debug your first prompt

Create `hello.prompt.rtpl`:

```rtpl
// @rule RULE:GREETING
You are a friendly assistant.

{{ user_input }}
```

Run it:

```bash
promptdbg debug hello.prompt.rtpl --context '{"user_input": "Hi!"}'
```

Or open it in VS Code and press <kbd>F5</kbd>.

That's it — no config file required for the happy path. The [Getting Started guide](https://promptdbg.dev/getting-started/) covers the full walkthrough.

## Features at a glance

| Surface | Capability |
|---|---|
| **Editing** | Outline tree from compiled IR (rules → methods, conditions → events, breakpoints → bool) |
| | Semantic tokens for `.prompt.rtpl` syntax, annotations, and template directives |
| | Code lenses: *Debug prompt*, *Run tests*, *Toggle breakpoint* |
| | Real-time diagnostics: conflicts, unreachable rules, malformed annotations, template parse errors |
| | Document symbols + go-to-definition across rule references |
| **Debugging** | Breakpoints on rules, conditions, and template lines |
| | Step-debug template branches and loop iterations |
| | Scoped variables view (`context`, trace state, skill phase, command output, references) |
| | Conditional breakpoints with dot-path variable lookup (`user.role == "admin"`) |
| | Template-only mode renders without making an LLM call |
| **Analysis** | SLM-powered IR generation (use a fast model like GPT-4o-mini or Claude Haiku) |
| | Lint catalogue: conflicts, unreachable, malformed, style, safety |
| | Auto-generated test cases per rule (positive / negative / edge) |
| | Suggested breakpoint locations |
| | One-click lint autofixes |
| **Providers** | OpenAI (default + custom models) |
| | Anthropic (Claude family) |
| | Any OpenAI-compatible HTTP endpoint (vLLM, LM Studio, custom gateways) |
| | Local models via Ollama (`localhost:11434` by default) |
| **Output** | Structured `PromptTrace` JSON for every run |
| | Content-addressed response cache for deterministic replay |
| | Telemetry hooks: lint coverage, breakpoint hit rate, provider success/latency |

## How it works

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

1. **Template evaluation** — `prompt_template` renders the `.prompt.rtpl` file against your context, recording every branch taken, variable accessed, and loop iteration.
2. **IR generation** — `prompt_slm` calls a small fast model (or local annotation parser, in the LSP fast path) to compile rules, conditions, and breakpoints into a stable `PromptIR`.
3. **Runtime execution** — `prompt_runtime` orchestrates the LLM call, instruments breakpoints against the rendered prompt, and produces a `PromptTrace`. The DAP server streams this to the editor; the CLI prints it.

## PromptDbg vs alternatives

The prompt-engineering ecosystem clusters around three jobs: **debug** (what is this prompt doing right now?), **observe** (how is this prompt behaving in production?), and **evaluate** (how does this prompt perform across a test set?). PromptDbg is the debug-first option.

| | **PromptDbg** | LangSmith | Promptfoo | PromptLayer | Helicone |
|---|---|---|---|---|---|
| **Primary job** | Debug | Observe | Evaluate | Observe | Observe |
| Breakpoints & step-debug | ✅ | — | — | — | — |
| Stable IR / structured traces | ✅ | partial | — | — | — |
| LSP / in-editor diagnostics | ✅ | — | — | — | — |
| Static lint & autofix | ✅ | — | — | — | — |
| Test generation (per-rule) | ✅ | — | ✅ | — | — |
| Self-hostable | ✅ | partial (cloud-first) | ✅ | partial | ✅ |
| Local-model support | ✅ | ✅ | ✅ | ✅ | ✅ |
| Claude Skills (`SKILL.md`) | ✅ | — | — | — | — |
| License | MIT | proprietary | MIT | proprietary | Apache 2.0 |
| Stack | Rust + TypeScript | Python / TS | TypeScript | Python | TS / Node |

**Pick PromptDbg if** you want IDE-grade tooling for authoring and debugging prompts before they ship. **Pair PromptDbg with** an observability tool (LangSmith / PromptLayer / Helicone) once those prompts are in production — they complement rather than replace each other. Use Promptfoo when your job is sweep-based evaluation across many models and inputs.

## CLI

```bash
promptdbg run <file>             # Run a prompt file with an LLM
promptdbg debug <file>           # Debug a prompt with breakpoints
promptdbg analyze <file>         # Compile to IR and lint
promptdbg render <file>          # Render template only (no LLM)
promptdbg test <file>            # Generate test cases for rules
promptdbg breakpoints <file>     # Suggest breakpoint locations
promptdbg fix <file>             # Preview/apply lint autofixes
promptdbg config                 # Show detected provider configuration
promptdbg lsp                    # Start the Language Server
promptdbg dap                    # Start the Debug Adapter
promptdbg analyze-skill <file>   # Analyze a SKILL.md file
promptdbg validate-skill <dir>   # Validate a skill directory (refs + scripts)
promptdbg run-skill <path>       # Execute a skill end-to-end
promptdbg debug-skill <path>     # Step through a skill with phase tracing
```

Add `--format json` to any command for machine-readable output. Full reference: [docs/cli/](https://promptdbg.dev/cli/).

## Supported providers

| Provider | Auto-detected from | Default model | Streaming | Notes |
|---|---|---|---|---|
| **OpenAI** | `OPENAI_API_KEY` | `gpt-4o` | ✅ | Use `gpt-4o-mini` for the analyzer model for speed. |
| **Anthropic** | `ANTHROPIC_API_KEY` | `claude-sonnet-4-20250514` | ✅ | Claude Haiku recommended for the analyzer model. |
| **Ollama (local)** | `PROMPTDBG_PROVIDER=local` | `llama3.1:8b` | ✅ | Defaults to `http://localhost:11434`. |
| **vLLM / LM Studio** | `PROMPTDBG_PROVIDER=custom` + `endpoint` | — | ✅ | OpenAI-compatible chat completions API. |
| **Custom HTTP** | `promptdbg.toml` with `kind = "CustomHttp"` | — | ✅ | Anything that speaks the OpenAI chat completions wire format. |

Provider configuration sources are merged with this precedence (highest first): debug launch config → per-file annotations (`// @provider openai model=gpt-4`) → workspace `promptdbg.toml` → editor settings → environment variables.

## Project layout

```
crates/
  prompt_ir/         # Shared IR structs and serde helpers
  prompt_template/   # Rust-style templating parser and evaluator
  prompt_slm/        # LLM-powered analysis (IR generation, linting, tests)
  prompt_runtime/    # LLM execution, trace instrumentation, caching, telemetry
  prompt_lsp/        # Language server (tower-lsp)
  prompt_dap/        # Debug Adapter Protocol implementation
  prompt_config/     # Provider and workspace configuration handling
  prompt_tests/      # Integration and regression tests (internal)
  promptdbg/         # CLI binary
editors/vscode/      # VS Code extension (TypeScript)
documentation/       # MkDocs site (promptdbg.dev)
docs/                # In-repo quick-reference docs
templates/           # Sample prompts and configs
examples/            # Runnable example prompts
.github/workflows/   # CI and release pipelines
```

## FAQ

### How is PromptDbg different from LangSmith?
LangSmith is a hosted observability platform — it captures and analyses prompt runs *after* they happen. PromptDbg is a local debugger — it lets you step through a prompt *before* it ships. They overlap on traces (both emit them), but PromptDbg is editor-first and LangSmith is dashboard-first. Most teams use both: PromptDbg in development, LangSmith in production.

### Can I use PromptDbg without an LLM provider?
Yes. Run `promptdbg render <file>` or `promptdbg debug <file> --template-only` to render the template with your context and inspect branches, variable lookups, and loop iterations — no API key required. This is also the recommended way to iterate on substitutions and skill commands without spending tokens.

### Does PromptDbg work with local models like Ollama?
Yes. Set `PROMPTDBG_PROVIDER=local` (or add `kind = "Local"` to `promptdbg.toml`). PromptDbg targets `http://localhost:11434` by default and speaks the OpenAI-compatible API that Ollama exposes. The same path works for vLLM, LM Studio, and custom self-hosted gateways.

### Is PromptDbg production-ready?
Yes — 0.1.0 is the stable release. The Rust public API, the `.prompt.rtpl` and `SKILL.md` formats, and the DAP/LSP wire protocols are stable across the 0.1.x series. CI runs `cargo build`, `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, and `cargo doc -D warnings` on every push. See the [roadmap](docs/roadmap.md) for the post-0.1 direction.

### Why Rust?
The debugger sits in the hot path between every keystroke and the LLM call. Rust gives us startup latency in single-digit milliseconds, a single static binary per platform, and a workspace structure that lets the same crates power the LSP, the DAP, the CLI, and library embedders. The VS Code extension is TypeScript; everything below the protocol boundary is Rust.

### What is a `.prompt.rtpl` file?
A Rust-templated prompt file: plain text plus `{{ variable }}` interpolation, `{% if %}` / `{% for %}` control flow, and `// @rule` / `// @condition` / `// @breakpoint` annotations. PromptDbg compiles each `.prompt.rtpl` to a stable IR so the editor and runtime can reason about its structure. See the [Template Syntax guide](https://promptdbg.dev/guide/templates/).

### Can I use PromptDbg in CI?
Yes. `promptdbg analyze <file> --format json` exits non-zero on error-severity diagnostics and emits a machine-readable report. `promptdbg validate-skill <dir>` does the same for skill directories. Cache provider responses by pointing `[cache] cache_dir` at a CI cache path so replay runs are free.

### Does PromptDbg support Claude Skills (`SKILL.md`)?
Yes. PromptDbg parses Claude-style `SKILL.md` frontmatter, validates `allowed-tools` and `argument-hint` declarations, tracks `$ARGUMENTS` / `${CLAUDE_SESSION_ID}` substitutions and `!command` execution sites, and ships dedicated CLI subcommands: `analyze-skill`, `validate-skill`, `run-skill`, `debug-skill`. The DAP debugger surfaces skill phases (substitution, reference loading, command execution, prompt build, LLM call) as discrete steps.

## Roadmap snapshot

PromptDbg 0.1.0 is the stable, production-ready release. Coming next:

- VS Code Marketplace + Open VSX listings, JetBrains plugin via the existing LSP.
- Streaming traces over DAP and an embedded web playground at `promptdbg.dev/play`.
- Additional provider adapters: Gemini, Mistral, Cohere, AWS Bedrock.
- Semantic IR diffing for cross-run regression detection.

Full milestones: [docs/roadmap.md](docs/roadmap.md) (in-repo) · [promptdbg.dev/roadmap](https://promptdbg.dev/contributing/roadmap/) (canonical).

## Community

- 💬 [GitHub Discussions](https://github.com/skelf-research/lmdbg/discussions) — questions, ideas, show-and-tell.
- 🐛 [Issues](https://github.com/skelf-research/lmdbg/issues) — bug reports and feature requests (use the templates).
- 📓 [Contributing guide](CONTRIBUTING.md) — local setup, code style, PR process.
- 📜 [Code of Conduct](CODE_OF_CONDUCT.md) — Contributor Covenant 2.1.
- 🔒 [Security policy](SECURITY.md) — private disclosure of vulnerabilities.
- 📰 [Changelog](CHANGELOG.md) — release history, Keep-a-Changelog format.

## License

[MIT](LICENSE) © PromptDbg Contributors.

---

<sub>
<b>Topics:</b> LLM prompt debugger · prompt engineering tools · prompt versioning · LSP for prompts · DAP for prompts · structured prompts · prompt regression testing · prompt linting · OpenAI debugger · Anthropic debugger · Ollama debugger · Claude Skills debugger · VS Code prompt extension · Rust LLM tooling · self-hostable prompt IDE
</sub>
