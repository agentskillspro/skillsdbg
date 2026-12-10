# skillsdbg_config

[![crates.io](https://img.shields.io/crates/v/skillsdbg_config.svg?logo=rust)](https://crates.io/crates/skillsdbg_config)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_config?logo=docs.rs)](https://docs.rs/skillsdbg_config)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Auto-detecting LLM provider configuration for OpenAI, Anthropic, Ollama, and any OpenAI-compatible HTTP endpoint.

`skillsdbg_config` is the configuration layer of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It resolves which provider, model, endpoint, and API key to use for every debug or analysis run, with sensible auto-detection from environment variables and a TOML override file for everything else.

## What this crate provides

- **`auto_detect_provider()`** — inspects `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, and `SKILLSDBG_PROVIDER` to return a ready-to-use `ProviderConfig`.
- **`load_config(path)`** — parses `skillsdbg.toml` files with rich error reporting.
- **`validate_config(cfg)`** — checks required fields per provider kind, validates timeout ranges (1000–300000ms), confirms API keys resolve.
- **`resolve_api_key(cfg)`** — pulls the key from the configured env var, returning actionable errors when missing.
- **`resolve_analysis_config(cfg)`** — picks a faster/cheaper model for static analysis (e.g. `gpt-4o-mini` or `claude-haiku`) when one isn't explicitly configured.

Errors are typed with `thiserror` and include suggested fixes — for example, "no provider configured, set `OPENAI_API_KEY` or `ANTHROPIC_API_KEY`".

## Install

```toml
[dependencies]
skillsdbg_config = "0.1"
```

## Example

Auto-detect a provider from the environment, then run a quick validation:

```rust
use skillsdbg_config::{auto_detect_provider, validate_config};

fn main() {
    let cfg = auto_detect_provider()
        .expect("set OPENAI_API_KEY or ANTHROPIC_API_KEY before running");

    validate_config(&cfg).expect("config invalid");

    println!(
        "Using {:?} model={} endpoint={:?}",
        cfg.kind, cfg.model, cfg.endpoint
    );
}
```

Or load from a workspace `skillsdbg.toml`:

```toml
# skillsdbg.toml
[provider]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000

[analysis]
model = "gpt-4o-mini"   # smaller/faster analyzer
```

```rust
use skillsdbg_config::load_config;

let cfg = load_config("skillsdbg.toml")?;
```

## Provider precedence

When resolving the final config, skillsdbg merges sources in this order (highest first):

1. Explicit launch configuration (e.g. from a VS Code `launch.json` entry).
2. Per-file annotations (`// @provider openai model=gpt-4o`).
3. Workspace `skillsdbg.toml`.
4. Editor / IDE settings.
5. Environment variables (`auto_detect_provider`).

`skillsdbg_config` provides primitives for each layer; the binary in [`skillsdbg`](https://crates.io/crates/skillsdbg) wires them together.

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir) — defines the `ProviderConfig` and `AnalysisConfig` types this crate resolves.
- [`skillsdbg_runtime`](https://crates.io/crates/skillsdbg_runtime) — consumes resolved configs to talk to providers.
- [Providers guide](https://skillsdbg.agentskillspro.com/guide/providers/) — provider-specific setup pages.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
