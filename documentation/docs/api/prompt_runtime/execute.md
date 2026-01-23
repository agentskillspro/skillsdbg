# execute() and execute_with_details()

The primary execution functions for running prompts through the PromptDbg runtime. These functions orchestrate template rendering, LLM communication, and debug breakpoint handling.

## execute()

Execute a prompt and return an execution trace.

### Signature

```rust
pub async fn execute(
    content: &str,
    ir: &PromptIR,
    provider_config: &ProviderConfig,
    debug_config: &DebugConfig,
) -> RuntimeResult<PromptTrace>
```

### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `content` | `&str` | The raw prompt template content |
| `ir` | `&PromptIR` | The parsed intermediate representation |
| `provider_config` | `&ProviderConfig` | LLM provider connection settings |
| `debug_config` | `&DebugConfig` | Debug settings (context, breakpoints, execution mode) |

### Returns

`RuntimeResult<PromptTrace>` -- The execution trace recording all steps, or a runtime error.

### Type Alias

```rust
pub type RuntimeResult<T> = Result<T, RuntimeError>;
```

### Behavior

1. **Render template** -- Substitutes variables from `debug_config.context` into the template
2. **Check breakpoints** -- If `stop_on_entry` is set, pauses immediately
3. **Evaluate rules** -- Determines which IR rules apply given the context
4. **Execute via provider** -- Sends the rendered prompt to the LLM (unless `template_only`)
5. **Record trace** -- Captures each step with timing, rules used, and partial results
6. **Handle breakpoints** -- Pauses at configured breakpoint locations

### Example

```rust
use prompt_runtime::{execute, DebugConfig};
use prompt_ir::{ProviderConfig, ProviderKind};
use serde_json::json;

let provider_config = ProviderConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    endpoint: None,
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    timeout_ms: Some(30000),
};

let debug_config = DebugConfig {
    context: json!({"user": "test", "role": "user"}),
    breakpoints: vec![],
    template_only: false,
    stop_on_entry: false,
};

let trace = execute(&content, &ir, &provider_config, &debug_config).await?;

assert!(trace.completed);
println!("Steps: {}", trace.steps.len());
println!("Answer: {:?}", trace.final_answer);
```

### Template-Only Mode

```rust
use prompt_runtime::{execute, DebugConfig};
use serde_json::json;

// Execute only template rendering (no LLM call)
let debug_config = DebugConfig {
    context: json!({"name": "Alice", "premium": true}),
    breakpoints: vec![],
    template_only: true, // Skip LLM execution
    stop_on_entry: false,
};

let trace = execute(&content, &ir, &provider_config, &debug_config).await?;
// trace.final_answer will be None (no LLM response)
// But the trace shows template rendering details
```

---

## execute_with_details()

Execute a prompt with full detail reporting, including render results and line mappings.

### Signature

```rust
pub async fn execute_with_details(
    content: &str,
    ir: &PromptIR,
    provider_config: &ProviderConfig,
    debug_config: &DebugConfig,
) -> RuntimeResult<ExecutionResult>
```

### Parameters

Same as [`execute()`](#execute).

### Returns

`RuntimeResult<ExecutionResult>` -- A comprehensive result including the trace, render details, LLM response, and line/node mappings.

### Example

```rust
use prompt_runtime::{execute_with_details, DebugConfig, BreakpointLocation};
use serde_json::json;

let debug_config = DebugConfig {
    context: json!({"user": "Alice", "role": "admin"}),
    breakpoints: vec![
        BreakpointLocation::at_line(5),
    ],
    template_only: false,
    stop_on_entry: false,
};

let result = execute_with_details(&content, &ir, &provider_config, &debug_config).await?;

// Access the trace
println!("Steps: {}", result.trace.steps.len());

// Access render details
println!("Variables used: {:?}", result.render_result.variables_used);
println!("Branches taken: {}", result.render_result.branches_taken.len());

// Access LLM response
if let Some(ref response) = result.llm_response {
    println!("LLM response: {}", response);
}

// Access line mappings
if let Some(node_id) = result.line_node_map.get(&5) {
    println!("Line 5 maps to node: {}", node_id);
}

// Check breakpoint hits
for hit in &result.breakpoints_hit {
    println!("Breakpoint at line {} hit at step {}",
        hit.location.line, hit.step_index);
}
```

---

## RuntimeError

Error types that can occur during prompt execution.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeError {
    TemplateErrorAt { line: u32, message: String },
    ProviderError(String),
    ConnectionError(String),
    Timeout,
    ConfigError(String),
    BreakpointHit { line: u32, node_id: Option<String> },
}
```

### Variants

| Variant | Description | Retryable |
|---------|-------------|-----------|
| `TemplateErrorAt { line, message }` | Template rendering failed at a specific line | No (fix template) |
| `ProviderError(String)` | LLM provider returned an error | Sometimes |
| `ConnectionError(String)` | Network connection failure | Yes |
| `Timeout` | Execution exceeded configured timeout | Yes (increase timeout) |
| `ConfigError(String)` | Invalid configuration | No (fix config) |
| `BreakpointHit { line, node_id }` | Execution paused at a breakpoint | N/A (intentional) |

!!! info "BreakpointHit"
    `RuntimeError::BreakpointHit` is not truly an error -- it signals that execution
    paused at a breakpoint. The DAP layer handles this by transitioning to the
    `Paused` state, allowing variable inspection and step commands.

### Error Handling Example

```rust
use prompt_runtime::{execute, RuntimeError};

match execute(&content, &ir, &config, &debug_config).await {
    Ok(trace) => {
        println!("Execution completed: {} steps", trace.steps.len());
    }
    Err(RuntimeError::TemplateErrorAt { line, message }) => {
        eprintln!("Template error at line {}: {}", line, message);
    }
    Err(RuntimeError::ProviderError(msg)) => {
        eprintln!("Provider error: {}", msg);
    }
    Err(RuntimeError::ConnectionError(msg)) => {
        eprintln!("Connection failed: {}", msg);
        // Could retry
    }
    Err(RuntimeError::Timeout) => {
        eprintln!("Execution timed out");
    }
    Err(RuntimeError::ConfigError(msg)) => {
        eprintln!("Configuration error: {}", msg);
    }
    Err(RuntimeError::BreakpointHit { line, node_id }) => {
        println!("Paused at breakpoint: line {}, node {:?}", line, node_id);
        // Inspect state, then continue or step
    }
}
```

### Converting from TemplateError

```rust
use prompt_template::TemplateError;
use prompt_runtime::RuntimeError;

impl From<TemplateError> for RuntimeError {
    fn from(err: TemplateError) -> Self {
        match err {
            TemplateError::ParseError { line, message } => {
                RuntimeError::TemplateErrorAt { line, message }
            }
            TemplateError::MissingVariable(var) => {
                RuntimeError::TemplateErrorAt {
                    line: 0,
                    message: format!("Missing variable: {}", var),
                }
            }
            other => {
                RuntimeError::TemplateErrorAt {
                    line: 0,
                    message: format!("{:?}", other),
                }
            }
        }
    }
}
```

## Related Types

- [`DebugConfig`](debug-config.md) -- Configuration for debug execution
- [`ExecutionResult`](debug-config.md#executionresult) -- Detailed execution output
- [`BreakpointLocation`](debug-config.md#breakpointlocation) -- Breakpoint specification
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Execution trace type
- [`RenderResult`](../prompt_template/render-result.md) -- Template rendering output
- [`ProviderClient`](provider-client.md) -- LLM provider abstraction
- [`Cache`](cache.md) -- Caching layer
