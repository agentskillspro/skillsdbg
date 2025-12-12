# Data Models

PromptDbg shares structured data across crates via `prompt_ir`. This guide documents the primary types and how they are used by the language server, runtime, and UI.

## Provider configuration
```rust
#[derive(Debug, Clone)]
pub struct ProviderConfig {
    pub provider: ProviderKind,   // OpenAI, Anthropic, Local, CustomHttp...
    pub model: String,            // e.g. "gpt-4.1"
    pub endpoint: Option<String>, // override or OpenAPI-like spec
    pub api_key: Option<String>,  // literal key or env var name
    pub timeout_ms: u64,
}
```
Resolution order: debug launch config → per-file annotations → workspace `promptdbg.toml` → editor settings. The daemon validates this struct before launching a debug session.

## Prompt IR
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
    pub category: Option<String>,      // e.g. "style", "safety"
    pub triggers: Vec<String>,         // e.g. ["topic:A", "topic:B"]
    pub condition_ref: Option<String>, // for breakpoints
    pub priority: Option<i32>,
    pub inferred: bool,                // true when SLM inferred node
}

#[derive(Debug, Clone)]
pub struct IRMeta {
    pub parser_version: String,
    pub confidence: f32,
    pub engine: String,          // "slm", "regex", etc.
    pub warnings: Vec<String>,
}
```
The SLM maintains deterministic node IDs and records metadata for UI confidence indicators. The language server caches `PromptIR` keyed by URI and document version.

## Diagnostics
```rust
pub struct PromptDiagnostic {
    pub message: String,
    pub range: TextRange,
    pub severity: DiagnosticSeverity, // Info, Warning, Error
    pub code: Option<String>,         // e.g. "prompt/conflict-rule"
}
```
Diagnostics originate from both the template parser and the SLM (`lint`). The LSP server maps them to `textDocument/publishDiagnostics`.

## Suggested breakpoints
```rust
pub struct SuggestedBreakpoint {
    pub node_id: String,      // rule or condition ID
    pub reason: String,       // e.g. "Edge-case check"
    pub confidence: f32,
}
```
These suggestions appear via code lenses or inline decorations and can be turned into active breakpoints through the debugger UI.

## Generated tests
```rust
pub struct GeneratedTestCase {
    pub id: String,
    pub target_node_id: String,  // rule or condition being tested
    pub kind: TestKind,          // Positive, Negative, Edge
    pub input: String,           // user input text
    pub comment: Option<String>,
}
```
Generated tests are invoked via editor code lenses to quickly validate specific rules.

## Prompt traces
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
Each step references IR node IDs so the debugger can highlight rule hits, breakpoint stops, and decision points. Trace data also powers timeline views, hit counters, and exports for regression analysis.
