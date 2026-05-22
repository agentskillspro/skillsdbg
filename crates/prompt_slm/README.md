# prompt_slm

[![crates.io](https://img.shields.io/crates/v/prompt_slm.svg?logo=rust)](https://crates.io/crates/prompt_slm)
[![docs.rs](https://img.shields.io/docsrs/prompt_slm?logo=docs.rs)](https://docs.rs/prompt_slm)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/skelf-research/lmdbg/blob/main/LICENSE)

> LLM-powered static analysis for prompts: IR generation, linting, test generation, autofixes, and breakpoint suggestions.

`prompt_slm` is the analysis layer of the **[PromptDbg](https://github.com/skelf-research/lmdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It uses a "small fast model" (SLM) — typically `gpt-4o-mini` or Claude Haiku — to compile prompts to IR, surface lint diagnostics, generate per-rule tests, and propose autofixes. The fast-model choice keeps the editor feedback loop snappy without sacrificing structural accuracy.

## What this crate provides

- **`AnalysisProvider` trait** — async interface with six methods:
  - `generate_ir(content)` — compile a `.prompt.rtpl` file to a `PromptIR`.
  - `lint(ir, content)` — surface conflicts, unreachable rules, malformed annotations, style and safety issues.
  - `suggest_breakpoints(ir, content)` — recommend where a human would want to pause.
  - `generate_tests(ir, content, node_id)` — produce positive / negative / edge-case `GeneratedTestCase`s for a rule.
  - `suggest_fixes(ir, content, diagnostics)` — propose autofixes for lint findings.
  - `generate_skill_ir(skill)` / `lint_skill(skill)` — equivalents for Claude `SKILL.md`.
- **`AnalysisClient`** — the concrete implementation. Speaks to OpenAI via `async-openai` and Anthropic via raw HTTP, with markdown-fence stripping so models that wrap JSON in ```json``` blocks still parse cleanly.
- **`prompts` module** — the curated prompts used for every analysis step. Versioned and tracked separately so the analysis behaviour can be tuned without touching the host code.

## Install

```toml
[dependencies]
prompt_slm = "0.1"
prompt_config = "0.1"     # for AnalysisConfig
tokio = { version = "1", features = ["full"] }
```

## Example

Compile a prompt to IR and lint it in one async function:

```rust
use prompt_config::auto_detect_provider;
use prompt_ir::AnalysisConfig;
use prompt_slm::{AnalysisClient, AnalysisProvider};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let provider = auto_detect_provider()?;
    let analysis_cfg = AnalysisConfig::from_provider(&provider)
        .with_model("gpt-4o-mini"); // fast model for the editor loop

    let client = AnalysisClient::new(analysis_cfg);

    let content = r#"
// @rule RULE:GREETING
You are a friendly assistant.

{% if user.role == "admin" %}
// @rule RULE:ADMIN_TONE
Address the user with full technical detail.
{% endif %}
"#;

    let ir = client.generate_ir(content).await?;
    println!("Found {} IR nodes", ir.nodes.len());

    let diagnostics = client.lint(&ir, content).await?;
    for d in &diagnostics {
        println!("{:?}: {} (at line {})", d.severity, d.message, d.range.start_line);
    }

    Ok(())
}
```

Generate tests for a specific rule:

```rust
let tests = client
    .generate_tests(&ir, content, "RULE:ADMIN_TONE")
    .await?;
for t in tests {
    println!("test {} ({}): {}", t.name, t.kind, t.input);
}
```

## Choosing a model

`prompt_slm` is designed for *fast* models — analyzer accuracy matters less than latency because diagnostics fire on every keystroke. Recommended defaults:

| Provider | Recommended analyzer | Why |
|---|---|---|
| OpenAI | `gpt-4o-mini` | Fast, cheap, structured JSON output works well. |
| Anthropic | `claude-haiku-4-5-20251001` | Fastest Claude tier with strong instruction following. |
| Local | `llama3.1:8b` or smaller | Keeps the editor loop on-device. |

The runtime model (the one your prompts actually call) can be a heavier model — they're configured independently.

## See also

- **[PromptDbg](https://github.com/skelf-research/lmdbg)** — the full workspace and CLI.
- [`prompt_ir`](https://crates.io/crates/prompt_ir) — defines `PromptIR`, `PromptDiagnostic`, `GeneratedTestCase`.
- [`prompt_config`](https://crates.io/crates/prompt_config) — provides `AnalysisConfig` to instantiate the client.
- [Analysis guide](https://promptdbg.dev/guide/analysis/) — lint rules catalogue, autofix workflow, test generation.

## License

[MIT](https://github.com/skelf-research/lmdbg/blob/main/LICENSE) © PromptDbg Contributors.
