# PromptDbg

PromptDbg lets developers treat LLM prompts like first class programs. It combines a Rust-based language server, a debug adapter, and SLM-powered static analysis so you can edit structured `.prompt.rtpl` files, navigate their rules, set breakpoints on conditions, and trace executions against real LLM providers.

## What this unlocks for developers
- **Structured editing** – prompts get syntax-aware outline trees, semantic tokens, and Go-to-definition behavior just like Rust or TypeScript files.
- **Provable behavior** – rules, conditions, and breakpoints compile into a stable IR so you can measure which instructions fire and why during every run.
- **Deterministic debugging** – step through prompt execution, halt on guardrails, inspect evaluated branches, and replay traces when regressions appear.
- **Cheap feedback loops** – an LLM-powered analyzer handles static analysis, linting, and test generation, keeping the editing experience responsive. (Can use any provider—fast models like GPT-4o-mini or Claude Haiku recommended for speed.)
- **Provider flexibility** – swap between OpenAI, Anthropic, custom HTTP endpoints, or local backends without rewriting prompts or debugger tooling.

## Capabilities at a glance
- Rust-templated prompt files with interpolation, conditionals, and inline annotations for rules, conditions, and breakpoints.
- LLM-powered prompt compiler (via `prompt_slm`) that emits a stable intermediate representation (IR) used for document symbols, diagnostics, and runtime tracing.
- Language Server Protocol (LSP) features for structure-aware editing: semantic tokens, outline view, code lenses, and lint diagnostics.
- Debug Adapter Protocol (DAP) endpoints for both template-only debugging and full prompt + LLM execution with step/continue flows.
- Provider abstraction that supports OpenAI-style APIs, custom HTTP endpoints, and local providers via a single `ProviderConfig`.

## System overview
```
         ┌──────────────┐
         │  Editor /    │
         │  VS Code UI  │
         └──────┬───────┘
                │ LSP + DAP
        ┌───────▼────────┐
        │ Rust daemon    │
        │ (prompt_lsp +  │
        │  prompt_dap)   │
        └──────┬─────────┘
        ┌──────▼────────┐        ┌─────────────────────┐
        │ prompt_slm    │        │ prompt_runtime      │
        │ (SLM client)  │        │ (LLM orchestration) │
        └──────┬────────┘        └─────────────────────┘
               │                         │
               ▼                         ▼
         Prompt IR cache          Provider integrations
```

1. Developers author `.prompt.rtpl` files that mix plain text and Rust-style templating (`{{ }}`, `{% %}`) plus optional annotations (e.g., `// @rule RULE:STYLE_CASUAL`).
2. On every edit, the language server calls the SLM "prompt compiler" to rebuild the IR, publish diagnostics, and power editor services.
3. When debugging, the runtime evaluates the template with a supplied context, feeds the rendered prompt and IR to the target LLM, and collects structured traces about rules, conditions, and breakpoints.

## Quick start

### 1. Install
```bash
# Build daemon
git clone https://github.com/skelf-research/lmdbg.git && cd lmdbg && cargo build --release

# Install VS Code extension
code --install-extension promptdbg-0.1.0.vsix
```

### 2. Set API key
```bash
export OPENAI_API_KEY="sk-..."   # or ANTHROPIC_API_KEY
```

### 3. Create a prompt
Create `hello.prompt.rtpl`:
```
// @rule RULE:GREETING
You are a friendly assistant.

{{ user_input }}
```

### 4. Debug
Open in VS Code and press **F5**. That's it.

No config file needed — PromptDbg auto-detects your provider from environment variables.

See [Getting Started](docs/getting-started.md) for the full walkthrough.

## Prompt lifecycle
1. **Template evaluation** – `prompt_template` renders the `.prompt.rtpl` file with the provided context (user metadata, config, etc.) and surfaces any template errors immediately.
2. **IR generation** – `prompt_slm` sends the edited text to the SLM, producing `PromptIR` nodes with IDs, kinds (`Rule`, `Condition`, `Breakpoint`, etc.), ranges, and metadata.
3. **Runtime execution** – `prompt_runtime` orchestrates calls to the configured provider/model, injects IR summaries, and gathers `PromptTrace` objects for the debugger UI.

These stages can be debugged independently: template-only mode halts after step 1, while full mode runs all stages.

## CLI Commands

```bash
promptdbg run <file>             # Run a prompt file with LLM
promptdbg debug <file>           # Debug a prompt (with breakpoints)
promptdbg analyze <file>         # Generate IR and lint
promptdbg render <file>          # Render template only (no LLM)
promptdbg test <file>            # Generate test cases for rules
promptdbg breakpoints <file>     # Suggest breakpoint locations
promptdbg fix <file>             # Preview/apply lint fixes
promptdbg config                 # Show detected provider config
promptdbg lsp                    # Start Language Server
promptdbg dap                    # Start Debug Adapter
promptdbg analyze-skill <file>   # Analyze a SKILL.md file
promptdbg validate-skill <dir>   # Validate a skill directory (references + scripts)
promptdbg run-skill <path>       # Execute a skill end-to-end
promptdbg debug-skill <path>     # Step through a skill with phase tracing
```

## Crate and project layout
```
crates/
  prompt_ir/         // Shared IR structs and serde helpers
  prompt_template/   // Rust-style templating parser and evaluator
  prompt_slm/        // LLM-powered analysis (IR generation, linting, tests)
  prompt_runtime/    // LLM execution, trace instrumentation, caching, telemetry
  prompt_lsp/        // Language server (tower-lsp)
  prompt_dap/        // Debug Adapter Protocol implementation
  prompt_config/     // Provider and workspace configuration handling
  prompt_tests/      // Integration and regression tests
  promptdbg/         // CLI binary
templates/           // Sample configuration and prompt files
.github/workflows/   // CI/CD pipelines
docs/                // Architecture, data-model, and workflow guides
```

## Provider configuration
PromptDbg requires a resolved provider/model before running or debugging. Configuration sources are merged with the following precedence (highest first):
1. Debug launch configuration (e.g., VS Code `promptdbg` configurations).
2. Per-file annotations such as `// @provider openai model=gpt-4`.
3. Workspace `promptdbg.toml`.
4. Editor settings (`promptDbg.provider`, etc.).

`ProviderConfig` combines provider kind, model name, optional endpoint override, API key or environment variable, and timeout. The daemon validates this config before starting a debug session and surfaces actionable errors when it is missing or incomplete. Once resolved, the configuration flows into a provider-agnostic runtime trait (`ProviderClient`) so every debug or run command executes through the same interface—swapping providers is just a matter of selecting another config source, not changing prompts or debugger code. Custom HTTP/OpenAI-spec endpoints and local adapters all plug into this trait, keeping the rest of the toolchain isolated from vendor details.

## Debugging experience
- **Template mode** renders the prompt with the supplied context, exposes variable values, and allows stepping through conditional blocks without making LLM calls.
- **Full mode** evaluates the template, calls the SLM for IR, then runs the target LLM with breakpoint instrumentation. The resulting `PromptTrace` reports which rules fired, which conditions were considered, and where breakpoints triggered.
- Breakpoints can be set either on explicit `BREAKPOINT:*` annotations or on any rule/condition range. Hits map back to the source range for familiar gutter indicators.

## LSP feature set
- Document symbols derived from IR nodes (`Rule`→`Method`, `Condition`→`Event`, etc.).
- Semantic tokens for template syntax, annotations, and embedded directives.
- Code lenses for “Run tests”, “Toggle breakpoint”, and “Debug prompt” entry points.
- Diagnostics sourced from SLM linting (`prompt_slm::lint`) plus template parser errors.
- Test generation hooks invoking `generate_tests` for targeted positive/negative/edge cases.

## Prompt traces
`PromptTrace` objects record ordered steps with timestamps, explanations, partial answers, and arrays of `rules_used`, `rules_considered`, and `breakpoints_hit`. These traces power timeline views, hit counts, and debugging controls (`continue`, `next`, etc.) inside the editor.

## Roadmap highlights
- **Phase 0–1:** Establish crate scaffolding, shared data models, SLM-backed IR generation, and basic LSP features.
- **Phase 2:** Deliver template-only debugging plus provider configuration resolution and the first provider adapter.
- **Phase 3:** Ship full prompt debugging with DAP endpoints, runtime orchestration, and trace visualization.
- **Phase 4:** Layer on automation (generated tests, breakpoint suggestions), thorough regression suites, and best-practice docs.
- **Phase 5:** Expand provider ecosystem, optimize performance, harden packaging/distribution, and ship adapter-specific docs/tests.

See `docs/roadmap.md` for detailed milestones.

## Documentation

- [Getting Started](docs/getting-started.md) – Installation and first prompt walkthrough
- [Architecture Guide](docs/architecture.md) – System internals and module responsibilities
- [Data Models](docs/data-models.md) – Type definitions and JSON schemas
- [LSP & DAP Reference](docs/lsp-dap.md) – Editor protocol details and debug adapter config
- [Analysis Prompts](docs/analysis-prompts.md) – LLM prompts for IR generation, linting, and tests
- [Provider Configuration](docs/providers.md) – Setup guides for OpenAI, Anthropic, and custom endpoints
- [Roadmap](docs/roadmap.md) – Development milestones and progress
- [Contributing](docs/contributing.md) – Development setup and PR guidelines

## Next steps
- Fill in the Rust crates with the outlined traits and data structures.
- Implement the VS Code extension to consume the custom LSP/DAP methods.
- Extend the documentation inside `docs/` for deep dives into architecture, data models, and provider onboarding (see that directory for detailed guides).
