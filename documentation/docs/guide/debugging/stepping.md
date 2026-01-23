# Stepping & Controls

Once a debug session is paused -- whether at a breakpoint, on entry, or after an evaluate command -- you control execution flow using stepping commands. These let you navigate through the template and IR execution at your own pace.

## Controls Overview

| Control | Shortcut | Action |
|---------|----------|--------|
| **Continue** | ++f5++ | Resume execution until the next breakpoint |
| **Next** | ++f10++ | Step to the next IR node transition |
| **Evaluate** | Debug Console | Execute an ad-hoc expression or context change |
| **Stop** | ++shift+f5++ | Terminate the debug session |

---

## Continue

**Shortcut:** ++f5++

Continue resumes execution from the current pause point and runs until one of the following occurs:

- Another breakpoint is hit
- The execution completes (all IR nodes processed, LLM response received)
- An error is encountered

### Behavior

```
[Paused at line 5, node: conditional_2]
  > Continue (F5)
[Running...]
[Paused at line 12, node: interpolation_7]  -- next breakpoint hit
```

!!! tip "Skipping Sections"
    If you have multiple breakpoints but want to skip ahead to a later one, simply press ++f5++ repeatedly. Each press advances to the next breakpoint in execution order (not source order).

### CLI Usage

```bash
# In interactive CLI mode, type 'continue' or 'c'
promptdbg> continue
```

---

## Next

**Shortcut:** ++f10++

Next advances execution by exactly one IR node transition. Unlike continue, it does **not** require a breakpoint to pause -- it stops at every node boundary.

### What Constitutes a "Step"

Each step corresponds to a single IR node being processed:

1. **Variable interpolation** -- rendering a `{{variable}}` reference
2. **Conditional evaluation** -- entering or skipping an `{{#if}}` branch
3. **Loop iteration** -- one pass through an `{{#each}}` block
4. **Static text emission** -- a block of literal text being appended
5. **LLM invocation** -- the rendered prompt being sent (full mode only)

### Behavior

```
[Paused at line 1, node: text_1]
  > Next (F10)
[Paused at line 2, node: interpolation_2 (user_name)]
  > Next (F10)
[Paused at line 4, node: conditional_3]
  > Next (F10)
[Paused at line 5, node: conditional_3_true (branch taken: true)]
```

### Stepping Through Loops

When stepping through an `{{#each}}` block, each iteration is a separate step:

```
[Paused at node: loop_5, iteration 0, item: "apple"]
  > Next (F10)
[Paused at node: loop_5, iteration 1, item: "banana"]
  > Next (F10)
[Paused at node: loop_5, iteration 2, item: "cherry"]
  > Next (F10)
[Paused at node: text_6 (after loop)]
```

!!! note "Large Loops"
    For loops with many iterations, consider setting a conditional breakpoint inside the loop (e.g., `@index == 50`) rather than stepping through every iteration manually.

### CLI Usage

```bash
# In interactive CLI mode, type 'next' or 'n'
promptdbg> next
```

---

## Evaluate

The evaluate command lets you execute ad-hoc expressions or modify the debug context mid-session without restarting.

### Use Cases

- **Test a variable value** -- check what a variable resolves to at the current point
- **Change context** -- inject or override a variable to see how it affects rendering
- **Run expressions** -- evaluate condition expressions to test breakpoint logic

### Evaluating Expressions

=== "VS Code Debug Console"

    Type expressions directly in the Debug Console (++ctrl+shift+y++):

    ```
    > user_name
    "Alice"

    > items.length
    3

    > is_admin && retry_count > 0
    true
    ```

=== "CLI"

    ```bash
    # Evaluate a variable
    promptdbg> evaluate user_name
    "Alice"

    # Evaluate an expression
    promptdbg> evaluate items.length > 2
    true
    ```

### Changing Context Mid-Session

You can modify the template context during a paused session. The change takes effect for all subsequent rendering:

=== "VS Code Debug Console"

    ```
    > $set user_role "admin"
    Context updated: user_role = "admin"

    > $set retry_count 5
    Context updated: retry_count = 5
    ```

=== "CLI"

    ```bash
    promptdbg> set user_role "admin"
    Context updated: user_role = "admin"

    promptdbg> set retry_count 5
    Context updated: retry_count = 5
    ```

!!! warning "Context Changes Are Session-Scoped"
    Changes made via evaluate do not modify your context file on disk. They apply only to the current debug session. Restart the session to revert to the original context.

### Re-rendering After Changes

After changing context, you can re-render from the current point to see the effect:

```bash
promptdbg> set user_role "admin"
Context updated: user_role = "admin"

promptdbg> continue
[Re-rendering from node: conditional_3]
[Branch taken: true (was: false)]
[Paused at line 12, node: interpolation_7]
```

---

## Stop on Entry

The `stop_on_entry` option pauses execution immediately when the debug session starts, before any IR node is processed. This gives you a chance to inspect the initial context and set additional breakpoints before anything runs.

### Enabling Stop on Entry

=== "VS Code launch.json"

    ```json
    {
        "type": "promptdbg",
        "request": "launch",
        "name": "Debug Prompt",
        "program": "${file}",
        "stopOnEntry": true
    }
    ```

=== "CLI"

    ```bash
    promptdbg debug --stop-on-entry my_prompt.prompt
    ```

=== "Rust API"

    ```rust
    let config = DebugConfig {
        context: serde_json::json!({"key": "value"}),
        breakpoints: vec![],
        template_only: false,
        stop_on_entry: true,  // Pause before first node
    };
    ```

### What You See on Entry

When stopped on entry, the debugger pauses at a virtual "entry" node before the first template line:

```
[Session started]
[Stopped on entry]
[Context: {"user_name": "Alice", "role": "admin", "items": [...]}]
[Next node: text_1 (line 1)]

Ready. Use Next (F10) to step or Continue (F5) to run.
```

---

## How Stepping Works Across Trace Steps

In full debug mode, the execution produces `TraceStep` entries as it progresses. Stepping interacts with these trace steps as follows:

### Trace Step Phases

1. **Plan phase** -- the runtime plans which IR nodes to execute
2. **Execution phase** -- IR nodes are processed, template is rendered
3. **Breakpoint phase** -- a breakpoint was hit, execution is paused
4. **Summary phase** -- execution is complete, results are aggregated

### Stepping and Phases

- ++f10++ (**Next**) moves within the Execution phase, one node at a time.
- ++f5++ (**Continue**) can jump across phases -- from one Execution phase through Plan into another Execution phase.
- When the LLM is invoked (in full mode), stepping pauses while waiting for the response. The next step after LLM invocation is a Summary phase step.

```
TraceStep 0: Plan      -- "Preparing template rendering"
TraceStep 1: Execution -- node: text_1
TraceStep 2: Execution -- node: interpolation_2 ← you are here (F10)
TraceStep 3: Execution -- node: conditional_3
TraceStep 4: Breakpoint -- breakpoint hit at line 5
TraceStep 5: Execution -- node: text_4 (after continue)
TraceStep 6: Summary   -- "Template rendered, sending to LLM"
TraceStep 7: Execution -- LLM response received
TraceStep 8: Summary   -- "Session complete"
```

---

## Control Flow Diagram

```
    [Session Start]
         │
         ▼
   ┌─stop_on_entry?─┐
   │  Yes            │ No
   ▼                 ▼
[Paused]      [First Node]
   │                 │
   │    ┌────────────┘
   ▼    ▼
[Processing Node]──────────────┐
   │                           │
   ├─ Breakpoint hit? ──Yes──► [Paused]
   │                              │
   │                    ┌─────────┤
   │                    ▼         ▼
   │              [Continue]   [Next]
   │                    │         │
   │                    ▼         ▼
   │              [Next BP]  [Next Node]
   │                    │         │
   ├────────────────────┘─────────┘
   │
   ├─ More nodes? ──Yes──► [Processing Node]
   │
   ▼ No
[LLM Invocation] (full mode only)
   │
   ▼
[Session Complete]
```

---

## Tips

1. **Start with ++f5++ (Continue)** to get a high-level view using breakpoints, then switch to ++f10++ (Next) when you need to understand specific node transitions.
2. **Use stop-on-entry** when you are unsure where to place breakpoints -- inspect the initial state, then decide.
3. **Evaluate before continuing** to test hypotheses about variable values without restarting the session.
4. **Watch the trace timeline** (in VS Code) as you step -- each step creates a new entry, helping you understand the overall flow.
