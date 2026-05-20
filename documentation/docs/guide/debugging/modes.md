# Debug Modes

PromptDbg offers multiple debugging modes so you can choose the right level of execution for your task. Whether you want a quick variable check or a full LLM-traced session, there is a mode that fits.

## Template-Only Mode

Template-only mode renders your prompt template with the provided context but **never calls an LLM**. This is the fastest way to verify that your template logic is correct.

### What It Does

- Compiles the template into IR nodes
- Evaluates conditionals, loops, and variable interpolation
- Reports which branches were taken and which variables were accessed
- Returns the fully rendered prompt string

### When to Use It

- Verifying variable interpolation produces the expected output
- Testing conditional branches with different context values
- Iterating on template structure without spending API tokens
- CI pipelines that validate template correctness

### What You Can Inspect

- **Rendered output** -- the final string that *would* be sent to the LLM
- **Variable accesses** -- every variable referenced during rendering
- **Branches taken** -- which conditional paths were followed
- **Breakpoint hits** -- any breakpoints encountered during template evaluation

```rust
let config = DebugConfig {
    context: serde_json::json!({
        "user_name": "Alice",
        "role": "admin"
    }),
    breakpoints: vec![],
    template_only: true,  // No LLM calls
    stop_on_entry: false,
};
```

### CLI Usage

```bash
# Render template without calling LLM
promptdbg debug --template-only my_prompt.prompt

# With context file
promptdbg debug --template-only --context vars.json my_prompt.prompt
```

---

## Full Debug Mode

Full debug mode executes the entire pipeline: template rendering, IR compilation, and LLM execution. It produces a complete `PromptTrace` with step-by-step records of every phase.

### What It Does

- Renders the template (same as template-only)
- Compiles and walks the IR node graph
- Sends the rendered prompt to the configured LLM provider
- Records a `PromptTrace` with all `TraceStep` entries
- Pauses at breakpoints and supports stepping controls

### When to Use It

- Debugging unexpected LLM responses
- Understanding which rules and heuristics were applied
- Investigating why a particular branch or partial answer was produced
- Comparing traces across prompt iterations

### What You Can Inspect

Everything from template-only mode, plus:

- **Trace steps** -- Plan, Execution, Breakpoint, and Summary phases
- **Rules used / considered** -- which optimization rules fired
- **LLM response** -- the raw response from the provider
- **Partial answers** -- intermediate answers at each trace step
- **Final answer** -- the completed response after all steps

```rust
let config = DebugConfig {
    context: serde_json::json!({
        "user_name": "Alice",
        "role": "admin"
    }),
    breakpoints: vec![
        BreakpointLocation {
            line: 5,
            condition: None,
            node_id: None,
        }
    ],
    template_only: false,  // Full execution
    stop_on_entry: true,   // Pause before first node
};
```

---

## Dry Run Mode

Dry run mode is a variant of template-only that emphasizes showing **exactly what would be sent** to the LLM, formatted as the provider expects it.

!!! tip "Dry Run vs Template-Only"
    Template-only mode focuses on variable inspection and branch analysis. Dry run mode focuses on the final payload shape -- headers, token counts, and message formatting included.

### Use Cases

- Reviewing the exact API payload before committing to a call
- Estimating token usage without incurring costs
- Validating that provider-specific formatting (chat vs completion) is correct

```bash
# Show what would be sent to the LLM
promptdbg debug --dry-run my_prompt.prompt
```

---

## Mode Comparison

| Feature | Template-Only | Full Debug | Dry Run |
|---------|:------------:|:----------:|:-------:|
| **LLM Calls** | No | Yes | No |
| **Variable Inspection** | Yes | Yes | Yes |
| **Traces** | No | Yes | No |
| **Breakpoints** | Template-level | Template + IR | No |
| **Rendered Output** | Yes | Yes | Yes |
| **LLM Response** | No | Yes | No |
| **Token Estimation** | No | No | Yes |
| **Stepping Controls** | Limited | Full | No |

---

## Selecting a Mode

=== "CLI"

    Use command-line flags to select the mode:

    ```bash
    # Template-only mode
    promptdbg debug --template-only prompt.prompt

    # Full debug mode (default)
    promptdbg debug prompt.prompt

    # Dry run mode
    promptdbg debug --dry-run prompt.prompt

    # Full debug with stop-on-entry
    promptdbg debug --stop-on-entry prompt.prompt
    ```

=== "VS Code"

    Use the mode selector in the debug panel:

    1. Open the Debug view (++ctrl+shift+d++)
    2. Click the mode dropdown at the top of the debug toolbar
    3. Select **Template Only**, **Full Debug**, or **Dry Run**
    4. Press ++f5++ to start the session

    Alternatively, set the mode in your `launch.json`:

    ```json
    {
        "type": "promptdbg",
        "request": "launch",
        "name": "Debug Prompt (Template Only)",
        "program": "${file}",
        "templateOnly": true,
        "context": "${workspaceFolder}/test_context.json"
    }
    ```

=== "DebugConfig (Rust API)"

    ```rust
    use promptdbg::{DebugConfig, BreakpointLocation};

    let config = DebugConfig {
        context: serde_json::json!({"key": "value"}),
        breakpoints: vec![],
        template_only: true,   // false for full debug
        stop_on_entry: false,
    };
    ```

---

## Configuration Reference

The `DebugConfig` struct controls all mode behavior:

| Field | Type | Description |
|-------|------|-------------|
| `context` | `serde_json::Value` | JSON context passed to the template renderer |
| `breakpoints` | `Vec<BreakpointLocation>` | List of breakpoint locations to pause at |
| `template_only` | `bool` | When `true`, skip LLM execution entirely |
| `stop_on_entry` | `bool` | When `true`, pause before the first IR node |

!!! warning "Full Mode Requires a Provider"
    Full debug mode will fail if no LLM provider is configured. Ensure your provider settings are correct before starting a full debug session. See [Providers](../providers/index.md) for configuration details.
