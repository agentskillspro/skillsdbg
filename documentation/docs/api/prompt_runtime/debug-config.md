# DebugConfig, BreakpointLocation, BreakpointHit, and ExecutionResult

Configuration and result types for debug execution of prompts.

## DebugConfig

Configuration controlling how a prompt is executed in debug mode.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugConfig {
    pub context: serde_json::Value,
    pub breakpoints: Vec<BreakpointLocation>,
    pub template_only: bool,
    pub stop_on_entry: bool,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `context` | `serde_json::Value` | JSON object providing template variable values |
| `breakpoints` | `Vec<BreakpointLocation>` | List of breakpoint locations to pause at |
| `template_only` | `bool` | If `true`, only render the template without calling the LLM |
| `stop_on_entry` | `bool` | If `true`, pause immediately before any execution |

### Example

```rust
use prompt_runtime::{DebugConfig, BreakpointLocation};
use serde_json::json;

let config = DebugConfig {
    context: json!({
        "user_name": "Alice",
        "user_role": "admin",
        "features": ["search", "analytics", "export"]
    }),
    breakpoints: vec![
        BreakpointLocation::at_line(10),
        BreakpointLocation::at_line(20).with_condition("user_role == \"admin\""),
        BreakpointLocation::at_line(30).with_node("rule-safety"),
    ],
    template_only: false,
    stop_on_entry: false,
};
```

### Execution Modes

| `template_only` | `stop_on_entry` | Behavior |
|-----------------|-----------------|----------|
| `false` | `false` | Full execution with breakpoints |
| `true` | `false` | Template rendering only (no LLM) |
| `false` | `true` | Pause immediately, then full execution |
| `true` | `true` | Pause immediately, then template only |

---

## BreakpointLocation

Specifies where a breakpoint should be placed in the source document.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakpointLocation {
    pub line: u32,
    pub condition: Option<String>,
    pub node_id: Option<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `line` | `u32` | Zero-based line number for the breakpoint |
| `condition` | `Option<String>` | Optional conditional expression (breakpoint only hits when `true`) |
| `node_id` | `Option<String>` | Optional IR node ID to associate with this breakpoint |

### Constructor Methods

#### `at_line`

Create a breakpoint at a specific line.

```rust
impl BreakpointLocation {
    pub fn at_line(line: u32) -> Self;
}
```

**Example:**

```rust
use prompt_runtime::BreakpointLocation;

let bp = BreakpointLocation::at_line(15);
assert_eq!(bp.line, 15);
assert!(bp.condition.is_none());
assert!(bp.node_id.is_none());
```

---

#### `with_condition`

Add a conditional expression to the breakpoint. The breakpoint only triggers when the condition evaluates to `true`.

```rust
impl BreakpointLocation {
    pub fn with_condition(self, condition: impl Into<String>) -> Self;
}
```

**Example:**

```rust
use prompt_runtime::BreakpointLocation;

let bp = BreakpointLocation::at_line(10)
    .with_condition("user_role == \"admin\"");

assert_eq!(bp.condition, Some("user_role == \"admin\"".to_string()));
```

---

#### `with_node`

Associate the breakpoint with a specific IR node ID.

```rust
impl BreakpointLocation {
    pub fn with_node(self, node_id: impl Into<String>) -> Self;
}
```

**Example:**

```rust
use prompt_runtime::BreakpointLocation;

let bp = BreakpointLocation::at_line(10)
    .with_node("rule-safety")
    .with_condition("score < 0.5");

assert_eq!(bp.node_id, Some("rule-safety".to_string()));
assert_eq!(bp.condition, Some("score < 0.5".to_string()));
```

### Builder Pattern

All builder methods can be chained:

```rust
use prompt_runtime::BreakpointLocation;

let bp = BreakpointLocation::at_line(25)
    .with_node("cond-auth")
    .with_condition("authenticated == false");
```

---

## ExecutionResult

Comprehensive result from `execute_with_details()`, containing the trace, render output, LLM response, and source mappings.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub trace: PromptTrace,
    pub render_result: RenderResult,
    pub llm_response: Option<String>,
    pub node_line_map: HashMap<String, u32>,
    pub line_node_map: HashMap<u32, String>,
    pub breakpoints_hit: Vec<BreakpointHit>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `trace` | [`PromptTrace`](../prompt_ir/prompt-trace.md) | The execution trace with all steps |
| `render_result` | [`RenderResult`](../prompt_template/render-result.md) | Template rendering output and tracing |
| `llm_response` | `Option<String>` | Raw LLM response (None if `template_only`) |
| `node_line_map` | `HashMap<String, u32>` | Maps node IDs to their starting line numbers |
| `line_node_map` | `HashMap<u32, String>` | Maps line numbers to the node ID at that line |
| `breakpoints_hit` | `Vec<BreakpointHit>` | All breakpoints that were triggered |

### Example

```rust
use prompt_runtime::execute_with_details;

let result = execute_with_details(&content, &ir, &config, &debug_config).await?;

// Inspect rendered output
println!("Rendered template:\n{}", result.render_result.output);

// Check if LLM was called
if let Some(ref response) = result.llm_response {
    println!("LLM responded: {}", &response[..100.min(response.len())]);
}

// Navigate between lines and nodes
for (node_id, line) in &result.node_line_map {
    println!("Node '{}' starts at line {}", node_id, line);
}

// Inspect breakpoint hits
for hit in &result.breakpoints_hit {
    println!("Breakpoint hit: line {}, step {}", hit.location.line, hit.step_index);
    for (var, val) in &hit.variables {
        println!("  {} = {}", var, val);
    }
}
```

---

## BreakpointHit

Information about a breakpoint that was triggered during execution.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakpointHit {
    pub location: BreakpointLocation,
    pub step_index: usize,
    pub variables: HashMap<String, String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `location` | [`BreakpointLocation`](#breakpointlocation) | The breakpoint specification that was triggered |
| `step_index` | `usize` | Index of the trace step where the breakpoint hit |
| `variables` | `HashMap<String, String>` | Snapshot of all visible variables at the breakpoint |

### Example

```rust
use prompt_runtime::BreakpointHit;

// After execution, inspect breakpoint hits
for hit in &result.breakpoints_hit {
    println!("--- Breakpoint at line {} ---", hit.location.line);
    println!("Step index: {}", hit.step_index);
    println!("Variables:");
    for (name, value) in &hit.variables {
        println!("  {} = {}", name, value);
    }
    if let Some(ref node_id) = hit.location.node_id {
        println!("Associated node: {}", node_id);
    }
}
```

### Variable Inspection

The `variables` map contains all template variables visible at the breakpoint location:

```rust
// Check a specific variable at a breakpoint
if let Some(hit) = result.breakpoints_hit.first() {
    if let Some(role) = hit.variables.get("user_role") {
        println!("User role at breakpoint: {}", role);
    }
}
```

## Full Workflow Example

```rust
use prompt_runtime::{execute_with_details, DebugConfig, BreakpointLocation};
use prompt_ir::{ProviderConfig, ProviderKind};
use serde_json::json;

// Set up provider
let provider_config = ProviderConfig {
    provider: ProviderKind::OpenAI,
    model: Some("gpt-4".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("OPENAI_API_KEY".to_string()),
    timeout_ms: Some(30000),
};

// Set up debugging with breakpoints
let debug_config = DebugConfig {
    context: json!({
        "user_name": "Alice",
        "user_role": "moderator",
        "premium": true,
        "tools": ["search", "moderate"]
    }),
    breakpoints: vec![
        // Break at the role check
        BreakpointLocation::at_line(8)
            .with_node("cond-role-check"),
        // Break at safety rule only for non-admin
        BreakpointLocation::at_line(15)
            .with_condition("user_role != \"admin\""),
    ],
    template_only: false,
    stop_on_entry: false,
};

// Execute
let result = execute_with_details(
    &content, &ir, &provider_config, &debug_config
).await?;

// Analyze results
println!("Execution {}",
    if result.trace.completed { "completed" } else { "paused at breakpoint" });
println!("Template variables used: {:?}", result.render_result.variables_used);
println!("Branches evaluated: {}", result.render_result.branches_taken.len());
println!("Breakpoints hit: {}", result.breakpoints_hit.len());
```

## Related Types

- [`execute()`](execute.md) -- Simpler execution returning only the trace
- [`execute_with_details()`](execute.md#execute_with_details) -- Full execution with details
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Execution trace
- [`RenderResult`](../prompt_template/render-result.md) -- Template rendering details
- [`SuggestedBreakpoint`](../prompt_ir/suggested-breakpoint.md) -- AI-suggested breakpoints
- [`DebugSession`](../prompt_dap/index.md) -- DAP session using these types
