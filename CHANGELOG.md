# Changelog

All notable changes to PromptDbg are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/). The 0.1.x line is the **stable / production-ready** release series — see the [roadmap](docs/roadmap.md) for the compatibility guarantees that apply across 0.1.x and what's planned for 0.2.

## [Unreleased]

Tracking changes since 0.1.0.

### Added

- `prompt_template::guard_chains` — the enclosing `{% if %}` / `{% else %}` / `{% for %}` context of every source line, computed from the renderer's own block scanners. Static analysis over rules now consumes this instead of re-deriving block structure, so the analyser and the renderer cannot disagree about where a branch begins or ends.
- `prompt_template::is_control_line` and `prompt_template::embedded_control_tags` — the renderer's control-flow dispatch rule, and a check for control tags that are not alone on their line, for callers that want to reject ambiguous templates.
- `Mutant::metadata_only` (also on `MutantStatus`, and counted in `OperatorStats::metadata_only`) — flags mutants that edit annotation comments only. Annotations are stripped before rendering, so these can be killed by the structural trace oracle but never by an output oracle. `promptdbg mutate` reports the two classes separately.

### Fixed

- **`SwapRules` no longer crosses control-flow boundaries.** It paired consecutive rule annotations in source order regardless of guard context, so a "reordering" could move an instruction into or out of a branch or a loop body. A pair is now mutated only when both rules have identical guard chains.
- **Unreachable-rule analysis no longer reports false positives on embedded control tags.** The renderer treats `{% else %}` as a branch separator wherever it appears on a line; the analyser recognised it only when it was alone on the line. The two now share one definition, so a rule the renderer does render is never reported as always-shadowed.
- **Line-removing mutations preserve the template's trailing newline.** Rebuilding a mutant from `str::lines` dropped the final terminator, so dropping the last line of a newline-terminated prompt shifted the rendered output by one newline and looked like a behaviour change.
- `DropRule` sites whose annotation labels no body (the next line is another annotation or a control tag) are tagged `metadata_only` rather than being silently mixed in with drops that remove instruction text.

## [0.1.0] - 2025-12-25

First public release of PromptDbg. The full feature set described in the [README](README.md) ships in this version.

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

This release establishes the 0.1.x stable line. See the [roadmap](docs/roadmap.md) for the compatibility surface and post-0.1 direction.
