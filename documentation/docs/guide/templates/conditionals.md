# Conditionals

Conditionals allow you to include or exclude sections of your prompt based on runtime values. PromptDbg tracks every branch decision, enabling you to debug exactly which paths your prompt took during rendering.

## Basic Syntax

Use `{% if %}` and `{% endif %}` to define a conditional block:

```title="basic-if.prompt.rtpl"
{% if user.is_premium %}
You have access to advanced features including priority support.
{% endif %}
```

The content between `{% if %}` and `{% endif %}` is only rendered when the condition evaluates to a truthy value.

## Else Blocks

Use `{% else %}` to provide alternate content when the condition is false:

```title="if-else.prompt.rtpl"
{% if user.role == "admin" %}
You have administrator privileges. You can manage users and settings.
{% else %}
You have standard user access.
{% endif %}
```

!!! note
    There is no `{% elif %}` or `{% else if %}` syntax. Use nested conditionals for multi-branch logic.

## Comparison Operators

### Equality (`==`)

Test if a variable equals a specific value:

```title="equality.prompt.rtpl"
{% if language == "rust" %}
Respond with Rust code examples.
{% endif %}

{% if retry_count == 3 %}
Maximum retries reached.
{% endif %}
```

Equality comparisons work across types -- string, number, and boolean values can all be compared.

### Inequality (`!=`)

Test if a variable does not equal a specific value:

```title="inequality.prompt.rtpl"
{% if status != "complete" %}
This task is still in progress.
{% endif %}

{% if error_code != 0 %}
An error occurred during processing.
{% endif %}
```

## Negation

### Using `not`

Negate a truthy check using the `not` keyword:

```title="not-keyword.prompt.rtpl"
{% if not debug_mode %}
Running in production mode.
{% endif %}
```

### Using `!`

The `!` operator is equivalent to `not`:

```title="bang-operator.prompt.rtpl"
{% if !verbose %}
Output will be concise.
{% endif %}
```

=== "Using `not`"

    ```
    {% if not debug_mode %}
    Production mode active.
    {% endif %}
    ```

=== "Using `!`"

    ```
    {% if !debug_mode %}
    Production mode active.
    {% endif %}
    ```

Both forms are equivalent. Choose whichever reads more naturally in your template.

## Truthy Values

Conditions without comparison operators are evaluated for truthiness:

| Value | Truthy? |
|-------|---------|
| `true` | Yes |
| `false` | No |
| Non-empty string (`"hello"`) | Yes |
| Empty string (`""`) | No |
| Non-zero number (`1`, `42`, `-1`) | Yes |
| Zero (`0`) | No |
| Non-empty array (`[1, 2]`) | Yes |
| Empty array (`[]`) | No |
| Non-empty object (`{"a": 1}`) | Yes |
| Empty object (`{}`) | No |
| `null` | No |

```title="truthy.prompt.rtpl"
{% if user.bio %}
Bio: {{ user.bio }}
{% endif %}

{% if tags %}
Tags are available for this prompt.
{% endif %}
```

!!! tip "Truthy Checks for Optional Content"
    Use truthy checks (without `==`) to conditionally include content only when a variable has a meaningful value. This is particularly useful for optional fields.

## Nested Conditionals

Conditionals can be nested to express complex logic:

```title="nested.prompt.rtpl"
{% if user.authenticated %}
Welcome back, {{ user.name }}.

  {% if user.role == "admin" %}
  Admin panel is available.

    {% if user.has_pending_reviews %}
    You have pending reviews to process.
    {% endif %}

  {% else %}
  Standard dashboard loaded.
  {% endif %}

{% else %}
Please log in to continue.
{% endif %}
```

!!! warning "Nesting Depth"
    While there is no hard limit on nesting depth, deeply nested conditionals can make templates difficult to read and debug. Consider restructuring complex logic into multiple templates or using context pre-processing.

## Multi-Branch Patterns

Since there is no `elif` keyword, use nested conditionals for multi-branch logic:

```title="multi-branch.prompt.rtpl"
{% if priority == "critical" %}
URGENT: This requires immediate attention.
{% else %}
  {% if priority == "high" %}
  HIGH: Please address this soon.
  {% else %}
    {% if priority == "low" %}
  LOW: Handle when convenient.
    {% else %}
  NORMAL: Standard priority.
    {% endif %}
  {% endif %}
{% endif %}
```

## BranchInfo Tracking

After rendering, the `RenderResult` includes a `branches_taken` field containing a `BranchInfo` entry for every conditional in the template. This is essential for debugging prompt behavior.

### BranchInfo Fields

| Field | Type | Description |
|-------|------|-------------|
| `condition` | `String` | The condition expression as written in the template |
| `taken` | `bool` | Whether the condition evaluated to truthy |
| `range` | `Range` | Source location (start line/column to end line/column) |
| `branch_executed` | `String` | Which branch body was rendered (`"if"` or `"else"`) |

### Example

Given the template:

```title="tracking-example.prompt.rtpl"
{% if user.role == "admin" %}
Admin access granted.
{% else %}
Standard access.
{% endif %}

{% if verbose %}
Detailed output enabled.
{% endif %}
```

And context:

```json
{
  "user": { "role": "viewer" },
  "verbose": true
}
```

The `branches_taken` in the `RenderResult` will contain:

```rust
[
    BranchInfo {
        condition: "user.role == \"admin\"",
        taken: false,
        range: Range { start: (1, 1), end: (5, 12) },
        branch_executed: "else",
    },
    BranchInfo {
        condition: "verbose",
        taken: true,
        range: Range { start: (7, 1), end: (9, 12) },
        branch_executed: "if",
    },
]
```

## Debugging Conditionals

### Inspecting Branch Decisions

Use `branches_taken` to understand exactly which paths your prompt followed:

```rust
let result = render(&template, &context)?;

for branch in &result.branches_taken {
    println!(
        "Condition '{}' was {} -> executed '{}' branch (lines {}-{})",
        branch.condition,
        if branch.taken { "TRUE" } else { "FALSE" },
        branch.branch_executed,
        branch.range.start.0,
        branch.range.end.0,
    );
}
```

### Common Debugging Scenarios

!!! example "Why was content missing from my prompt?"
    Check `branches_taken` to find a conditional with `taken: false` that guards the expected content. Then inspect the condition expression and verify the context value.

!!! example "Why was unexpected content included?"
    Look for a branch with `taken: true` and `branch_executed: "else"` -- this means the condition was falsy and the else block rendered. Verify the condition variable is set correctly in your context.

## Best Practices

1. **Keep conditions simple** -- Prefer single comparisons over complex nested logic.
2. **Use meaningful variable names in conditions** -- `{% if is_premium %}` reads better than `{% if p %}`.
3. **Document multi-branch patterns** -- Use annotations to label complex conditional trees.
4. **Test both branches** -- Create context files that exercise both the `if` and `else` paths.
5. **Check `branches_taken` in CI** -- Verify that your test contexts exercise all conditional paths.
