# Breakpoints

Breakpoints let you pause template evaluation at specific points during a debug session. The PromptDbg debugger supports standard VS Code breakpoint features including conditional breakpoints and logpoints.

---

## Setting Breakpoints

### Gutter Click

Click in the editor gutter (left margin) next to a line number to set a breakpoint. A red dot appears to indicate the breakpoint is active.

Valid breakpoint locations:

- `// @rule` annotation lines
- `// @condition` annotation lines
- `// @breakpoint` annotation lines
- `{% if ... %}` block statements
- `{% for ... %}` block statements
- `{{ expression }}` lines

!!! note "Invalid Locations"
    Breakpoints cannot be set on:

    - Empty lines
    - Plain text content (non-template lines)
    - `// @provider`, `// @model` metadata annotations
    - `{# comment #}` lines

### Keyboard Shortcut

Place your cursor on a valid line and press ++f9++ to toggle a breakpoint.

### Via Command Palette

1. Press ++ctrl+shift+p++
2. Type "Debug: Toggle Breakpoint"
3. Breakpoint is toggled at the current cursor position

---

## Breakpoint Types

### Standard Breakpoints

Pause execution when the line is reached:

```
// @rule greet_user          <- Breakpoint here pauses before rule evaluation
{{ greeting_message }}       <- Breakpoint here pauses before expression output
{% if user.is_premium %}     <- Breakpoint here pauses before condition check
```

### Conditional Breakpoints

Pause only when a condition is met. Right-click a breakpoint and select "Edit Condition":

| Condition | Pauses When |
|-----------|-------------|
| `user.name == "Alice"` | User name is Alice |
| `loop.index > 5` | Loop iteration exceeds 5 |
| `response.length > 100` | LLM response is long |
| `provider == "openai"` | Using OpenAI provider |

!!! tip "Setting a Conditional Breakpoint"
    1. Right-click in the gutter where you want the breakpoint
    2. Select **"Add Conditional Breakpoint..."**
    3. Enter the condition expression
    4. Press ++enter++

    The breakpoint dot displays a `=` icon to indicate it is conditional.

### Hit Count Breakpoints

Pause after a breakpoint has been hit a certain number of times. Useful for loops:

| Expression | Behavior |
|-----------|----------|
| `5` | Break on the 5th hit |
| `> 10` | Break after 10 hits |
| `% 3` | Break every 3rd hit |

To set a hit count:

1. Right-click in the gutter
2. Select **"Add Conditional Breakpoint..."**
3. Change the dropdown from "Expression" to **"Hit Count"**
4. Enter the hit count expression

### Logpoints

Logpoints log a message to the Debug Console without pausing execution. They appear as diamond-shaped icons in the gutter.

```
// Logpoint message: "Processing rule: {rule_name}, user: {user.name}"
```

To set a logpoint:

1. Right-click in the gutter
2. Select **"Add Logpoint..."**
3. Enter the message (use `{expression}` for interpolation)
4. Press ++enter++

!!! example "Logpoint Output"
    ```
    Debug Console:
    > Processing rule: greet_user, user: Alice
    > Processing rule: format_response, user: Alice
    > Processing rule: greet_user, user: Bob
    ```

---

## Verification State

Breakpoints go through verification when a debug session starts:

| State | Icon | Meaning |
|-------|------|---------|
| Unverified | :material-circle-outline: Grey | No active debug session |
| Verified | :material-circle:{ style="color: red" } Red | Confirmed valid by debugger |
| Invalid | :material-circle:{ style="color: grey" } Grey (hollow) | Location not valid for breaking |

!!! warning "Unverified Breakpoints"
    If a breakpoint remains unverified after starting a debug session, it means the debugger could not map the breakpoint to a valid evaluation point. This typically happens when:

    - The breakpoint is on a plain text line
    - The template file has changed since setting the breakpoint
    - The line is in a section that is never evaluated

---

## Breakpoints View

The Breakpoints view in the Debug sidebar lists all breakpoints across your workspace:

```
BREAKPOINTS
  [x] template.prompt.rtpl:5    // @rule main
  [x] template.prompt.rtpl:12   {% if user.is_new %}
  [ ] template.prompt.rtpl:20   {{ response }}         (disabled)
  [x] helper.prompt.rtpl:3      // @rule format
```

### Breakpoint Actions

| Action | How | Effect |
|--------|-----|--------|
| Enable/Disable | Checkbox toggle | Keep breakpoint but skip it |
| Remove | Click `x` or press ++delete++ | Delete the breakpoint |
| Edit Condition | Double-click | Modify condition/hit count |
| Go to Location | Click file:line | Navigate to the breakpoint |

### Bulk Operations

Right-click in the Breakpoints view header for bulk actions:

- **Enable All Breakpoints**
- **Disable All Breakpoints**
- **Remove All Breakpoints**
- **Reapply All Breakpoints** -- Re-verify all breakpoints

---

## Breakpoint Behavior During Evaluation

When a breakpoint is hit, the debugger:

1. Pauses template evaluation
2. Highlights the current line in the editor
3. Updates the Variables view with the current state
4. Updates the Call Stack view
5. Adds an entry to the Trace Panel timeline

### Evaluation Order

Breakpoints fire in template evaluation order:

```
// @rule main                    <- Hit 1st (if breakpoint set)
// @condition user.exists        <- Hit 2nd
{% if user.exists %}             <- Hit 3rd
  // @rule greet                 <- Hit 4th
  Hello, {{ user.name }}         <- Hit 5th
{% endif %}
```

---

## Inline Breakpoints

For lines with multiple expressions, you can set inline breakpoints on specific expressions:

```
{{ greeting }}, {{ user.name }}! Your score is {{ score }}.
     ^                ^                           ^
     |                |                           |
   BP 1            BP 2                        BP 3
```

Set an inline breakpoint with ++shift+f9++ and click the desired column position.

---

## Data Breakpoints

!!! note "Future Feature"
    Data breakpoints (break when a variable's value changes) are planned for a future release. Currently, use conditional breakpoints to approximate this behavior:

    ```
    Condition: response != previous_response
    ```

---

## Configuration

```json
{
  "promptdbg.breakpoints.showInlineHints": true,
  "promptdbg.breakpoints.breakOnFirstRule": false,
  "promptdbg.breakpoints.breakOnProviderCall": false
}
```

| Setting | Default | Description |
|---------|---------|-------------|
| `showInlineHints` | `true` | Show hit count next to breakpoints during debugging |
| `breakOnFirstRule` | `false` | Automatically break on the first rule (like `stopOnEntry`) |
| `breakOnProviderCall` | `false` | Automatically break before every LLM provider call |
