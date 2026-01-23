# PromptTrace, TraceStep, and TraceStepKind

Trace types for recording and inspecting prompt execution. A `PromptTrace` captures the entire execution history, from initial planning through breakpoints to the final answer.

## PromptTrace

The top-level trace record for a prompt execution session.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTrace {
    pub session_id: String,
    pub steps: Vec<TraceStep>,
    pub completed: bool,
    pub final_answer: Option<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `session_id` | `String` | Unique identifier for this execution session |
| `steps` | `Vec<TraceStep>` | Ordered list of execution steps |
| `completed` | `bool` | Whether execution finished (vs. stopped at breakpoint) |
| `final_answer` | `Option<String>` | The final LLM response, if execution completed |

### Example

```rust
use prompt_ir::{PromptTrace, TraceStep, TraceStepKind};

let trace = PromptTrace {
    session_id: "session-abc123".to_string(),
    steps: vec![
        TraceStep {
            index: 0,
            kind: TraceStepKind::Plan,
            timestamp: 1700000000,
            rules_used: vec!["rule-safety".to_string()],
            rules_considered: vec!["rule-safety".to_string(), "rule-format".to_string()],
            breakpoints_hit: vec![],
            explanation: Some("Planning execution with safety rule".to_string()),
            partial_answer: None,
        },
        TraceStep {
            index: 1,
            kind: TraceStepKind::Execution,
            timestamp: 1700000001,
            rules_used: vec!["rule-safety".to_string()],
            rules_considered: vec!["rule-safety".to_string()],
            breakpoints_hit: vec![],
            explanation: Some("Executing with applied rules".to_string()),
            partial_answer: Some("The answer is...".to_string()),
        },
    ],
    completed: true,
    final_answer: Some("The answer is 42.".to_string()),
};

// Inspect the trace
println!("Session: {}", trace.session_id);
println!("Steps: {}", trace.steps.len());
println!("Completed: {}", trace.completed);
```

---

## TraceStep

A single step in the execution trace, representing one phase of the prompt execution lifecycle.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceStep {
    pub index: usize,
    pub kind: TraceStepKind,
    pub timestamp: u64,
    pub rules_used: Vec<String>,
    pub rules_considered: Vec<String>,
    pub breakpoints_hit: Vec<String>,
    pub explanation: Option<String>,
    pub partial_answer: Option<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `index` | `usize` | Zero-based step index within the trace |
| `kind` | [`TraceStepKind`](#tracestepkind) | The type of execution step |
| `timestamp` | `u64` | Unix timestamp (seconds) when this step occurred |
| `rules_used` | `Vec<String>` | IDs of rules that were actively applied in this step |
| `rules_considered` | `Vec<String>` | IDs of all rules evaluated (superset of `rules_used`) |
| `breakpoints_hit` | `Vec<String>` | IDs of breakpoint nodes triggered at this step |
| `explanation` | `Option<String>` | Human-readable explanation of what happened |
| `partial_answer` | `Option<String>` | Intermediate answer produced at this step (if any) |

### Example

```rust
use prompt_ir::{TraceStep, TraceStepKind};

let step = TraceStep {
    index: 2,
    kind: TraceStepKind::Breakpoint,
    timestamp: 1700000002,
    rules_used: vec!["rule-1".to_string()],
    rules_considered: vec!["rule-1".to_string(), "rule-2".to_string()],
    breakpoints_hit: vec!["bp-line-10".to_string()],
    explanation: Some("Paused at breakpoint on line 10".to_string()),
    partial_answer: Some("Partial response so far...".to_string()),
};

if !step.breakpoints_hit.is_empty() {
    println!("Breakpoint hit at step {}", step.index);
}
```

!!! info "Rules Considered vs. Used"
    - `rules_considered` includes all rules that were evaluated for applicability.
    - `rules_used` is a subset: only rules whose conditions matched and were applied.
    This distinction helps debug why certain rules did or did not fire.

---

## TraceStepKind

Enumeration of execution step types.

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TraceStepKind {
    Plan,
    Execution,
    Breakpoint,
    Summary,
}
```

### Variants

| Variant | Description |
|---------|-------------|
| `Plan` | Initial planning phase: evaluating which rules apply and how to structure execution |
| `Execution` | Active execution: the LLM is processing the prompt with applied rules |
| `Breakpoint` | Execution paused at a breakpoint; variables and state are inspectable |
| `Summary` | Final summary step: consolidating results and producing the final answer |

### Execution Flow

A typical execution trace follows this pattern:

```
Plan -> Execution -> [Breakpoint -> Execution]* -> Summary
```

```rust
use prompt_ir::TraceStepKind;

let kind = TraceStepKind::Execution;

match kind {
    TraceStepKind::Plan => {
        // First step: determine applicable rules
    }
    TraceStepKind::Execution => {
        // Active LLM processing
    }
    TraceStepKind::Breakpoint => {
        // Paused -- inspect state
    }
    TraceStepKind::Summary => {
        // Final consolidation
    }
}
```

## Working with Traces

### Filtering Steps by Kind

```rust
let breakpoint_steps: Vec<&TraceStep> = trace.steps
    .iter()
    .filter(|s| s.kind == TraceStepKind::Breakpoint)
    .collect();

println!("Hit {} breakpoints during execution", breakpoint_steps.len());
```

### Checking Rule Coverage

```rust
use std::collections::HashSet;

let all_rules_used: HashSet<&str> = trace.steps
    .iter()
    .flat_map(|s| s.rules_used.iter().map(|r| r.as_str()))
    .collect();

println!("Total unique rules applied: {}", all_rules_used.len());
```

### Inspecting Partial Answers

```rust
for step in &trace.steps {
    if let Some(ref partial) = step.partial_answer {
        println!("Step {}: {}", step.index, &partial[..partial.len().min(50)]);
    }
}
```

## Related Types

- [`PromptIR`](prompt-ir.md) -- The IR that was executed to produce the trace
- [`execute()`](../prompt_runtime/execute.md) -- Function that produces a `PromptTrace`
- [`DebugConfig`](../prompt_runtime/debug-config.md) -- Configuration that controls breakpoints
- [`DebugSession`](../prompt_dap/index.md) -- DAP session that uses traces
