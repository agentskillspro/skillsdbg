Cool, let’s design this like a real product spec.

I’ll call the system **PromptDbg** (you can rename later): a Rust-based LSP + Debug Adapter with SLM-powered analysis, Rust-style templating, and pluggable LLM providers.

---

## 1. Big picture

**Goal:**
Give developers a way to treat prompts like code:

* Edit `.prompt` (templated) files.
* See structure, symbols, diagnostics.
* Set breakpoints on rules/conditions.
* Run/debug prompts against a real model.
* Inspect which rules/conditions fired and why.

**Key ingredients:**

* **Rust daemon** implementing:

  * Language Server Protocol (LSP) for static stuff.
  * Debug Adapter Protocol (DAP) or custom “prompt/*” methods for debugging.
* **SLM** = small model used as:

  * Prompt compiler → IR.
  * Linter / test generator / breakpoint suggester.
* **LLM backends** = actual target model (OpenAI, others).
* **Rust templating language** for inline conditionals (like Jinja2 but Rusty).
* **Config** = user specifies provider + model (or OpenAI spec endpoint) per session/workspace.

---

## 2. File format and templating

### 2.1 File types

Proposed file extensions:

* `*.prompt.rsx` or `*.prompt.rtpl` – Rust-templated prompt files.

These are:

1. Plain text that will become the final system/user prompt.
2. Plus inline templating constructs.

### 2.2 Templating syntax

Use a Rust-y template syntax, e.g. close to Tera/Askama:

* Interpolation:
  `{{ user_name }}`, `{{ config.tone }}`

* Logic:

  ```text
  {% if user_is_expert %}
  Explain using expert-level terminology.
  {% else %}
  Keep explanations beginner-friendly.
  {% endif %}
  ```

* Loops / includes (optional):

  ```text
  {% for rule in shared_rules %}
  - {{ rule }}
  {% endfor %}
  ```

* Inline meta-tags (IR hints) via comments/directives:

  ```text
  // @rule RULE:STYLE_CASUAL category=style
  You should write in a casual tone.

  // @condition CONDITION:EDGECASE_AB
  If the user asks about both feature A and feature B, do X.

  // @breakpoint BREAKPOINT:EDGECASE_AB conditionRef=CONDITION:EDGECASE_AB
  ```

These annotations are optional; the SLM can infer structure when missing.

### 2.3 Evaluation phases

Two phases of “execution”:

1. **Template evaluation** (Rust side):

   * Render `.prompt.rtpl` with a context object (config, user metadata, etc.).
   * Produces a **concrete prompt string**.

2. **Model execution** (LLM side):

   * Use the concrete prompt + IR to run against the target LLM and collect TRACE.

You’ll want to be able to:

* Debug **just the templating** (no network).
* Debug **templating + LLM behavior** end-to-end.

---

## 3. Core data models

### 3.1 Provider & model config

Per workspace/session configuration:

```rust
#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub provider: ProviderKind,   // OpenAI, Anthropic, Local, CustomHttp, ...
    pub model: String,            // "gpt-4.1", "claude-3-opus", etc.
    pub endpoint: Option<String>, // override or OpenAPI-like URL
    pub api_key: Option<String>,  // or env var name
    pub timeout_ms: u64,
}
```

User sets this via:

* VS Code settings (`promptDbg.provider`, `promptDbg.model`, etc.),
* Or workspace `promptdbg.toml`,
* Or per-file override comment:

```text
// @provider openai model=gpt-4.1 endpoint=https://api.openai.com/v1/chat/completions
```

Session must have a valid ProviderConfig before debugging runs.

### 3.2 Prompt IR (from SLM)

```rust
#[derive(Debug, Clone)]
pub struct PromptIR {
    pub uri: String,
    pub version: i32,
    pub nodes: Vec<IRNode>,
    pub meta: Option<IRMeta>,
}

#[derive(Debug, Clone)]
pub struct IRNode {
    pub id: String,      // "RULE:STYLE_CASUAL"
    pub kind: IRKind,    // Rule, Condition, Breakpoint, Section, Directive
    pub label: Option<String>,
    pub range: TextRange,
    pub meta: IRNodeMeta,
}

#[derive(Debug, Clone)]
pub enum IRKind {
    Rule,
    Condition,
    Breakpoint,
    Section,
    Directive,
}

#[derive(Debug, Clone)]
pub struct TextRange {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

#[derive(Debug, Clone)]
pub struct IRNodeMeta {
    pub category: Option<String>,      // "style", "safety", ...
    pub triggers: Vec<String>,         // ["topic:A","topic:B"]
    pub condition_ref: Option<String>, // for breakpoints
    pub priority: Option<i32>,
    pub inferred: bool,
}

#[derive(Debug, Clone)]
pub struct IRMeta {
    pub parser_version: String,
    pub confidence: f32,
    pub engine: String,          // "slm"
    pub warnings: Vec<String>,
}
```

### 3.3 Debug trace

```rust
#[derive(Debug, Clone)]
pub struct PromptTrace {
    pub session_id: String,
    pub steps: Vec<TraceStep>,
    pub completed: bool,
    pub final_answer: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TraceStep {
    pub index: u32,
    pub kind: TraceStepKind, // Plan, Execution, Breakpoint, Summary
    pub timestamp: String,
    pub rules_used: Vec<String>,
    pub rules_considered: Vec<String>,
    pub breakpoints_hit: Vec<String>,
    pub explanation: Option<String>,
    pub partial_answer: Option<String>,
}
```

---

## 4. Rust crate layout

A reasonable modular layout:

```text
crates/
  prompt_ir/         # IR structs + serde + utilities
  prompt_template/   # Templating parser/evaluator (Rust templates)
  prompt_slm/        # Client for SLM (IR builder, linter, test-gen)
  prompt_runtime/    # Big LLM orchestration (execution + trace)
  prompt_lsp/        # LSP server (tower-lsp or lsp-server)
  prompt_dap/        # Debug Adapter (Debug Adapter Protocol) or LSP extensions
  prompt_config/     # Configuration parsing (toml, workspace settings)
  prompt_tests/      # CLI tools, test harness
```

* a VS Code extension / Visual Studio integration:

- `vscode-promptdbg/` → JS/TS extension that talks LSP + DAP to the Rust server.

---

## 5. SLM responsibilities (Rust side)

### 5.1 IR generation

`prompt_slm` exposes something like:

```rust
pub trait SlmClient: Send + Sync {
    fn build_ir(&self, file_uri: &str, text: &str) -> anyhow::Result<PromptIR>;
    fn lint(&self, ir: &PromptIR, text: &str) -> anyhow::Result<Vec<PromptDiagnostic>>;
    fn suggest_breakpoints(&self, ir: &PromptIR) -> anyhow::Result<Vec<SuggestedBreakpoint>>;
    fn generate_tests(&self, ir: &PromptIR) -> anyhow::Result<Vec<GeneratedTestCase>>;
}
```

Called by LSP server on:

* `didOpen` / `didChange` → `build_ir`
* `documentSymbol` / `codeLens` → IR from cache
* `publishDiagnostics` → `lint`

### 5.2 Diagnostics

Standardized diagnostic structure:

```rust
pub struct PromptDiagnostic {
    pub message: String,
    pub range: TextRange,
    pub severity: DiagnosticSeverity, // Info, Warning, Error
    pub code: Option<String>,         // e.g. "prompt/conflict-rule"
}
```

LSP server maps this to `textDocument/publishDiagnostics`.

### 5.3 Test generation

`GeneratedTestCase`:

```rust
pub struct GeneratedTestCase {
    pub id: String,
    pub target_node_id: String,  // a rule or condition
    pub kind: TestKind,          // Positive, Negative, Edge
    pub input: String,           // user input text
    pub comment: Option<String>,
}
```

These can be invoked from a CodeLens: “Run tests for RULE:STYLE_CASUAL”.

---

## 6. LSP features (Rust LSP server)

Using something like `tower_lsp`:

### 6.1 Core LSP methods

* `initialize`
* `textDocument/didOpen`
* `textDocument/didChange`
* `textDocument/didClose`

### 6.2 documentSymbol

Return IR nodes as `DocumentSymbol`:

* Map `IRKind::Rule` → `SymbolKind::Method`
* `Condition` → `SymbolKind::Event`
* `Breakpoint` → `SymbolKind::Boolean`
* `Section` → `SymbolKind::Namespace`

### 6.3 semanticTokens

Tokenize:

* Template constructs (`{% ... %}`, `{{ ... }}`).
* IR annotations (`// @rule RULE:...`).
* Map to token types: `keyword`, `macro`, `variable`, `comment`.

### 6.4 codeLens

* Above each rule:

  * `Run tests`
  * `Toggle breakpoint`
* Above a condition:

  * `Generate tests`
* Above the file:

  * `Debug prompt…` (starts a debug session).

### 6.5 diagnostics

From SLM `lint`:

* Conflicting rules.
* Unreachable conditions.
* Invalid annotations.
* Template errors (from `prompt_template`).

---

## 7. Debugging spec (DAP or custom)

Two main options:

* Implement a full **Debug Adapter Protocol** endpoint.
* Or add custom LSP methods (`prompt/*`).

I’ll outline it as DAP-ish but can be adapted.

### 7.1 Debug configuration

Launch config (VS Code style):

```jsonc
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug Prompt",
  "program": "${file}",
  "provider": "openai",
  "model": "gpt-4.1",
  "endpoint": "https://api.openai.com/v1/chat/completions",
  "envApiKey": "OPENAI_API_KEY",
  "input": "User test message here...",
  "templateContext": {
    "user_is_expert": false,
    "config": { "tone": "casual" }
  }
}
```

DAP side:

* `initialize`
* `launch`
* `setBreakpoints`
* `continue`
* `next` (step), maybe `stepIn`, `stepOut`.
* `evaluate` (for re-running with different input).

### 7.2 Breakpoints

In DAP `setBreakpoints`, we map editor line positions to IR nodes:

1. Find all `IRNode` whose `range` covers that line.
2. If `kind == Breakpoint`, use node ID,
3. Else allow setting a “soft” breakpoint on a rule/condition node.

Internally, `prompt_runtime` receives a set of breakpoint node IDs.

### 7.3 Execution model

`prompt_runtime` does:

1. **Template evaluation**

   * Render prompt with given `templateContext`.
   * Emit diagnostics if templating fails; abort debug session.

2. **LLM run with instrumentation**

   * Construct system prompt with:

     * Rendered prompt text.
     * IR (summarized).
     * Instructions:

       * Report `rules_used`, `rules_considered`, `breakpoints_hit` in JSON TRACE.
       * When a breakpoint condition is met, emit special “breakpoint hit” response and stop.

3. **Stepping / continue**

   * In stepped mode, the runtime may:

     * Use a multi-call protocol (PLAN → EXECUTE_STEP → TRACE).
     * Stop after each step or when breakpoints hit.
   * DAP `continue` triggers next calls to the LLM.

4. **Trace mapping**

   * The runtime returns `PromptTrace` per step.
   * DAP maps `breakpoints_hit` to `stopped` events with locations corresponding to IR node ranges.

---

## 8. Inline scripting + debugging modes

### 8.1 Debug mode 1: Template only

* No LLM calls.
* Show:

  * Final rendered prompt.
  * Values of variables in template.
* Allow “breakpoints in template”:

  * Step over `if/else` branches to see which branch evals.

This is pure Rust code: effectively a “debugger for the template engine”.

### 8.2 Debug mode 2: Template + LLM

Full pipeline:

1. Evaluate template with context.
2. Build IR via SLM.
3. Execute LLM run with instrumentation.
4. Show:

   * Answer,
   * TRACE,
   * Which IR nodes were hit,
   * Which template branches executed.

---

## 9. Provider & model selection in the spec

Since you mentioned:

> The only question is that the user will have to set the target provider and model (or openai specs endpoint) in the session

We bake this into:

### 9.1 Configuration hierarchy

Priority order:

1. **Debug configuration** (launch config) options:

   * `provider`, `model`, `endpoint`, `envApiKey`.
2. **Per-file override** via comment:

   ```text
   // @provider openai model=gpt-4.1 endpoint=https://...
   ```
3. **Workspace-level config** in `promptdbg.toml`:

   ```toml
   [provider]
   kind = "openai"
   model = "gpt-4.1"
   endpoint = "https://api.openai.com/v1/chat/completions"
   api_key_env = "OPENAI_API_KEY"
   ```
4. **VS Code settings**:

   * `"promptDbg.provider"`, `"promptDbg.model"`, `"promptDbg.endpoint"`…

The Rust server loads config via `prompt_config` crate and ensures a **resolved ProviderConfig** before allowing `launch`.

### 9.2 Spec requirement

Spec language:

* The server **MUST** validate that a `ProviderConfig` is available before starting any debug session.
* If not, it **MUST** return a structured error suggesting where to configure it.
* The provider abstraction **MUST** support:

  * `OpenAI`, `CustomHttp` at minimum (OpenAI spec endpoint).
  * A generic `Local` provider for local/SLM experiments.

---

## 10. Example user flow (VS Code)

1. User creates `system.prompt.rtpl`.
2. Edits rules/conditions with Rust templating.
3. LSP:

   * Outlines rules/conditions in a sidebar.
   * Underlines conflicts or unreachable rules.
4. User configures provider/model:

   * In `promptdbg.toml` or VS Code settings.
5. User sets breakpoints on:

   * `BREAKPOINT:EDGECASE_AB`,
   * Or directly on `RULE:STYLE_CASUAL`.
6. User runs “Debug Prompt”:

   * Chooses test input via debug config or prompt UI.
7. Debug view:

   * Stops at breakpoint when the condition is hit.
   * Shows:

     * Effective rendered prompt,
     * TRACE with `rules_used`,
     * Template branch decisions.
   * User `Continue`s or changes input/context and reruns.

---

If you’d like, I can next:

* Draft concrete Rust trait signatures for the provider abstraction + runtime,
* Or sketch out the VS Code extension messages (LSP + DAP JSON) you’d actually wire up.

