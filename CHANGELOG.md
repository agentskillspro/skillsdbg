# Changelog

All notable changes to skillsdbg are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/). See the [roadmap](docs/roadmap.md) for what comes next.

## [Unreleased]

Tracking changes since 0.1.0.

### Changed

- **promptdbg is now skillsdbg**, an AgentSkillsPro tool focused on Agent Skills (SKILL.md). The crates are renamed `skillsdbg-*`, the binary is `skillsdbg`, the npm package is `@agentskillspro/skillsdbg`, and the VS Code extension is `agentskillspro.skillsdbg`. Environment variables and the config file move from `PROMPTDBG_*`/`promptdbg.toml` to `SKILLSDBG_*`/`skillsdbg.toml`.
- The prompt-template commands move under `skillsdbg prompt …` (`render`, `debug`, `analyze`, `coverage`, `gen-contexts`, `mutate`, `bench`, `test`, `breakpoints`, `fix`). `skillsdbg config` stays at the top level. `analyze-skill`, `validate-skill`, `run-skill` and `debug-skill` are replaced by `check`, `show`, `run` and `step`.
- The default Anthropic model is `claude-opus-5-5`.
- Removed the old skill executor (`skillsdbg_runtime::SkillExecutor`) and the template crate's `skill`/`skill_directory` modules; `skillsdbg-core` replaces them (the old executor inlined linked files, which the agent doesn't do).

### Added

- `skillsdbg-core`: a model of how Claude Code runs a skill, following its documentation:
  - Before it runs: the listing line, with name and description fallbacks; discovery precedence (personal over project, ancestor and nested `.claude/skills`, plugin `plugin:name`).
  - Arguments: shell-style splitting; `$ARGUMENTS`, `$N`, `$ARGUMENTS[N]` (a missing one stays literal) and named arguments (empty when missing); `\$` escapes; `${CLAUDE_*}` expanded inside inserted arguments; the `ARGUMENTS:` fallback when no placeholder received one.
  - Injected commands (`` !`cmd` `` and ```` ```! ````): a permission check that never prompts (`allowed-tools`, settings rules, the read-only set; aborts outside auto mode); bash with stderr merged; the documented exit-1 carve-out; a 2-minute timeout that kills the whole process tree; output capped at 1 MiB; abort on first failure.
  - Spans are exact (UTF-16) for editors.
- 34 checks, each with a stable code, a span and, where the change is mechanical, a typed fix. The checks follow Claude Code's severities; findings that only matter to other agents are notes.
- The `skillsdbg.trace/v1` JSON format, with a generated JSON Schema (`docs/skillsdbg.trace.v1.schema.json`). Per-command `aborts` and UTF-16 output ranges. Redaction covers every string in the payload.
- `skillsdbg` with no arguments: every project and personal skill, its context cost before and when it runs, its top problem, and the next commands to run.
- `skillsdbg show`, `step` (phase-by-phase, pausing before each command), `run`, `check` (text, JSON, GitHub annotations; `--strict`, `--explain`) and `new`. `--auto-mode` simulates auto mode's permission behaviour. `run` honours `SKILLSDBG_PROVIDER` (`local` for Ollama, `openai`, `anthropic`, `custom`).
- Language server for SKILL.md: diagnostics, hover, completion, go-to-file, quick fixes. Debug adapter for skills: breakpoints on commands, arguments and command output as variables.
- For agents: `check --fix` applies the safe fixes and `--fix-all` every typed fix (refusing any that would break the frontmatter); `skillsdbg mcp`, an MCP server over stdio with `skillsdbg_overview`, `skillsdbg_check`, `skillsdbg_fix`, `skillsdbg_render` (read-only), `skillsdbg_exec` (runs the commands) and `skillsdbg_explain`; `skillsdbg setup`, which installs the bundled skill into `.claude/skills` and `.agents/skills` and prints the MCP registration commands. `scripts/agent-test.sh` measures how well Codex and Claude Code fix the demo skills with it.
- The read-only command set ignores redirections with no file behind them (`2>/dev/null`, `2>&1`), as the agent does, so `git branch --show-current 2>/dev/null || echo …` (the suggested fallback) is no longer reported as not pre-approved.
- A GitHub Action (`uses: agentskillspro/skillsdbg@v0`): installs the release binary (or builds from source), annotates the pull request and writes the report to the job summary. Releases move the `v0` tag.
- Skills in `.agents/skills` (project, ancestors and `~/.agents/skills`) are discovered and checked.
- `check` reports `unrendered-template` (warning): template tokens a generator or install step left unfilled, such as `{{ name }}`, `{% if … %}`, `${SOME_VAR}`, `{SOME_TOKEN}` or `{INJECTED_AT_LOAD: …}`. Code blocks, inline code, `${CLAUDE_*}` variables, argument placeholders and `{SLOT}`s the skill itself explains are not reported.
- Optional AgentSkillsPro account: `login` (device flow; reuses a pruf or serum login), `logout` (revokes the key it created), `whoami`, and `share`, which uploads one masked run and returns a link valid for 90 days. `share --dry-run` prints exactly what would be uploaded; `share --trace run.json` shares a saved run as-is. Tokens are only sent to the API they were issued by, over HTTPS (or to localhost).
- `install.sh`, the npm wrapper with per-platform binaries, release workflow, `examples/demo` with five realistically broken skills, `skill/skillsdbg` (a skill that teaches agents to use skillsdbg), and `scripts/api-e2e.sh` (an end-to-end test of the account commands against a local API).

### Fixed

- Permission checks look inside `$(…)`, backticks and `<(…)`: the inner commands must be allowed, deny rules reach them, and a substitution is never read-only. `${CLAUDE_*}` in `allowed-tools` entries is expanded before matching, as Claude Code does.
- Exit 1 is excused only for a single search command or a pipeline ending in one, not for `a && grep …`-style lists.
- `share` masks and previews the whole upload body (`--dry-run` prints exactly it), including object keys and the skill name; stale output ranges are dropped when masking changes the text. Credentials are refused for URLs with user info, and HTTP is allowed only to loopback hosts (the host is parsed, not prefix-matched).
- The pre-approve quick fix no longer writes into a `# comment`, a block scalar, or a file without frontmatter; editors only auto-apply pure repairs (broken paths, YAML quoting and types, tool typos, relative script paths).
- `step --exec` prints each command's result right after you let it run, not all at the end.
- Stopping the debugger kills the running command and its children; on Windows a timeout kills the process tree too.
- Escaped link destinations (`style\.md`) are decoded; skill-folder scans are bounded; scan errors fail `check` and appear in the overview JSON.
- An unknown `SKILLSDBG_PROVIDER` is an error instead of silently using another provider.
- Anthropic responses are read from every `text` block. Current models return `thinking` blocks first, so reading only the first block returned nothing. A `refusal` stop reason is now reported as such.

### Added

- `skillsdbg_template::guard_chains` — the enclosing `{% if %}` / `{% else %}` / `{% for %}` context of every source line, computed from the renderer's own block scanners. Static analysis over rules now consumes this instead of re-deriving block structure, so the analyser and the renderer cannot disagree about where a branch begins or ends.
- `skillsdbg_template::is_control_line` and `skillsdbg_template::embedded_control_tags` — the renderer's control-flow dispatch rule, and a check for control tags that are not alone on their line, for callers that want to reject ambiguous templates.
- `Mutant::metadata_only` (also on `MutantStatus`, and counted in `OperatorStats::metadata_only`) — flags mutants that edit annotation comments only. Annotations are stripped before rendering, so these can be killed by the structural trace oracle but never by an output oracle. `skillsdbg mutate` reports the two classes separately.

### Fixed

- **`SwapRules` no longer crosses control-flow boundaries.** It paired consecutive rule annotations in source order regardless of guard context, so a "reordering" could move an instruction into or out of a branch or a loop body. A pair is now mutated only when both rules have identical guard chains.
- **Unreachable-rule analysis no longer reports false positives on embedded control tags.** The renderer treats `{% else %}` as a branch separator wherever it appears on a line; the analyser recognised it only when it was alone on the line. The two now share one definition, so a rule the renderer does render is never reported as always-shadowed.
- **Line-removing mutations preserve the template's trailing newline.** Rebuilding a mutant from `str::lines` dropped the final terminator, so dropping the last line of a newline-terminated prompt shifted the rendered output by one newline and looked like a behaviour change.
- `DropRule` sites whose annotation labels no body (the next line is another annotation or a control tag) are tagged `metadata_only` rather than being silently mixed in with drops that remove instruction text.

## [0.1.0] - 2025-12-25

First public release of skillsdbg. The full feature set described in the [README](README.md) ships in this version.

### Added

#### Template engine (`skillsdbg_template`)
- `{{ variable }}` interpolation with dotted-path lookups (`user.profile.name`).
- `{% if %}` / `{% else %}` / `{% endif %}` and `{% for x in xs %}` / `{% endfor %}` control flow.
- Truthy evaluation across bool, string, array, object, and null; `==`, `!=`, `not`, `!` operators.
- `RenderResult` with `branches_taken`, `variable_accesses`, and `loop_iterations` for full execution tracing.
- Inline annotations: `// @rule`, `// @condition`, `// @breakpoint`, `// @provider` with attribute extraction.
- `SKILL.md` frontmatter parser and validator with `allowed-tools`, `argument-hint`, `disable-model-invocation` support.
- Skill directory loader for `references/`, `scripts/`, and `resources/` with cross-reference validation.

#### Intermediate representation (`skillsdbg_ir`)
- `PromptIR`, `IRNode`, `IRKind` with `Rule`, `Condition`, `Breakpoint`, `Section`, `Directive`, `SkillInstruction`, `SkillConstraint`.
- `PromptTrace` / `TraceStep` / `TraceStepKind` for structured execution recording.
- `PromptDiagnostic` with `Error` / `Warning` / `Info` severities.
- `GeneratedTestCase` and `SuggestedBreakpoint` for SLM-generated artifacts.
- `ProviderConfig` / `ProviderKind` / `AnalysisConfig` types.

#### Analysis (`skillsdbg_slm`)
- `AnalysisProvider` trait with `generate_ir`, `lint`, `suggest_breakpoints`, `generate_tests`, `suggest_fixes`, `generate_skill_ir`, `lint_skill` methods.
- `AnalysisClient` with OpenAI (`async-openai`) and Anthropic (raw HTTP) backends.
- Markdown fence stripping so models that wrap JSON in ``` blocks parse cleanly.
- Curated prompt set for each analysis step, versioned independently of host code.

#### Runtime (`skillsdbg_runtime`)
- `execute()` / `execute_with_details()` — template render → IR-aware LLM call → structured trace.
- `execute_template_only()` for fast, token-free template-only debugging.
- `StepwiseExecutor` for pausable execution driven by the DAP server.
- `ProviderClient` trait with OpenAI, Anthropic, custom HTTP, and local (Ollama) implementations.
- Content-addressed `Cache` with LRU eviction, TTL expiration, and optional on-disk persistence.
- `MetricsCollector` covering lint, template, provider, and breakpoint metrics.
- `SkillExecutor` for multi-phase skill execution (substitution / reference load / command exec / prompt build / LLM call).

#### Language server (`skillsdbg_lsp`)
- `tower-lsp` implementation handling `initialize`, `did_open`, `did_change`, `did_close`, `document_symbol`, `semantic_tokens_full`, `code_lens`.
- Document symbols mapped from IR (`Rule → Method`, `Condition → Event`, `Breakpoint → Boolean`, `Section → Namespace`, `Directive → Property`, `SkillInstruction → Function`, `SkillConstraint → Constant`).
- Semantic tokens for template syntax, annotations, embedded directives.
- Code lenses: *Debug prompt*, *Run tests*, *Toggle breakpoint*.
- Diagnostics combining lint (`skillsdbg_slm`) and local template-syntax validation.

#### Debug adapter (`skillsdbg_dap`)
- Standard DAP server handling `launch`, `setBreakpoints`, `configurationDone`, `threads`, `stackTrace`, `scopes`, `variables`, `continue`, `next`, `stepIn`, `stepOut`, `evaluate`, `terminate`, `disconnect`.
- Conditional breakpoints with dot-path variable evaluation.
- Multi-scope variables: `context`, trace state, skill metadata, command output, references.
- Skill-phase stepping (Substitution / ReferenceLoading / CommandExecution / PromptBuild / LlmCall).

#### Configuration (`skillsdbg_config`)
- `auto_detect_provider()` reading `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `SKILLSDBG_PROVIDER`.
- TOML loader for `skillsdbg.toml` with rich error reporting.
- `validate_config()` with typed errors and actionable hints (suggested fixes per error class).
- Five-source precedence: launch config → per-file annotations → `skillsdbg.toml` → editor settings → environment.

#### CLI (`skillsdbg`)
- 14 subcommands: `run`, `debug`, `analyze`, `render`, `test`, `breakpoints`, `fix`, `config`, `lsp`, `dap`, `analyze-skill`, `validate-skill`, `run-skill`, `debug-skill`.
- `--format json` on every command for machine-readable output.
- Zero-config happy path: set an env var, run the command.
- CI-friendly exit codes (non-zero on error-severity diagnostics).

#### VS Code extension (`editors/vscode`)
- Language definition for `.prompt.rtpl` files and `SKILL.md`.
- TextMate grammar for syntax highlighting.
- LSP client wiring (`skillsdbg lsp`).
- DAP launch configurations including skill-specific variants (`templateOnly`, `skillArgs`, `noCommands`, `sessionId`).
- Commands: `skillsdbg.debug`, `skillsdbg.runTests`, `skillsdbg.analyze`, `skillsdbg.render`, `skillsdbg.debugSkill`.

#### Release & CI
- GitHub Actions CI: `check`, `test`, `fmt`, `clippy -D warnings`, `cargo doc -D warnings`, multi-platform release builds.
- Release workflow: 5-target binary builds (Linux x86_64/arm64, macOS x86_64/arm64, Windows x86_64), crates.io OIDC trusted publishing for the seven public crates, npm OIDC provenance publishing for the VS Code extension.
- `cargo install skillsdbg` single-command install.
- MIT license throughout.

### Stability

This release establishes the 0.1.x stable line. See the [roadmap](docs/roadmap.md) for the compatibility surface and post-0.1 direction.
