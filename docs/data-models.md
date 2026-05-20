# Data Models

> **Deeper reference:** see the full [Data Models section](../documentation/docs/models/index.md) on the MkDocs site for individual schemas (PromptIR, ProviderConfig, AnalysisConfig, PromptTrace, Diagnostics, CacheConfig, Telemetry) plus JSON examples. This file is the quick in-repo snapshot.

PromptDbg shares structured data across crates via `prompt_ir`. This guide documents the primary types and how they are used by the language server, runtime, and UI.

## Provider configuration
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderKind {
    OpenAI,
    Anthropic,
    CustomHttp,
    Local,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub provider: ProviderKind,
    pub model: String,            // e.g. "gpt-4"
    pub endpoint: Option<String>, // override or OpenAPI-like spec
    pub api_key: Option<String>,  // literal key or env var name
    pub timeout_ms: u64,
}
```

**Example JSON:**
```json
{
  "provider": "OpenAI",
  "model": "gpt-4",
  "endpoint": null,
  "api_key": "OPENAI_API_KEY",
  "timeout_ms": 30000
}
```
Resolution order: debug launch config → per-file annotations → workspace `promptdbg.toml` → editor settings → **auto-detection from environment variables**. The daemon validates this struct before launching a debug session.

**Auto-detection:** If no explicit config is provided, PromptDbg checks for `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, etc. and uses sensible defaults.

After validation, the runtime injects `ProviderConfig` into a `ProviderClient` implementation (e.g., OpenAI, Anthropic, CustomHttp, Local). Because every adapter conforms to the same trait signature, higher layers stay vendor-neutral and developers can switch providers by editing configuration rather than code.

## Analysis configuration

The analysis provider (used for IR generation, linting, tests) has its own configuration:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub provider: ProviderKind,
    pub model: String,
    pub api_key: Option<String>,      // Literal key
    pub api_key_env: Option<String>,  // Or env var name
    pub endpoint: Option<String>,
    pub temperature: f32,             // Usually 0 for deterministic output
    pub timeout_ms: u64,
}
```

**Example JSON:**
```json
{
  "provider": "OpenAI",
  "model": "gpt-4o-mini",
  "api_key": null,
  "api_key_env": "OPENAI_API_KEY",
  "endpoint": null,
  "temperature": 0,
  "timeout_ms": 10000
}
```

If `AnalysisConfig` is not provided, it inherits from `ProviderConfig` (using the same provider/model for both runtime and analysis).

## Prompt IR
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptIR {
    pub uri: String,
    pub version: i32,
    pub nodes: Vec<IRNode>,
    pub meta: Option<IRMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRNode {
    pub id: String,      // "RULE:STYLE_CASUAL"
    pub kind: IRKind,    // Rule, Condition, Breakpoint, Section, Directive
    pub label: Option<String>,
    pub range: TextRange,
    pub meta: IRNodeMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IRKind {
    Rule,
    Condition,
    Breakpoint,
    Section,
    Directive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextRange {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRNodeMeta {
    pub category: Option<String>,      // e.g. "style", "safety"
    pub triggers: Vec<String>,         // e.g. ["topic:A", "topic:B"]
    pub condition_ref: Option<String>, // for breakpoints
    pub priority: Option<i32>,
    pub inferred: bool,                // true when SLM inferred node
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRMeta {
    pub parser_version: String,
    pub confidence: f32,
    pub engine: String,          // "slm", "regex", etc.
    pub warnings: Vec<String>,
}
```

**Example JSON:**
```json
{
  "uri": "file:///workspace/system.prompt.rtpl",
  "version": 1,
  "nodes": [
    {
      "id": "RULE:STYLE_CASUAL",
      "kind": "Rule",
      "label": "Use casual tone",
      "range": { "start_line": 5, "start_col": 0, "end_line": 5, "end_col": 45 },
      "meta": {
        "category": "style",
        "triggers": ["topic:greeting"],
        "condition_ref": null,
        "priority": 1,
        "inferred": false
      }
    }
  ],
  "meta": {
    "parser_version": "0.1.0",
    "confidence": 0.95,
    "engine": "slm",
    "warnings": []
  }
}
```

The SLM maintains deterministic node IDs and records metadata for UI confidence indicators. The language server caches `PromptIR` keyed by URI and document version.

## Diagnostics
```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptDiagnostic {
    pub message: String,
    pub range: TextRange,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,         // e.g. "prompt/conflict-rule"
}
```

Diagnostics originate from both the template parser and the SLM (`lint`). The LSP server maps them to `textDocument/publishDiagnostics`.

## Suggested breakpoints
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedBreakpoint {
    pub node_id: String,      // rule or condition ID
    pub reason: String,       // e.g. "Edge-case check"
    pub confidence: f32,
}
```

These suggestions appear via code lenses or inline decorations and can be turned into active breakpoints through the debugger UI.

## Generated tests
```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum TestKind {
    Positive,
    Negative,
    Edge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedTestCase {
    pub id: String,
    pub target_node_id: String,  // rule or condition being tested
    pub kind: TestKind,
    pub input: String,           // user input text
    pub comment: Option<String>,
}
```

Generated tests are invoked via editor code lenses to quickly validate specific rules.

## Lint autofixes

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedFix {
    pub title: String,           // e.g. "Add missing category"
    pub diagnostic_code: String, // e.g. "prompt/missing-category"
    pub edits: Vec<TextEdit>,
    pub is_preferred: bool,      // Show as primary fix option
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEdit {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub new_text: String,
}
```

**Example JSON:**
```json
{
  "title": "Add missing category annotation",
  "diagnostic_code": "prompt/missing-category",
  "edits": [
    {
      "start_line": 5,
      "start_col": 0,
      "end_line": 5,
      "end_col": 35,
      "new_text": "// @rule RULE:GREETING category=style"
    }
  ],
  "is_preferred": true
}
```

Suggested fixes are generated by `prompt_slm::suggest_fixes` and can be applied via `promptdbg fix --apply` or through editor code actions.

## Prompt traces
```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum TraceStepKind {
    Plan,
    Execution,
    Breakpoint,
    Summary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTrace {
    pub session_id: String,
    pub steps: Vec<TraceStep>,
    pub completed: bool,
    pub final_answer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceStep {
    pub index: u32,
    pub kind: TraceStepKind,
    pub timestamp: String,
    pub rules_used: Vec<String>,
    pub rules_considered: Vec<String>,
    pub breakpoints_hit: Vec<String>,
    pub explanation: Option<String>,
    pub partial_answer: Option<String>,
}
```

**Example JSON:**
```json
{
  "session_id": "sess_abc123",
  "steps": [
    {
      "index": 0,
      "kind": "Plan",
      "timestamp": "2025-01-15T10:30:00Z",
      "rules_used": [],
      "rules_considered": ["RULE:STYLE_CASUAL", "RULE:SAFETY_CHECK"],
      "breakpoints_hit": [],
      "explanation": "Analyzing user input for applicable rules",
      "partial_answer": null
    },
    {
      "index": 1,
      "kind": "Execution",
      "timestamp": "2025-01-15T10:30:01Z",
      "rules_used": ["RULE:STYLE_CASUAL"],
      "rules_considered": [],
      "breakpoints_hit": [],
      "explanation": "Applied casual tone rule",
      "partial_answer": "Hey there! "
    }
  ],
  "completed": true,
  "final_answer": "Hey there! How can I help you today?"
}
```

Each step references IR node IDs so the debugger can highlight rule hits, breakpoint stops, and decision points. Trace data also powers timeline views, hit counters, and exports for regression analysis.

## Cache configuration

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub max_ir_entries: usize,        // Max IR cache entries (default: 1000)
    pub max_response_entries: usize,  // Max response cache entries (default: 500)
    pub ir_ttl_secs: u64,             // IR cache TTL in seconds (default: 3600)
    pub response_ttl_secs: u64,       // Response cache TTL (default: 300)
    pub persist_path: Option<String>, // Optional disk persistence path
}
```

**Example JSON:**
```json
{
  "max_ir_entries": 1000,
  "max_response_entries": 500,
  "ir_ttl_secs": 3600,
  "response_ttl_secs": 300,
  "persist_path": "/tmp/promptdbg-cache"
}
```

The cache uses content-addressed keys (SHA-256 hashes) and LRU eviction when limits are reached.

## Telemetry metrics

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateMetrics {
    pub render_count: u64,
    pub success_count: u64,
    pub error_count: u64,
    pub avg_render_time_ms: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderMetrics {
    pub request_count: u64,
    pub success_count: u64,
    pub error_count: u64,
    pub avg_latency_ms: f64,
    pub errors_by_kind: HashMap<String, u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LintMetrics {
    pub total_diagnostics: u64,
    pub by_severity: HashMap<String, u64>,
    pub by_code: HashMap<String, u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BreakpointMetrics {
    pub total_hits: u64,
    pub hits_per_node: HashMap<String, u64>,
    pub breakpoints_per_session: f64,
}
```

Metrics are collected by `MetricsCollector` and exposed via the `promptdbg metrics` CLI command.

## See also

- [Architecture Guide](architecture.md) – How these types flow through the system
- [Analysis Prompts](analysis-prompts.md) – Prompts that generate these data structures
- [Getting Started](getting-started.md) – Using PromptDbg with these models
- [Provider Configuration](providers.md) – `ProviderConfig` usage examples
- [Contributing](contributing.md) – Adding new data types
