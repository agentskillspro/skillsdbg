# Trace Timeline

Every full debug session produces a `PromptTrace` -- a structured record of every step the runtime took from plan through completion. The trace timeline is your primary tool for understanding *what happened* and *why*.

## What Traces Contain

A `PromptTrace` captures the complete lifecycle of a debug session:

```rust
pub struct PromptTrace {
    /// Unique identifier for this debug session
    pub session_id: String,
    /// Ordered list of steps taken during execution
    pub steps: Vec<TraceStep>,
    /// Whether the execution completed successfully
    pub completed: bool,
    /// The final answer after all steps (if completed)
    pub final_answer: Option<String>,
}
```

Each trace is composed of individual `TraceStep` entries that record granular details about every phase of execution.

---

## The TraceStep Structure

```rust
pub struct TraceStep {
    /// Zero-based index of this step in the trace
    pub index: usize,
    /// The kind of step (Plan, Execution, Breakpoint, Summary)
    pub kind: TraceStepKind,
    /// When this step occurred
    pub timestamp: DateTime<Utc>,
    /// Rules that were applied during this step
    pub rules_used: Vec<String>,
    /// Rules that were considered but not applied
    pub rules_considered: Vec<String>,
    /// Breakpoints that were hit during this step
    pub breakpoints_hit: Vec<BreakpointHit>,
    /// Human-readable explanation of what happened
    pub explanation: String,
    /// The partial answer at this point in execution
    pub partial_answer: Option<String>,
}
```

---

## Step Kinds

Each `TraceStep` has a `kind` that describes its role in the execution lifecycle:

### Plan

The runtime is preparing execution -- determining which IR nodes to process, in what order, and with what optimization rules.

```json
{
    "index": 0,
    "kind": "Plan",
    "explanation": "Planning template rendering: 12 IR nodes, 3 conditionals, 1 loop",
    "rules_considered": ["dead_branch_elimination", "constant_folding", "loop_unrolling"],
    "rules_used": ["dead_branch_elimination", "constant_folding"]
}
```

### Execution

An IR node is being processed. This is the most common step kind and represents actual template rendering or LLM interaction.

```json
{
    "index": 3,
    "kind": "Execution",
    "explanation": "Rendering conditional_3: branch 'true' taken (is_admin == true)",
    "rules_used": [],
    "partial_answer": "You are a helpful assistant for Alice.\nYou have elevated permissions..."
}
```

### Breakpoint

Execution was paused because a breakpoint was hit. The step includes the `BreakpointHit` details.

```json
{
    "index": 4,
    "kind": "Breakpoint",
    "explanation": "Breakpoint hit at line 5 (node: conditional_3_true)",
    "breakpoints_hit": [
        {
            "location": { "line": 5, "condition": null, "node_id": "conditional_3_true" },
            "step_index": 4,
            "variables": { "user_name": "Alice", "is_admin": true }
        }
    ]
}
```

### Summary

A phase of execution has completed. Summary steps mark transitions between major phases (template rendering complete, LLM response received, session finished).

```json
{
    "index": 8,
    "kind": "Summary",
    "explanation": "Template rendering complete. Rendered 847 characters. Sending to LLM.",
    "partial_answer": "You are a helpful assistant for Alice..."
}
```

---

## Reading Trace Data

### Rules Used vs. Rules Considered

The `rules_used` and `rules_considered` fields give insight into the optimization decisions the runtime made:

- **rules_considered** -- all optimization rules that *could* apply to this step
- **rules_used** -- the subset that were actually applied

!!! example "Understanding Rule Decisions"
    If `dead_branch_elimination` appears in `rules_considered` but not `rules_used`, it means the runtime evaluated whether any branches could be statically eliminated but found none. If it appears in `rules_used`, at least one branch was removed from the IR before rendering.

Common rules include:

| Rule | Description |
|------|-------------|
| `dead_branch_elimination` | Remove branches whose conditions are statically false |
| `constant_folding` | Pre-compute expressions with known values |
| `loop_unrolling` | Expand small loops with known iteration counts |
| `whitespace_normalization` | Collapse excessive whitespace in rendered output |
| `token_budget_trimming` | Truncate content to fit provider token limits |

### Breakpoints Hit

The `breakpoints_hit` field on each step tells you which breakpoints (if any) triggered at that point. A single step can hit multiple breakpoints if they are on the same IR node.

### Partial Answers

The `partial_answer` field shows the accumulated rendered output up to that step. This is invaluable for understanding how the prompt is built incrementally:

```
Step 0 (Plan):     partial_answer: null
Step 1 (Exec):     partial_answer: "You are a helpful"
Step 2 (Exec):     partial_answer: "You are a helpful assistant for Alice."
Step 3 (Exec):     partial_answer: "You are a helpful assistant for Alice.\nYou have elevated..."
...
Step 8 (Summary):  partial_answer: [full rendered prompt]
```

---

## Trace Timeline Panel in VS Code

The Trace Timeline panel provides a visual representation of the trace during and after a debug session.

### Opening the Panel

- Open via the command palette: ++ctrl+shift+p++ then type "PromptDbg: Show Trace Timeline"
- Or click the timeline icon in the debug toolbar during an active session

### Panel Layout

```
┌─────────────────────────────────────────────────────┐
│ Trace Timeline                        [Export] [Clear]│
├─────────────────────────────────────────────────────┤
│                                                       │
│  ● Step 0  Plan       "Planning template rendering"  │
│  ● Step 1  Execution  "Rendering text_1"             │
│  ● Step 2  Execution  "Interpolating user_name"      │
│  ● Step 3  Execution  "Evaluating conditional_3"     │
│  ◉ Step 4  Breakpoint "Hit at line 5"          ← you │
│  ○ Step 5  Execution  (pending)                      │
│  ○ Step 6  Summary    (pending)                      │
│                                                       │
├─────────────────────────────────────────────────────┤
│ Details: Step 4                                       │
│ Kind: Breakpoint                                      │
│ Time: 2024-01-15T10:32:45.123Z                       │
│ Rules: none                                           │
│ Variables: { user_name: "Alice", is_admin: true }    │
│ Partial: "You are a helpful assistant for Alice..."   │
└─────────────────────────────────────────────────────┘
```

### Step Icons

| Icon | Meaning |
|:----:|---------|
| `●` | Completed step |
| `◉` | Current step (paused here) |
| `○` | Pending step (not yet reached) |
| `⚠` | Step with warnings or unverified breakpoints |

### Clicking Steps to Navigate Source

Click any completed step in the timeline to:

1. **Highlight the source line** -- the editor jumps to the template line associated with that step's IR node.
2. **Show the partial render** -- the rendered output up to that point appears in the output panel.
3. **Display variables** -- the Variables panel updates to show the scope at that step.

!!! tip "Post-Session Navigation"
    The trace timeline remains available after a session ends. You can click through steps to replay the execution history without re-running the debugger.

---

## Exporting Traces

Traces can be exported for regression analysis, team review, or integration with CI pipelines.

### Export Formats

=== "JSON"

    Full structured export with all fields:

    ```bash
    # CLI export
    promptdbg debug --format json --output trace.json my_prompt.prompt

    # VS Code: Click "Export" in the Trace Timeline panel
    ```

    ```json
    {
        "session_id": "dbg_20240115_103245_abc123",
        "steps": [
            {
                "index": 0,
                "kind": "Plan",
                "timestamp": "2024-01-15T10:32:45.001Z",
                "rules_used": ["dead_branch_elimination"],
                "rules_considered": ["dead_branch_elimination", "constant_folding"],
                "breakpoints_hit": [],
                "explanation": "Planning template rendering",
                "partial_answer": null
            }
        ],
        "completed": true,
        "final_answer": "Based on your admin permissions..."
    }
    ```

=== "Summary"

    Condensed human-readable output:

    ```bash
    promptdbg debug --format summary my_prompt.prompt
    ```

    ```
    Session: dbg_20240115_103245_abc123
    Status: Completed
    Steps: 9 (2 Plan, 5 Execution, 1 Breakpoint, 1 Summary)
    Rules applied: dead_branch_elimination, constant_folding
    Breakpoints hit: 1 (line 5)
    Final answer: "Based on your admin permissions..." (truncated)
    ```

### CLI Trace Output

The `--format json` flag outputs the full trace to stdout or a file:

```bash
# Output to stdout
promptdbg debug --format json my_prompt.prompt

# Output to file
promptdbg debug --format json --output traces/run_001.json my_prompt.prompt

# Pipe to jq for exploration
promptdbg debug --format json my_prompt.prompt | jq '.steps[] | select(.kind == "Breakpoint")'
```

### Using Traces for Regression Analysis

Exported traces enable powerful regression workflows:

1. **Baseline capture** -- export a trace for the current "known-good" prompt behavior
2. **Compare after changes** -- re-run and compare traces after template modifications
3. **Diff detection** -- identify which steps changed, what rules fired differently, or where branches diverged

```bash
# Capture baseline
promptdbg debug --format json --output baseline.json my_prompt.prompt

# After changes, capture new trace
promptdbg debug --format json --output modified.json my_prompt.prompt

# Compare (using promptdbg diff or external tools)
promptdbg trace diff baseline.json modified.json
```

!!! info "Trace Stability"
    Timestamps and session IDs will differ between runs. The `promptdbg trace diff` command normalizes these fields before comparison, focusing on structural and content differences.

---

## The ExecutionResult

The top-level result of a debug session wraps the trace along with other outputs:

```rust
pub struct ExecutionResult {
    /// The complete trace of the session
    pub trace: PromptTrace,
    /// The rendered template output
    pub render_result: RenderResult,
    /// The LLM response (if full mode)
    pub llm_response: Option<String>,
    /// Mapping from IR node IDs to template lines
    pub node_line_map: HashMap<String, usize>,
    /// Mapping from template lines to IR node IDs
    pub line_node_map: HashMap<usize, Vec<String>>,
    /// All breakpoints that were hit during the session
    pub breakpoints_hit: Vec<BreakpointHit>,
}
```

The `node_line_map` and `line_node_map` fields are bidirectional mappings that power the source navigation features -- clicking a trace step jumps to the right line because the runtime knows which node maps to which line and vice versa.

---

## Best Practices

1. **Export traces early** when investigating issues -- they capture ephemeral state that is lost when the session ends.
2. **Use step kinds as filters** when analyzing large traces: `jq '.steps[] | select(.kind == "Breakpoint")'`.
3. **Compare `rules_considered` vs `rules_used`** to understand optimization decisions that may affect output.
4. **Watch `partial_answer` progression** to pinpoint exactly where the rendered prompt diverges from expectations.
5. **Store baseline traces in version control** alongside your templates for regression testing.
