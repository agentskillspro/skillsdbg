# Crate Dependency Graph

PromptDbg is organized as a Rust workspace containing 9 crates. This page documents the dependency relationships, compilation order, and public exports of each crate.

## Dependency Graph

```mermaid
graph TD
    promptdbg["promptdbg<br/>(binary crate)"]
    prompt_lsp["prompt_lsp"]
    prompt_dap["prompt_dap"]
    prompt_runtime["prompt_runtime"]
    prompt_slm["prompt_slm"]
    prompt_template["prompt_template"]
    prompt_config["prompt_config"]
    prompt_ir["prompt_ir"]
    prompt_tests["prompt_tests<br/>(dev-only)"]

    promptdbg --> prompt_lsp
    promptdbg --> prompt_dap
    promptdbg --> prompt_config
    promptdbg --> prompt_runtime

    prompt_lsp --> prompt_ir
    prompt_lsp --> prompt_slm
    prompt_lsp --> prompt_template
    prompt_lsp --> prompt_config
    prompt_lsp --> prompt_runtime

    prompt_dap --> prompt_ir
    prompt_dap --> prompt_runtime
    prompt_dap --> prompt_config

    prompt_runtime --> prompt_ir
    prompt_runtime --> prompt_config
    prompt_runtime --> prompt_template

    prompt_slm --> prompt_ir
    prompt_slm --> prompt_config

    prompt_template --> prompt_ir
    prompt_template --> prompt_config

    prompt_tests --> promptdbg
    prompt_tests --> prompt_ir
    prompt_tests --> prompt_config
    prompt_tests --> prompt_runtime
    prompt_tests --> prompt_lsp
    prompt_tests --> prompt_dap

    style promptdbg fill:#4a9eff,color:#fff
    style prompt_tests fill:#888,color:#fff
    style prompt_ir fill:#2ecc71,color:#fff
    style prompt_config fill:#2ecc71,color:#fff
```

!!! note "Graph Legend"
    - **Blue**: Binary crate (the final executable)
    - **Green**: Foundation crates (depended upon by most others)
    - **Grey**: Test-only crate (not included in release builds)

## Compilation Order

Due to the dependency relationships, crates compile in the following order (leaves first):

| Order | Crate | Reason |
|-------|-------|--------|
| 1 | `prompt_ir` | No internal dependencies -- defines core data structures |
| 2 | `prompt_config` | Depends only on `prompt_ir` for config-referenced IR types |
| 3 | `prompt_template` | Depends on `prompt_ir` and `prompt_config` |
| 4 | `prompt_slm` | Depends on `prompt_ir` and `prompt_config` |
| 5 | `prompt_runtime` | Depends on `prompt_ir`, `prompt_config`, and `prompt_template` |
| 6 | `prompt_lsp` | Depends on most core crates |
| 7 | `prompt_dap` | Depends on `prompt_ir`, `prompt_runtime`, and `prompt_config` |
| 8 | `promptdbg` | Top-level binary -- depends on LSP, DAP, config, and runtime |
| 9 | `prompt_tests` | Dev-dependency on all crates -- compiled only for `cargo test` |

!!! tip "Parallel Compilation"
    Crates at the same dependency depth compile in parallel. For example, `prompt_template` and `prompt_slm` have no dependency on each other and compile concurrently once their shared dependencies are ready.

## Crate Exports

### `prompt_ir`

The intermediate representation crate defines the canonical data structures for parsed prompts.

```rust
// Core IR types
pub struct IrTree { /* ... */ }
pub struct IrNode { /* ... */ }
pub enum NodeKind {
    Text,
    Variable,
    Conditional,
    Loop,
    ProviderCall,
    Comment,
    Metadata,
}
pub struct Span {
    pub start: Position,
    pub end: Position,
}
pub struct Position {
    pub line: u32,
    pub character: u32,
}

// Content addressing
pub fn content_hash(source: &str) -> ContentHash;
pub struct ContentHash([u8; 32]);
```

### `prompt_config`

Configuration loading, validation, and access.

```rust
// Configuration types
pub struct WorkspaceConfig { /* ... */ }
pub struct ProviderConfig {
    pub name: String,
    pub api_base: Url,
    pub model: String,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f64>,
}
pub struct CacheConfig {
    pub max_entries: usize,
    pub ttl_seconds: u64,
    pub disk_path: Option<PathBuf>,
}

// Loading
pub fn load_config(workspace_root: &Path) -> Result<WorkspaceConfig, ConfigError>;
pub fn validate_config(config: &WorkspaceConfig) -> Vec<ConfigDiagnostic>;

// Error types
pub enum ConfigError {
    ConfigMissingField { field: String, path: PathBuf },
    ConfigInvalidValue { field: String, value: String, expected: String },
}
```

### `prompt_template`

Template expansion engine.

```rust
// Template operations
pub fn expand(ir: &IrTree, variables: &VariableMap) -> Result<ExpandedPrompt, TemplateError>;
pub fn validate_template(ir: &IrTree) -> Vec<TemplateDiagnostic>;

// Types
pub struct VariableMap(HashMap<String, Value>);
pub struct ExpandedPrompt {
    pub text: String,
    pub source_map: Vec<SourceMapping>,
}

// Error types
pub enum TemplateError {
    TemplateParseError { message: String, span: Span },
    UndefinedVariable { name: String, span: Span },
    TypeMismatch { expected: String, got: String, span: Span },
}
```

### `prompt_slm`

Small Language Model client for semantic parsing.

```rust
// SLM client
pub struct SlmClient { /* ... */ }
impl SlmClient {
    pub async fn new(config: &WorkspaceConfig) -> Result<Self, SlmConnectionError>;
    pub async fn parse(&self, source: &str) -> Result<IrTree, SlmError>;
    pub async fn health_check(&self) -> bool;
}

// Fallback
pub fn regex_parse(source: &str) -> IrTree;

// Error types
pub enum SlmError {
    SlmConnectionError { url: Url, cause: String },
    SlmParseError { message: String },
    SlmTimeout { elapsed: Duration },
}
```

### `prompt_runtime`

Prompt execution engine and trace collection.

```rust
// Runtime
pub struct Runtime { /* ... */ }
impl Runtime {
    pub async fn new(config: &WorkspaceConfig) -> Result<Self, RuntimeError>;
    pub async fn execute(&self, prompt: &ExpandedPrompt) -> Result<Trace, RuntimeError>;
    pub async fn execute_node(&self, node: &IrNode, ctx: &mut ExecContext) -> Result<NodeResult, RuntimeError>;
}

// Trace types
pub struct Trace {
    pub id: TraceId,
    pub entries: Vec<TraceEntry>,
    pub total_tokens: TokenCount,
    pub total_latency: Duration,
}
pub struct TraceEntry {
    pub node_id: NodeId,
    pub request: ProviderRequest,
    pub response: ProviderResponse,
    pub latency: Duration,
    pub tokens: TokenCount,
}

// Error types
pub enum RuntimeError {
    ProviderAuthError { provider: String, hint: String },
    ProviderTimeoutError { provider: String, elapsed: Duration },
    ProviderRateLimitError { provider: String, retry_after: Option<Duration> },
}
```

### `prompt_lsp`

Language Server Protocol implementation.

```rust
// Server
pub struct PromptLanguageServer { /* ... */ }
impl PromptLanguageServer {
    pub fn new(config: WorkspaceConfig) -> Self;
    pub async fn run(self, stdin: Stdin, stdout: Stdout) -> Result<(), LspError>;
}

// Custom methods
pub const PROMPT_EXECUTE: &str = "prompt/execute";
pub const PROMPT_ANALYZE: &str = "prompt/analyze";
pub const PROMPT_CACHE_STATUS: &str = "prompt/cacheStatus";

// Capabilities
pub fn server_capabilities() -> ServerCapabilities;
```

### `prompt_dap`

Debug Adapter Protocol implementation.

```rust
// Server
pub struct PromptDebugAdapter { /* ... */ }
impl PromptDebugAdapter {
    pub fn new(config: WorkspaceConfig) -> Self;
    pub async fn run(self, stdin: Stdin, stdout: Stdout) -> Result<(), DapError>;
}

// Breakpoint management
pub struct BreakpointManager { /* ... */ }
impl BreakpointManager {
    pub fn set_breakpoints(&mut self, source: &Path, lines: &[u32]) -> Vec<VerifiedBreakpoint>;
    pub fn check(&self, node: &IrNode) -> bool;
}
```

### `promptdbg`

Binary crate -- the CLI entry point.

```rust
// CLI commands
pub enum Command {
    Lsp,                    // Start LSP server
    Dap,                    // Start DAP server
    Run { file: PathBuf },  // Execute a prompt file
    Analyze { file: PathBuf, model: Option<String> },
    Cache { subcommand: CacheCommand },
    Config { subcommand: ConfigCommand },
}

fn main() -> Result<(), Box<dyn Error>>;
```

### `prompt_tests`

Integration test crate (dev-dependency only).

```rust
// Test utilities
pub fn mock_provider() -> MockProvider;
pub fn mock_slm() -> MockSlm;
pub fn sample_prompt(name: &str) -> String;
pub fn assert_ir_matches(ir: &IrTree, expected: &str);

// Integration test modules
mod lsp_integration;
mod dap_integration;
mod runtime_integration;
mod template_integration;
mod cache_integration;
```

## External Dependencies

Each crate pulls in specific external dependencies based on its responsibilities:

```mermaid
graph LR
    subgraph External["External Crates"]
        tokio["tokio"]
        tower_lsp["tower-lsp"]
        reqwest["reqwest"]
        serde["serde"]
        clap["clap"]
        tracing["tracing"]
        sha2["sha2"]
        lru["lru"]
    end

    prompt_lsp --> tower_lsp
    prompt_lsp --> tokio
    prompt_lsp --> tracing

    prompt_dap --> tokio
    prompt_dap --> tracing

    prompt_runtime --> reqwest
    prompt_runtime --> tokio
    prompt_runtime --> tracing

    prompt_slm --> reqwest
    prompt_slm --> tokio

    prompt_config --> serde
    prompt_config --> tracing

    prompt_ir --> serde
    prompt_ir --> sha2

    prompt_template --> tracing

    promptdbg --> clap
    promptdbg --> tokio
    promptdbg --> tracing

    style tokio fill:#e74c3c,color:#fff
    style tower_lsp fill:#e74c3c,color:#fff
    style reqwest fill:#e74c3c,color:#fff
    style serde fill:#e74c3c,color:#fff
    style clap fill:#e74c3c,color:#fff
    style tracing fill:#e74c3c,color:#fff
    style sha2 fill:#e74c3c,color:#fff
    style lru fill:#e74c3c,color:#fff
```

!!! info "Minimal Dependency Surface"
    Each crate only depends on the external libraries it directly uses. For example, `prompt_ir` does not depend on `tokio` because it contains no async code -- it is a pure data structure crate. This keeps compile times low and makes the dependency audit surface small.
