---
icon: material/help-circle
description: Common questions about PromptDbg — how it compares to LangSmith and Promptfoo, whether it works with local models, what .prompt.rtpl files are, and whether it's production-ready.
---

# Frequently Asked Questions

This page answers the questions people most often ask about PromptDbg. If your question isn't here, check [GitHub Discussions](https://github.com/skelf-research/lmdbg/discussions) or [open one](https://github.com/skelf-research/lmdbg/discussions/new) — it's the fastest way to get an answer and to improve this page.

---

## How is PromptDbg different from LangSmith?

LangSmith is a hosted observability platform — it captures, indexes, and analyses prompt runs *after* they happen. The interaction model is the dashboard: you ship a prompt, then look at the resulting traces in a web UI to diagnose problems.

PromptDbg is a local debugger — the interaction model is the editor. You set breakpoints in your `.prompt.rtpl` file, hit <kbd>F5</kbd>, and step through prompt evaluation the same way you'd step through code. Diagnostics appear inline as you type. The runtime produces a structured `PromptTrace` that includes everything LangSmith would capture, but it's emitted *as part of the debug session*, not after a deployment.

They overlap on the trace shape and the "what fired during this run" question. But PromptDbg is debug-first and LangSmith is observe-first. Most teams that use both put PromptDbg in development and LangSmith (or Helicone, or PromptLayer) in production. See [Compare](compare.md) for a feature-by-feature breakdown.

## How is PromptDbg different from Promptfoo?

Promptfoo is an evaluation framework — give it a set of prompts, a set of inputs, and a set of assertions, and it sweeps the cross-product to find which (prompt, model, input) combinations pass. The interaction model is the test runner: you author an `assertions.yaml`, then run the suite in CI.

PromptDbg is a debugger — interactive, file-at-a-time, single-prompt-focused. The two are genuinely complementary: write your prompt with PromptDbg, then sweep it with Promptfoo. You can even drive `promptdbg analyze --format json` from a Promptfoo assertion to validate structural lint rules as part of an eval run.

## Can I use PromptDbg without an LLM provider?

Yes. Two paths:

- **`promptdbg render <file>`** renders a `.prompt.rtpl` template against a context and prints the result. No API key needed.
- **`promptdbg debug <file> --template-only`** does the same but with full debug stepping over branches, variable accesses, and loop iterations. You can inspect everything *except* the LLM response itself.

This is the recommended way to iterate on substitutions, skill commands, and template logic without spending tokens — especially useful in CI.

## Does PromptDbg work with local models like Ollama?

Yes, first-class. Set:

```bash
export PROMPTDBG_PROVIDER=local
```

PromptDbg defaults to `http://localhost:11434` (the Ollama default) and speaks the OpenAI-compatible chat-completions API that Ollama exposes. The same path works for vLLM, LM Studio, and any other self-hosted gateway that speaks that wire format. Point `endpoint` somewhere else in `promptdbg.toml` and you're done:

```toml
[provider]
kind = "Local"
endpoint = "http://gpu-box.lan:8080/v1"
model = "llama3.1:8b"
```

For the analyzer model (the fast model used for IR generation and lint), you can pick a smaller model to keep the editor loop responsive — `llama3.2:3b` works well.

## Is PromptDbg production-ready?

Yes — 0.1.0 is the stable release. Specifically:

- **Rust public API** is stable across the 0.1.x series. Breaking changes will batch into 0.2 and ship with a migration note.
- **`.prompt.rtpl` and `SKILL.md` formats** are stable across 0.1.x.
- **DAP/LSP wire protocols** are additive within 0.1.x.
- **CI runs** `cargo build`, `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check`, `cargo doc -D warnings`, and `mkdocs build --strict` on every push. The test suite has 151+ tests.

See [Production use](production-use.md) for deployment patterns: CI integration, response caching, telemetry, secret handling, and trace redaction. The [roadmap](contributing/roadmap.md) covers post-0.1 direction.

## Why Rust?

The debugger sits in the hot path between every keystroke (LSP request) and every prompt evaluation (DAP step). Three properties matter:

1. **Startup latency** — the LSP and DAP daemons need to be ready in single-digit milliseconds for the editor experience to feel right. A compiled native binary is the natural fit; a JVM or Python-based daemon would lose that.
2. **Single static binary** — `cargo install promptdbg` ships everything needed. No virtual environment, no Node version manager, no system Python.
3. **Workspace structure** — the same `prompt_runtime` engine powers the CLI, the LSP, the DAP, and external library embedders. Cargo's workspace model is a particularly good fit for that "one engine, many faces" architecture.

The VS Code extension itself is TypeScript (it has to be — `vscode-languageclient` is a Node package). Everything below the protocol boundary is Rust.

## What is a `.prompt.rtpl` file?

A Rust-templated prompt file. It's plain text plus three layers of structure:

1. **`{{ variable }}`** interpolation with dotted-path lookups (`user.profile.name`).
2. **`{% if %}` / `{% else %}` / `{% endif %}`** and **`{% for x in xs %}`** control flow.
3. **`// @rule`, `// @condition`, `// @breakpoint`, `// @provider`** inline annotations that declare structure the editor and runtime can reason about.

```rtpl
// @rule RULE:GREETING category=style
// @provider openai model=gpt-4o

You are a friendly assistant.

{% if user.role == "admin" %}
// @rule RULE:ADMIN_TONE
Address the user with full technical detail.
{% endif %}

// @breakpoint BREAKPOINT:BEFORE_ANSWER
Now answer: {{ user.message }}
```

PromptDbg compiles each `.prompt.rtpl` to a stable `PromptIR`, which is what the language server, DAP, and analyzer all consume. The format is git-friendly (plain text, line-oriented), lints cleanly in CI (`promptdbg analyze --format json`), and diffs the same way code does. See the [Template Syntax guide](guide/templates/index.md) for the full grammar.

## Can I use PromptDbg in CI?

Yes. The relevant commands:

- **`promptdbg analyze <file> --format json`** — compile to IR, run lint, exit non-zero on any error-severity diagnostic. Stdout is a structured JSON report.
- **`promptdbg validate-skill <dir> --format json`** — same but for Claude `SKILL.md` directories with references and scripts.
- **`promptdbg render <file>` / `promptdbg debug --template-only`** — render templates without spending API tokens.
- **`promptdbg test <file>`** — run any generated tests against a rule.

A minimal GitHub Actions snippet:

```yaml
- run: cargo install promptdbg
- run: promptdbg analyze prompts/*.prompt.rtpl --format json
- run: promptdbg validate-skill skills/* --format json
```

Set `[cache] cache_dir` in `promptdbg.toml` to a CI cache path so replay runs (e.g. snapshot tests) spend zero tokens. See [Production use](production-use.md) for the full CI pattern.

## Does PromptDbg support Claude Skills (`SKILL.md`)?

Yes, first-class. PromptDbg parses Claude-style skill files including:

- **Frontmatter validation** — `name`, `description`, `allowed-tools`, `argument-hint`, `disable-model-invocation`, etc.
- **Substitution tracking** — `$ARGUMENTS` and `${CLAUDE_SESSION_ID}` substitution sites are surfaced as IR nodes.
- **`!command` execution** — command-execution sites are validated and can be stepped through (or sandboxed off via `--no-commands`).
- **Reference resolution** — markdown links into `references/`, `scripts/`, and `resources/` subdirectories are checked for broken/orphaned files.
- **Skill phases in the DAP** — Substitution, ReferenceLoading, CommandExecution, PromptBuild, LlmCall surface as discrete stepping points.

Dedicated CLI subcommands: [`analyze-skill`](cli/analyze-skill.md), [`validate-skill`](cli/validate-skill.md), [`run-skill`](cli/run-skill.md), [`debug-skill`](cli/debug-skill.md).

## Does PromptDbg leak prompt content to a third party?

No. PromptDbg runs entirely on your machine. The only external traffic is:

1. The **runtime LLM call** when you `run` or `debug` (full mode) a prompt — that goes to whichever provider you configured (OpenAI, Anthropic, your local Ollama, etc).
2. The **analyzer LLM call** when the language server or `analyze` command compiles a prompt to IR — same provider routing.

Both can be pointed at a local model (Ollama / vLLM / LM Studio) so no prompt content leaves your network at all. PromptDbg itself has no telemetry, no phone-home, no analytics. Trace files stay on disk unless you commit them.

For environments where you don't want the analyzer to ever fire, run `promptdbg render --template-only` — that path uses only the local annotation parser, never the SLM.

## Can I embed PromptDbg's runtime in my own application?

Yes. The workspace is published as a set of standalone crates on crates.io:

```toml
[dependencies]
prompt_runtime = "0.1"
prompt_ir = "0.1"
prompt_config = "0.1"
```

`prompt_runtime::execute(content, &ir, &provider_config, &debug_cfg)` gives you the full pipeline — template render, LLM call, structured trace — as one async function. The [`prompt_runtime` README](https://crates.io/crates/prompt_runtime) has a runnable example.

## Where do I report bugs or ask for help?

- 🐛 **Bug reports** — [open an issue](https://github.com/skelf-research/lmdbg/issues) using the bug-report template.
- 💡 **Feature requests** — issues with the feature-request template, or start a [Discussion](https://github.com/skelf-research/lmdbg/discussions) if you want to scope it first.
- 💬 **Questions** — [GitHub Discussions](https://github.com/skelf-research/lmdbg/discussions).
- 🔒 **Security disclosure** — see [`SECURITY.md`](https://github.com/skelf-research/lmdbg/blob/main/SECURITY.md) for the private channel.
