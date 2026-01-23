# PromptTrace

The `PromptTrace` records the step-by-step execution of a prompt analysis session. Each trace captures the sequence of reasoning steps, which rules were evaluated, breakpoints hit, and partial answers produced.

## Rust Type Definitions

```rust
/// A complete execution trace for a prompt analysis session.
pub struct PromptTrace {
    /// Unique identifier for this trace session
    session_id: String,
    /// Ordered list of execution steps
    steps: Vec<TraceStep>,
    /// Whether the trace completed successfully
    completed: bool,
    /// Final synthesized answer (if completed)
    final_answer: Option<String>,
}

/// A single step in the execution trace.
pub struct TraceStep {
    /// Step index (0-based, sequential)
    index: u32,
    /// The kind of operation performed in this step
    kind: TraceStepKind,
    /// ISO 8601 timestamp when this step began
    timestamp: String,
    /// Node IDs of rules that were applied in this step
    rules_used: Vec<String>,
    /// Node IDs of rules that were evaluated but not applied
    rules_considered: Vec<String>,
    /// Node IDs of breakpoints that triggered in this step
    breakpoints_hit: Vec<String>,
    /// Human-readable explanation of what happened
    explanation: Option<String>,
    /// Intermediate answer produced at this step
    partial_answer: Option<String>,
}

/// Classification of a trace step.
pub enum TraceStepKind {
    /// Planning phase: determining which rules apply
    Plan,
    /// Execution phase: applying rules and generating output
    Execution,
    /// Breakpoint triggered: execution paused for inspection
    Breakpoint,
    /// Summary phase: synthesizing final answer
    Summary,
}
```

## Field Descriptions

### PromptTrace

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `session_id` | `String` | Yes | Unique session identifier (UUID v4) |
| `steps` | `Vec<TraceStep>` | Yes | Ordered execution steps |
| `completed` | `bool` | Yes | Whether execution finished |
| `final_answer` | `Option<String>` | No | Final answer if completed |

### TraceStep

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `index` | `u32` | Yes | Sequential step index (0-based) |
| `kind` | `TraceStepKind` | Yes | Step classification |
| `timestamp` | `String` | Yes | ISO 8601 timestamp |
| `rules_used` | `Vec<String>` | Yes | Applied rule node IDs |
| `rules_considered` | `Vec<String>` | Yes | Evaluated but unused rule node IDs |
| `breakpoints_hit` | `Vec<String>` | Yes | Triggered breakpoint node IDs |
| `explanation` | `Option<String>` | No | Human-readable explanation |
| `partial_answer` | `Option<String>` | No | Intermediate answer text |

### TraceStepKind

| Variant | Description | Typical Duration |
|---------|-------------|-----------------|
| `Plan` | Identifies applicable rules and conditions | Fast (< 1s) |
| `Execution` | Applies rules and generates partial output | Variable (1-30s) |
| `Breakpoint` | Pauses for user inspection or automated check | User-dependent |
| `Summary` | Synthesizes final answer from partial results | Moderate (2-10s) |

## Step Execution Order

A typical trace follows this pattern:

```
Plan -> Execution -> [Breakpoint] -> Execution -> ... -> Summary
```

```mermaid
graph LR
    A[Plan] --> B[Execution]
    B --> C{Breakpoint?}
    C -->|Yes| D[Breakpoint]
    D --> B
    C -->|No| E{More rules?}
    E -->|Yes| B
    E -->|No| F[Summary]
```

!!! info "Step Ordering"
    Steps are always ordered by their `index` field. The `timestamp` field may show concurrent operations in multi-threaded analysis, but the logical order follows `index`.

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PromptTrace",
  "type": "object",
  "required": ["session_id", "steps", "completed"],
  "properties": {
    "session_id": { "type": "string", "format": "uuid" },
    "steps": {
      "type": "array",
      "items": { "$ref": "#/definitions/TraceStep" }
    },
    "completed": { "type": "boolean" },
    "final_answer": { "type": "string" }
  },
  "definitions": {
    "TraceStep": {
      "type": "object",
      "required": ["index", "kind", "timestamp", "rules_used", "rules_considered", "breakpoints_hit"],
      "properties": {
        "index": { "type": "integer", "minimum": 0 },
        "kind": { "enum": ["plan", "execution", "breakpoint", "summary"] },
        "timestamp": { "type": "string", "format": "date-time" },
        "rules_used": {
          "type": "array",
          "items": { "type": "string" }
        },
        "rules_considered": {
          "type": "array",
          "items": { "type": "string" }
        },
        "breakpoints_hit": {
          "type": "array",
          "items": { "type": "string" }
        },
        "explanation": { "type": "string" },
        "partial_answer": { "type": "string" }
      }
    }
  }
}
```

## Example JSON

### Complete Trace (Successful)

```json
{
  "session_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "steps": [
    {
      "index": 0,
      "kind": "plan",
      "timestamp": "2024-12-15T10:30:00.000Z",
      "rules_used": [],
      "rules_considered": ["node_001", "node_002", "node_003", "node_004"],
      "breakpoints_hit": [],
      "explanation": "Evaluated 4 rules against input context. 2 rules matched: safety guardrail (node_002) and personalized response (node_004). Condition node_003 evaluated to true.",
      "partial_answer": null
    },
    {
      "index": 1,
      "kind": "execution",
      "timestamp": "2024-12-15T10:30:01.250Z",
      "rules_used": ["node_002"],
      "rules_considered": ["node_004"],
      "breakpoints_hit": [],
      "explanation": "Applied safety guardrail (priority 100). Input passed safety checks. Proceeding to next rule.",
      "partial_answer": "Input validated against safety policy. No violations detected."
    },
    {
      "index": 2,
      "kind": "breakpoint",
      "timestamp": "2024-12-15T10:30:02.100Z",
      "rules_used": [],
      "rules_considered": [],
      "breakpoints_hit": ["node_005"],
      "explanation": "Breakpoint hit at node_005 (line 14). Pausing for inspection.",
      "partial_answer": null
    },
    {
      "index": 3,
      "kind": "execution",
      "timestamp": "2024-12-15T10:30:05.500Z",
      "rules_used": ["node_004"],
      "rules_considered": [],
      "breakpoints_hit": [],
      "explanation": "Applied personalized response rule (priority 50). Generated response using user context.",
      "partial_answer": "Based on your preferences, here is a tailored recommendation..."
    },
    {
      "index": 4,
      "kind": "summary",
      "timestamp": "2024-12-15T10:30:07.800Z",
      "rules_used": [],
      "rules_considered": [],
      "breakpoints_hit": [],
      "explanation": "Synthesized final answer from 2 execution steps. All rules applied successfully.",
      "partial_answer": null
    }
  ],
  "completed": true,
  "final_answer": "Based on your preferences, here is a tailored recommendation that adheres to our safety guidelines..."
}
```

### Incomplete Trace (Timeout)

```json
{
  "session_id": "f9e8d7c6-b5a4-3210-fedc-ba0987654321",
  "steps": [
    {
      "index": 0,
      "kind": "plan",
      "timestamp": "2024-12-15T11:00:00.000Z",
      "rules_used": [],
      "rules_considered": ["node_001", "node_002", "node_003"],
      "breakpoints_hit": [],
      "explanation": "Evaluated 3 rules. All matched current context.",
      "partial_answer": null
    },
    {
      "index": 1,
      "kind": "execution",
      "timestamp": "2024-12-15T11:00:01.000Z",
      "rules_used": ["node_001"],
      "rules_considered": ["node_002", "node_003"],
      "breakpoints_hit": [],
      "explanation": "Applied first rule. Execution timed out during LLM inference.",
      "partial_answer": null
    }
  ],
  "completed": false,
  "final_answer": null
}
```

### Trace with Multiple Breakpoints

```json
{
  "session_id": "11223344-5566-7788-99aa-bbccddeeff00",
  "steps": [
    {
      "index": 0,
      "kind": "plan",
      "timestamp": "2024-12-15T14:00:00.000Z",
      "rules_used": [],
      "rules_considered": ["node_010", "node_011", "node_012"],
      "breakpoints_hit": [],
      "explanation": "Planning phase: identified 3 applicable rules.",
      "partial_answer": null
    },
    {
      "index": 1,
      "kind": "breakpoint",
      "timestamp": "2024-12-15T14:00:00.500Z",
      "rules_used": [],
      "rules_considered": [],
      "breakpoints_hit": ["bp_001"],
      "explanation": "Pre-execution breakpoint triggered. Inspect state before rule application.",
      "partial_answer": null
    },
    {
      "index": 2,
      "kind": "execution",
      "timestamp": "2024-12-15T14:00:03.000Z",
      "rules_used": ["node_010", "node_011"],
      "rules_considered": ["node_012"],
      "breakpoints_hit": [],
      "explanation": "Applied rules node_010 and node_011 concurrently.",
      "partial_answer": "Intermediate result from first batch of rules."
    },
    {
      "index": 3,
      "kind": "breakpoint",
      "timestamp": "2024-12-15T14:00:04.200Z",
      "rules_used": [],
      "rules_considered": [],
      "breakpoints_hit": ["bp_002"],
      "explanation": "Mid-execution breakpoint. Verify intermediate state.",
      "partial_answer": null
    },
    {
      "index": 4,
      "kind": "execution",
      "timestamp": "2024-12-15T14:00:08.000Z",
      "rules_used": ["node_012"],
      "rules_considered": [],
      "breakpoints_hit": [],
      "explanation": "Applied final rule node_012.",
      "partial_answer": "Final rule output appended."
    },
    {
      "index": 5,
      "kind": "summary",
      "timestamp": "2024-12-15T14:00:09.500Z",
      "rules_used": [],
      "rules_considered": [],
      "breakpoints_hit": [],
      "explanation": "All rules applied. Generating final summary.",
      "partial_answer": null
    }
  ],
  "completed": true,
  "final_answer": "Complete response incorporating all three rules with verified intermediate states."
}
```

## Usage Notes

!!! tip "Session ID"
    The `session_id` is a UUID v4 generated at the start of each trace session. Use it to correlate traces with [`Telemetry`](telemetry.md) metrics and cached results in [`CacheConfig`](cache-config.md).

!!! warning "Incomplete Traces"
    When `completed` is `false`, the trace was interrupted (timeout, error, or user cancellation). The `final_answer` will be `null`. Check the last step's `explanation` for the reason.

!!! note "Node ID References"
    The `rules_used`, `rules_considered`, and `breakpoints_hit` fields reference node IDs from the [`PromptIR`](prompt-ir.md). Ensure the IR is available when interpreting trace output.

### Timestamp Format

All timestamps use ISO 8601 format with millisecond precision in UTC:

```
YYYY-MM-DDTHH:MM:SS.mmmZ
```

Example: `2024-12-15T10:30:01.250Z`

### Performance Considerations

- Each `TraceStep` is emitted as it completes, enabling real-time streaming in the VS Code extension
- Steps are immutable once emitted; corrections appear as new steps
- The trace is cached according to [`CacheConfig.max_response_entries`](cache-config.md) for replay and comparison
