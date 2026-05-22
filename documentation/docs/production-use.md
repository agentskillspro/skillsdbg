---
icon: material/shield-check
description: How to run PromptDbg in production workflows — CI integration, response caching, telemetry, secret handling, trace redaction, and stability guarantees.
---

# Production use

PromptDbg 0.1.0 is stable and meant to be embedded in production engineering workflows. This page collects the patterns for running it alongside everything else: CI, caching, telemetry, secret handling, and trace privacy.

---

## Stability guarantees

The full guarantees live in the [roadmap](contributing/roadmap.md). The short version:

- **Rust public API** stable across 0.1.x; breaking changes batch to 0.2 with a migration note.
- **`.prompt.rtpl` and `SKILL.md` formats** stable across 0.1.x.
- **LSP / DAP wire protocols** additive within 0.1.x.
- **CLI flags** stable; new subcommands may appear.

Pin to a `~0.1` range in `Cargo.toml` (or commit the `Cargo.lock` if you're shipping the binary directly) and you'll get bug fixes without surprise rewrites.

---

## CI integration

The two CI-friendly commands are `analyze` (for `.prompt.rtpl`) and `validate-skill` (for skill directories). Both exit non-zero on any error-severity diagnostic and accept `--format json` for machine-readable output.

### GitHub Actions

```yaml
# .github/workflows/prompts.yml
name: Prompt CI

on:
  pull_request:
    paths:
      - 'prompts/**'
      - 'skills/**'

jobs:
  lint-prompts:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/cache@v4
        with:
          path: |
            ~/.cargo/bin/promptdbg
            .promptdbg-cache
          key: promptdbg-${{ runner.os }}-v0.1
      - run: cargo install promptdbg --version "~0.1" --locked
      - run: promptdbg analyze prompts/*.prompt.rtpl --format json
      - run: promptdbg validate-skill skills/* --format json
        env:
          # Used by the SLM analyzer only — pick a fast model.
          OPENAI_API_KEY: ${{ secrets.OPENAI_API_KEY }}
          PROMPTDBG_ANALYSIS_MODEL: gpt-4o-mini
```

### What to gate on

| Diagnostic severity | Block PRs? | Why |
|---|---|---|
| `Error` | Yes | Conflicting rules, unreachable code, malformed annotations. Code can't run safely. |
| `Warning` | Optional | Style and safety hints. Useful early but noisy in established repos. |
| `Info` / `Hint` | No | Suggestions. Surface in editor only. |

Tune severity via the lint rules catalogue (see [`guide/analysis/lint-rules.md`](guide/analysis/lint-rules.md)).

---

## Response caching for replay

PromptDbg's content-addressed cache turns repeat runs into free, deterministic replays. Two reasons to use it:

1. **CI snapshot tests** — once you've captured a prompt's response, subsequent CI runs hit the cache instead of the provider.
2. **Local replay during debugging** — re-enter the same debug session without burning tokens.

Configure it in `promptdbg.toml`:

```toml
[cache]
cache_dir = ".promptdbg-cache"   # commit to git or persist via CI cache
ttl_seconds = 86400              # 24h — long enough for a PR's lifetime
max_ir_entries = 500
max_response_entries = 2000
```

The cache key is the SHA-style hash of `(rendered_prompt, provider_kind, model)`. Any change to the rendered prompt — a different context variable, a tweaked rule, a different template branch — produces a new key.

To bypass the cache for a specific run:

```bash
promptdbg run my.prompt.rtpl --no-cache
```

---

## Telemetry & metrics

`prompt_runtime` ships a `MetricsCollector` that records:

- Lint coverage (diagnostic counts by code and severity).
- Template metrics (render time, branches taken, variables resolved).
- Provider metrics (request count, success rate, p50/p95/p99 latency, token usage per model).
- Breakpoint metrics (set / hit / verified counts).

By default, metrics are kept in-process and exposed via `MetricsCollector::summary()`. For production observability, write a thin exporter that polls the summary on a tick and pushes to your backend (StatsD, Prometheus, OpenTelemetry — `prompt_runtime` is intentionally export-agnostic so you don't take an OTel dependency you didn't ask for).

```rust
use prompt_runtime::telemetry::global_metrics;

let snapshot = global_metrics().summary();
println!("p99 provider latency: {} ms", snapshot.provider.p99_ms);
```

PromptDbg itself emits zero telemetry to any external service.

---

## Secrets and provider credentials

Provider API keys are resolved at runtime from environment variables — `prompt_config::resolve_api_key` reads the name configured in `promptdbg.toml`:

```toml
[provider]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
```

Concrete recommendations:

- **Never commit `promptdbg.toml` with inline API keys.** The `api_key_env` indirection exists exactly to prevent this.
- **In CI, inject via secret variables** (`secrets.OPENAI_API_KEY` in GitHub Actions, equivalent elsewhere).
- **For shared dev machines**, use a per-user credential helper (`direnv`, `op run`, `gopass`) rather than persisting keys in `~/.zshrc`.
- **For team-managed configs**, use templated TOML: commit `promptdbg.toml.example` with the structure, generate the real file from a secret store at boot.

For local model setups, no API key is needed at all — point at Ollama / LM Studio / vLLM and skip the credential plumbing.

---

## Trace privacy and redaction

A `PromptTrace` includes the rendered prompt, the LLM response, and the values of variables that were accessed. That's exactly what you need for debugging — and exactly what you don't want to commit to a public repo or paste into a public issue.

Practical guidelines:

- **Treat trace JSON as sensitive by default.** Add `*.trace.json` to `.gitignore`.
- **Use `--format trace` only locally.** It's the most detailed format.
- **Pass `--no-context` to `promptdbg run` when reproducing in shared chats** — the trace still includes everything the rendered prompt produced, but variable values won't leak.
- **For long-running production telemetry**, run a filter step before storage. The `prompt_ir::PromptTrace` and `TraceStep` structs are serde-friendly; redact `partial_answer` or specific `variable_accesses` before persisting.

PII redaction policies are a [post-0.1 roadmap item](contributing/roadmap.md#next-up-post-01). Until then, redact at the boundary.

---

## Embedding in your own application

PromptDbg's runtime is a library — `prompt_runtime` plus `prompt_ir`, `prompt_config`, and optionally `prompt_slm` and `prompt_template`. The full pipeline:

```rust
use prompt_config::auto_detect_provider;
use prompt_runtime::{execute, DebugConfig};
use serde_json::json;

let provider = auto_detect_provider()?;
let debug_cfg = DebugConfig {
    context: json!({ "topic": "rust" }),
    breakpoints: vec![],
    template_only: false,
    stop_on_entry: false,
};

let trace = execute(content, &ir, &provider, &debug_cfg).await?;
```

See the [`prompt_runtime` README](https://crates.io/crates/prompt_runtime) for a fuller example and the [Architecture overview](architecture/overview.md) for how the crates fit together.

---

## Operational checklist

Before shipping a PromptDbg-driven workflow to your team, walk this list:

- [ ] CI gate: `promptdbg analyze --format json` on every PR that touches prompts.
- [ ] CI gate: `promptdbg validate-skill --format json` for any skill directories.
- [ ] CI cache: persist `.promptdbg-cache/` across runs via `actions/cache` (or equivalent).
- [ ] Secrets: API keys come from CI / IAM secret store, never from committed files.
- [ ] `.gitignore`: trace files, the cache dir, any local `*.env`.
- [ ] Provider routing: if you use a gateway (LiteLLM, OpenRouter, Helicone), set `kind = "CustomHttp"` and point `endpoint` at it.
- [ ] Observability: pair with LangSmith / PromptLayer / Helicone if you need production-trace search.
- [ ] Update channel: pin to `~0.1`, watch [CHANGELOG.md](https://github.com/skelf-research/lmdbg/blob/main/CHANGELOG.md) for 0.2 migration windows.

---

## See also

- [FAQ](faq.md) — common questions including PromptDbg's privacy model.
- [Compare](compare.md) — where PromptDbg fits relative to LangSmith, Promptfoo, PromptLayer, and Helicone.
- [Roadmap](contributing/roadmap.md) — stability guarantees and post-0.1 priorities.
- [CHANGELOG](changelog.md) — release notes.
