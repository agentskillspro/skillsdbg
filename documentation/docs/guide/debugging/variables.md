# Variable Inspection

The Variables panel is your window into the runtime state of a prompt during debugging. It shows every variable in scope, which branches were taken, what the rendered output looks like, and how the template accessed its context.

## Variables Panel

When a debug session is paused (at a breakpoint, on entry, or after a step), the Variables panel displays the current scope organized into logical groups.

### Panel Layout in VS Code

```
┌─────────────────────────────────────────────┐
│ VARIABLES                                     │
├─────────────────────────────────────────────┤
│ ▼ Context                                     │
│     user_name: "Alice"                        │
│     user_role: "admin"                        │
│     retry_count: 2                            │
│   ▼ items: Array(3)                           │
│       0: "apple"                              │
│       1: "banana"                             │
│       2: "cherry"                             │
│                                               │
│ ▼ Template State                              │
│     rendered_length: 342                      │
│     current_node: "conditional_3"             │
│     current_line: 5                           │
│                                               │
│ ▼ Variable Accesses                           │
│     user_name: accessed (line 1)              │
│     user_role: accessed (line 4, condition)   │
│     items: not yet accessed                   │
│                                               │
│ ▼ Branches Taken                              │
│     conditional_3: true (line 4-7)            │
│     conditional_9: pending (line 14)          │
└─────────────────────────────────────────────┘
```

### Variable Groups

| Group | Contents |
|-------|----------|
| **Context** | The JSON context values passed to the template |
| **Template State** | Current rendering position, node, and output length |
| **Variable Accesses** | Which variables have been read and where |
| **Branches Taken** | Which conditional paths were followed |

---

## Template Variables from RenderResult

The `RenderResult` structure captures all variable-related information produced during template rendering:

```rust
pub struct RenderResult {
    /// The fully rendered output string
    pub output: String,
    /// Every variable access that occurred during rendering
    pub variable_accesses: Vec<VariableAccess>,
    /// Which conditional branches were taken
    pub branches_taken: Vec<BranchDecision>,
    /// The final context state after rendering
    pub final_context: serde_json::Value,
}
```

### Accessing RenderResult in CLI

```bash
# Show render result with variable details
promptdbg debug --template-only --show-variables my_prompt.prompt
```

```
Rendered output (342 chars):
  "You are a helpful assistant for Alice. You have elevated permissions..."

Variable accesses:
  - user_name (line 1, interpolation)
  - user_role (line 4, condition)
  - items (line 10, loop source)
  - items.* (lines 11-13, loop body, 3 iterations)

Branches taken:
  - conditional_3 (line 4): TRUE (user_role == "admin")
  - conditional_9 (line 14): FALSE (retry_count > 5)
```

---

## Variable Accesses Tracking

PromptDbg records every time a variable is read during template rendering. This is critical for understanding which context values actually influence the output.

### What Gets Tracked

| Access Type | Example | Tracked Information |
|-------------|---------|-------------------|
| **Interpolation** | `{{user_name}}` | Variable name, line, resolved value |
| **Condition** | `{{#if is_admin}}` | Variable name, line, boolean result |
| **Loop source** | `{{#each items}}` | Variable name, line, iteration count |
| **Loop body** | `{{this.name}}` | Path, line, per-iteration values |
| **Nested access** | `{{user.address.city}}` | Full path, line, resolved value |

### Identifying Unused Variables

Variables present in the context but never accessed are flagged:

```
Variable accesses:
  - user_name: accessed (line 1)
  - user_role: accessed (line 4)
  - items: accessed (line 10)
  - debug_mode: NOT ACCESSED          ← potential dead context
  - legacy_flag: NOT ACCESSED          ← potential dead context
```

!!! tip "Cleaning Up Context"
    Unused variables add noise to your context and consume tokens when included in the prompt. Use the variable access report to identify and remove unnecessary context fields.

### Inspecting Access Details

Click a variable access in the panel to see its full resolution chain:

```
Variable: user.address.city
  Path resolution:
    user → { "name": "Alice", "address": { "city": "Portland", "state": "OR" } }
    user.address → { "city": "Portland", "state": "OR" }
    user.address.city → "Portland"
  Accessed at: line 8 (interpolation)
  Rendered as: "Portland"
```

---

## Branches Taken Information

The `branches_taken` data shows which conditional paths were followed during rendering. This is essential for understanding template coverage.

### Branch Decision Details

Each branch decision records:

- **Node ID** -- which conditional IR node made the decision
- **Line range** -- the source lines covered by the conditional block
- **Condition** -- the expression that was evaluated
- **Result** -- `true` (entered the block) or `false` (skipped or entered `else`)
- **Variables involved** -- which context values influenced the decision

### Example

```handlebars
{{#if is_admin}}                    ← Branch: TRUE
  Admin section content
{{else if is_moderator}}            ← Branch: not evaluated (first was true)
  Moderator section content
{{else}}                            ← Branch: not taken
  Standard user content
{{/if}}
```

Variables panel shows:

```
Branches Taken:
  conditional_3:
    condition: is_admin
    result: TRUE
    line range: 4-12
    variables: { is_admin: true }

  conditional_3_else_if:
    condition: is_moderator
    result: SKIPPED (prior branch taken)
    line range: 6-8
```

### Branch Coverage

After a debug session, you can see overall branch coverage:

```bash
promptdbg debug --template-only --coverage my_prompt.prompt
```

```
Branch coverage: 3/5 (60%)
  ✓ conditional_3 (line 4): evaluated TRUE
  ✓ conditional_9 (line 14): evaluated FALSE
  ✓ conditional_12 (line 20): evaluated TRUE
  ✗ conditional_3_else_if (line 6): never evaluated
  ✗ conditional_15 (line 25): never reached
```

!!! info "Improving Coverage"
    To cover all branches, run multiple debug sessions with different context values. The `--coverage` flag aggregates results across sessions when given multiple context files.

---

## Inspecting Rendered Output at Breakpoints

When paused at a breakpoint, you can inspect the rendered output accumulated so far.

### Partial Render View

=== "VS Code"

    The **Rendered Output** panel shows the prompt as it has been built up to the current point:

    ```
    ┌─────────────────────────────────────────────┐
    │ RENDERED OUTPUT (partial - 342/847 chars)     │
    ├─────────────────────────────────────────────┤
    │ You are a helpful assistant for Alice.        │
    │ You have elevated permissions and can modify  │
    │ system settings.                              │
    │                                               │
    │ ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ │
    │ (remaining template not yet rendered)         │
    └─────────────────────────────────────────────┘
    ```

=== "CLI"

    ```bash
    # When paused, use 'render' to see current output
    promptdbg> render

    --- Rendered output (342/847 chars) ---
    You are a helpful assistant for Alice.
    You have elevated permissions and can modify system settings.

    --- End of rendered output ---
    ```

### Comparing Across Breakpoints

If you have multiple breakpoints, you can see how the output grows:

```
Breakpoint 1 (line 2):  "You are a helpful assistant for Alice."
Breakpoint 2 (line 7):  "You are a helpful assistant for Alice.\nYou have elevated..."
Breakpoint 3 (line 15): "You are a helpful assistant for Alice.\nYou have elevated...\n\nItems:\n- apple\n- banana..."
```

---

## Mid-Session Context Changes via Evaluate

The evaluate command (see [Stepping & Controls](stepping.md)) lets you modify variables during a paused session and observe the effect on subsequent rendering.

### Workflow

1. Pause at a breakpoint
2. Inspect current variables
3. Change a variable via evaluate
4. Continue or step to see the new rendering path

### Example Session

```
[Paused at line 4, node: conditional_3]
Variables:
  user_role: "standard"
  is_admin: false

> $set user_role "admin"
Context updated: user_role = "admin"

> $set is_admin true
Context updated: is_admin = true

> next
[Paused at line 5, node: conditional_3_true]
  Branch changed: was FALSE, now TRUE
  Rendered: "You have elevated permissions..."
```

!!! warning "Re-evaluation Scope"
    Context changes via evaluate affect all *subsequent* rendering. Content already rendered before the change is not re-processed unless you explicitly use a re-render command.

### Watching Variables

In VS Code, you can add variables to the **Watch** panel to track their values as you step:

1. Open the Watch panel in the Debug sidebar
2. Click the `+` button
3. Type a variable name or expression (e.g., `items.length`, `user_role == "admin"`)
4. The watch updates automatically at each step or breakpoint

### Variable Modification History

The Variables panel tracks changes made during the session:

```
Context (modified):
  user_name: "Alice"
  user_role: "admin"              ← modified (was: "standard")
  is_admin: true                  ← modified (was: false)
  retry_count: 2
```

---

## Tips

1. **Check variable accesses early** -- variables that are never accessed may indicate dead context or template bugs.
2. **Use branch coverage** across multiple context files to ensure all template paths are exercised.
3. **Compare partial renders** at successive breakpoints to pinpoint where output diverges from expectations.
4. **Modify variables mid-session** to test "what if" scenarios without restarting or changing your context file.
5. **Watch compound expressions** (e.g., `items.length > 0 && is_admin`) to understand complex conditional behavior at a glance.
