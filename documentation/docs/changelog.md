# Changelog

All notable changes to PromptDbg are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/). The 0.1.x line is the **stable / production-ready** release series — see the [roadmap](contributing/roadmap.md) for the compatibility guarantees that apply across 0.1.x and what's planned for 0.2.

## [Unreleased]

Tracking changes since 0.1.0. Empty until the next release.

## [0.1.0] - 2025-12-25

First public release of PromptDbg. The full feature set described in the [README](https://github.com/skelf-research/lmdbg) ships in this version.

### Added

#### Template engine (`prompt_template`)
- `{{ variable }}` interpolation with dotted-path lookups (`user.profile.name`).
- `{% if %}` / `{% else %}` / `{% endif %}` and `{% for x in xs %}` / `{% endfor %}` control flow.
- Truthy evaluation across bool, string, array, object, and null; `==`, `!=`, `not`, `!` operators.
- `RenderResult` with `branches_taken`, `variable_accesses`, and `loop_iterations` for full execution tracing.
- Inline annotations: `// @rule`, `// @condition`, `// @breakpoint`, `// @provider` with attribute extraction.
- `SKILL.md` frontmatter parser and validator with `allowed-tools`, `argument-hint`, `disable-model-invocation` support.
- Skill directory loader for `references/`, `scripts/`, and `resources/` with cross-reference validation.

#### Intermediate representation (`prompt_ir`)
- `PromptIR`, `IRNode`, `IRKind` with `Rule`, `Condition`, `Breakpoint`, `Section`, `Directive`, `SkillInstruction`, `SkillConstraint`.
- `PromptTrace` / `TraceStep` / `TraceStepKind` for structured execution recording.
- `PromptDiagnostic` with `Error` / `Warning` / `Info` severities.
- `GeneratedTestCase` and `SuggestedBreakpoint` for SLM-generated artifacts.
- `ProviderConfig` / `ProviderKind` / `AnalysisConfig` types.

#### Analysis (`prompt_slm`)
- `AnalysisProvider` trait with `generate_ir`, `lint`, `suggest_breakpoints`, `generate_tests`, `suggest_fixes`, `generate_skill_ir`, `lint_skill` methods.
- `AnalysisClient` with OpenAI (`async-openai`) and Anthropic (raw HTTP) backends.
- Markdown fence stripping so models that wrap JSON in ``` blocks parse cleanly.
- Curated prompt set for each analysis step, versioned independently of host code.

#### Runtime (`prompt_runtime`)
- `execute()` / `execute_with_details()` — template render → IR-aware LLM call → structured trace.
- `execute_template_only()` for fast, token-free template-only debugging.
- `StepwiseExecutor` for pausable execution driven by the DAP server.
- `ProviderClient` trait with OpenAI, Anthropic, custom HTTP, and local (Ollama) implementations.
- Content-addressed `Cache` with LRU eviction, TTL expiration, and optional on-disk persistence.
- `MetricsCollector` covering lint, template, provider, and breakpoint metrics.
- `SkillExecutor` for multi-phase skill execution (substitution / reference load / command exec / prompt build / LLM call).

#### Language server (`prompt_lsp`)
- `tower-lsp` implementation handling `initialize`, `did_open`, `did_change`, `did_close`, `document_symbol`, `semantic_tokens_full`, `code_lens`.
- Document symbols mapped from IR (`Rule → Method`, `Condition → Event`, `Breakpoint → Boolean`, `Section → Namespace`, `Directive → Property`, `SkillInstruction → Function`, `SkillConstraint → Constant`).
- Semantic tokens for template syntax, annotations, embedded directives.
- Code lenses: *Debug prompt*, *Run tests*, *Toggle breakpoint*.
- Diagnostics combining lint (`prompt_slm`) and local template-syntax validation.

#### Debug adapter (`prompt_dap`)
- Standard DAP server handling `launch`, `setBreakpoints`, `configurationDone`, `threads`, `stackTrace`, `scopes`, `variables`, `continue`, `next`, `stepIn`, `stepOut`, `evaluate`, `terminate`, `disconnect`.
- Conditional breakpoints with dot-path variable evaluation.
- Multi-scope variables: `context`, trace state, skill metadata, command output, references.
- Skill-phase stepping (Substitution / ReferenceLoading / CommandExecution / PromptBuild / LlmCall).

#### Configuration (`prompt_config`)
- `auto_detect_provider()` reading `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `PROMPTDBG_PROVIDER`.
- TOML loader for `promptdbg.toml` with rich error reporting.
- `validate_config()` with typed errors and actionable hints (suggested fixes per error class).
- Five-source precedence: launch config → per-file annotations → `promptdbg.toml` → editor settings → environment.

#### CLI (`promptdbg`)
- 14 subcommands: `run`, `debug`, `analyze`, `render`, `test`, `breakpoints`, `fix`, `config`, `lsp`, `dap`, `analyze-skill`, `validate-skill`, `run-skill`, `debug-skill`.
- `--format json` on every command for machine-readable output.
- Zero-config happy path: set an env var, run the command.
- CI-friendly exit codes (non-zero on error-severity diagnostics).

#### VS Code extension (`editors/vscode`)
- Language definition for `.prompt.rtpl` files and `SKILL.md`.
- TextMate grammar for syntax highlighting.
- LSP client wiring (`promptdbg lsp`).
- DAP launch configurations including skill-specific variants (`templateOnly`, `skillArgs`, `noCommands`, `sessionId`).
- Commands: `promptdbg.debug`, `promptdbg.runTests`, `promptdbg.analyze`, `promptdbg.render`, `promptdbg.debugSkill`.

#### Release & CI
- GitHub Actions CI: `check`, `test`, `fmt`, `clippy -D warnings`, `cargo doc -D warnings`, multi-platform release builds.
- Release workflow: 5-target binary builds (Linux x86_64/arm64, macOS x86_64/arm64, Windows x86_64), crates.io OIDC trusted publishing for the seven public crates, npm OIDC provenance publishing for the VS Code extension.
- `cargo install promptdbg` single-command install.
- MIT license throughout.

### Stability

This release establishes the 0.1.x stable line. See [Roadmap](contributing/roadmap.md#compatibility-guarantees) for the compatibility surface and post-0.1 direction.
