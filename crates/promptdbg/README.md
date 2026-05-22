# promptdbg

[![crates.io](https://img.shields.io/crates/v/promptdbg.svg?logo=rust)](https://crates.io/crates/promptdbg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/skelf-research/lmdbg/blob/main/LICENSE)

> The PromptDbg command-line tool — run, debug, analyze, lint, and step through LLM prompts and Claude Skills.

`promptdbg` is the CLI front-end for **[PromptDbg](https://github.com/skelf-research/lmdbg)** — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It bundles all the workspace crates into one binary: render templates, hit OpenAI / Anthropic / Ollama, generate IR, lint, suggest breakpoints, generate per-rule tests, and start the LSP / DAP servers that VS Code and other editors talk to.

## Install

```bash
cargo install promptdbg
```

Or build from source:

```bash
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg && cargo build --release
export PATH="$PATH:$(pwd)/target/release"
```

Verify:

```bash
promptdbg --version
```

## Quick start

Set a provider:

```bash
export OPENAI_API_KEY="sk-..."
# or
export ANTHROPIC_API_KEY="sk-ant-..."
```

Create `hello.prompt.rtpl`:

```rtpl
// @rule RULE:GREETING
You are a friendly assistant.

{{ user_input }}
```

Run it:

```bash
promptdbg run hello.prompt.rtpl --context '{"user_input": "Hi!"}'
```

Debug it interactively:

```bash
promptdbg debug hello.prompt.rtpl --context '{"user_input": "Hi!"}'
```

Lint it (no API key needed for the local-only path):

```bash
promptdbg analyze hello.prompt.rtpl --format json
```

## All subcommands

```bash
promptdbg run <file>             # Run a prompt file with an LLM
promptdbg debug <file>           # Debug a prompt with breakpoints
promptdbg analyze <file>         # Compile to IR and lint
promptdbg render <file>          # Render template only (no LLM)
promptdbg test <file>            # Generate test cases for rules
promptdbg breakpoints <file>     # Suggest breakpoint locations
promptdbg fix <file>             # Preview/apply lint autofixes
promptdbg config                 # Show detected provider configuration
promptdbg lsp                    # Start the Language Server (LSP)
promptdbg dap                    # Start the Debug Adapter Protocol server
promptdbg analyze-skill <file>   # Analyze a SKILL.md file
promptdbg validate-skill <dir>   # Validate a skill directory (refs + scripts)
promptdbg run-skill <path>       # Execute a skill end-to-end
promptdbg debug-skill <path>     # Step through a skill with phase tracing
```

Every command accepts `--format json` for machine-readable output, and `-v` / `--verbose` for debug logging.

## CI usage

`promptdbg analyze` exits non-zero on any error-severity diagnostic, making it CI-friendly:

```yaml
# .github/workflows/prompts.yml
- run: cargo install promptdbg
- run: promptdbg analyze prompts/*.prompt.rtpl --format json
```

Skill directories use `validate-skill`:

```yaml
- run: promptdbg validate-skill skills/onboarding --format json
```

Cache provider responses across CI runs by pointing `[cache] cache_dir` in `promptdbg.toml` at a CI cache path — replay runs spend no tokens.

## Configuration

Zero-config for the happy path: set `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` and `promptdbg` auto-detects. For more control, drop a `promptdbg.toml` at your project root:

```toml
[provider]
kind = "OpenAI"          # or "Anthropic", "CustomHttp", "Local"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000

[analysis]
model = "gpt-4o-mini"    # fast model for the editor loop

[cache]
cache_dir = ".promptdbg-cache"
ttl_seconds = 3600
```

See the [Providers guide](https://promptdbg.dev/guide/providers/) for full options including Ollama, vLLM, LM Studio, and custom HTTP gateways.

## See also

- **[PromptDbg on GitHub](https://github.com/skelf-research/lmdbg)** — workspace, examples, contributing.
- [Documentation site](https://promptdbg.dev) — full guides for templates, debugging, analysis, providers.
- VS Code extension — install via `code --install-extension promptdbg-0.1.0.vsix` (marketplace listing coming).
- Library crates: [`prompt_ir`](https://crates.io/crates/prompt_ir), [`prompt_template`](https://crates.io/crates/prompt_template), [`prompt_slm`](https://crates.io/crates/prompt_slm), [`prompt_runtime`](https://crates.io/crates/prompt_runtime), [`prompt_lsp`](https://crates.io/crates/prompt_lsp), [`prompt_dap`](https://crates.io/crates/prompt_dap), [`prompt_config`](https://crates.io/crates/prompt_config).

## License

[MIT](https://github.com/skelf-research/lmdbg/blob/main/LICENSE) © PromptDbg Contributors.
