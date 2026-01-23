# Loops

Loops allow you to iterate over collections and generate repeated content in your prompts. PromptDbg tracks loop execution metadata, enabling you to debug iteration behavior and understand how dynamic lists contribute to your final prompt.

## Basic Syntax

Use `{% for %}` and `{% endfor %}` to iterate over an array:

```title="basic-loop.prompt.rtpl"
{% for task in tasks %}
- {{ task.title }}: {{ task.description }}
{% endfor %}
```

With the context:

```json
{
  "tasks": [
    { "title": "Review PR", "description": "Check the latest pull request" },
    { "title": "Fix bug", "description": "Resolve the login issue" },
    { "title": "Write docs", "description": "Document the new API" }
  ]
}
```

This produces:

```
- Review PR: Check the latest pull request
- Fix bug: Resolve the login issue
- Write docs: Document the new API
```

## Iterating Over Arrays

### Simple Arrays

Iterate over arrays of primitive values:

```title="simple-array.prompt.rtpl"
Available languages:
{% for lang in languages %}
- {{ lang }}
{% endfor %}
```

With `{ "languages": ["Rust", "Python", "TypeScript"] }`:

```
Available languages:
- Rust
- Python
- TypeScript
```

### Arrays of Objects

Access properties on each item using dot-path notation:

```title="object-array.prompt.rtpl"
Team members:
{% for member in team %}
Name: {{ member.name }}
Role: {{ member.role }}
Email: {{ member.email }}

{% endfor %}
```

### Arrays of Arrays

Nested arrays can be iterated with nested loops (see [Nested Loops](#nested-loops) below).

## Loop Variable Access

Inside a `{% for %}` block, the loop variable is scoped to that block. You can access any property on the loop variable using dot-path notation:

```title="variable-access.prompt.rtpl"
{% for item in inventory %}
Product: {{ item.name }}
Price: {{ item.price }}
In Stock: {{ item.available }}
Category: {{ item.metadata.category }}
{% endfor %}
```

!!! note "Variable Scoping"
    The loop variable (e.g., `item`) is only available inside the `{% for %}...{% endfor %}` block. Referencing it outside the loop will raise a `TemplateError::MissingVariable` error.

### Accessing Outer Variables Inside Loops

Variables from the outer context remain accessible inside loop bodies:

```title="outer-access.prompt.rtpl"
{% for task in tasks %}
[{{ project_name }}] {{ task.title }} - {{ task.status }}
{% endfor %}
```

Both `project_name` (from the outer context) and `task.title` / `task.status` (from the loop variable) are resolved correctly.

## Nested Loops

Loops can be nested to iterate over multi-dimensional data:

```title="nested-loops.prompt.rtpl"
{% for category in categories %}
## {{ category.name }}

{% for item in category.items %}
  - {{ item.name }} ({{ item.priority }})
{% endfor %}

{% endfor %}
```

With the context:

```json
{
  "categories": [
    {
      "name": "Backend",
      "items": [
        { "name": "API redesign", "priority": "high" },
        { "name": "Database migration", "priority": "medium" }
      ]
    },
    {
      "name": "Frontend",
      "items": [
        { "name": "Dark mode", "priority": "low" },
        { "name": "Accessibility audit", "priority": "high" }
      ]
    }
  ]
}
```

This produces:

```
## Backend

  - API redesign (high)
  - Database migration (medium)

## Frontend

  - Dark mode (low)
  - Accessibility audit (high)
```

!!! warning "Nested Loop Performance"
    Deeply nested loops with large collections can produce very long prompts. Monitor your rendered output length to avoid exceeding token limits for your LLM provider.

## Empty Collections

When a loop iterates over an empty array, the loop body is skipped entirely and no output is produced:

```title="empty-collection.prompt.rtpl"
{% for error in errors %}
ERROR: {{ error.message }}
{% endfor %}
```

With `{ "errors": [] }`, this produces no output.

!!! tip "Conditional Wrappers for Empty Collections"
    Combine loops with conditionals to provide fallback content for empty collections:

    ```
    {% if tasks %}
    Your tasks:
    {% for task in tasks %}
    - {{ task.title }}
    {% endfor %}
    {% else %}
    No tasks assigned.
    {% endif %}
    ```

## LoopInfo Tracking

After rendering, the `RenderResult` includes a `loop_iterations` field with a `LoopInfo` entry for each loop in the template. This provides metadata about how loops executed.

### LoopInfo Fields

| Field | Type | Description |
|-------|------|-------------|
| `variable` | `String` | The loop variable name (e.g., `"task"`) |
| `collection` | `String` | The collection being iterated (e.g., `"tasks"`) |
| `iteration_count` | `usize` | Number of iterations executed |
| `range` | `Range` | Source location of the loop in the template |

### Example

Given the template:

```title="tracking-example.prompt.rtpl"
{% for task in tasks %}
- {{ task.title }}
{% endfor %}

{% for tag in tags %}
#{{ tag }}
{% endfor %}
```

And context:

```json
{
  "tasks": [
    { "title": "Task A" },
    { "title": "Task B" },
    { "title": "Task C" }
  ],
  "tags": ["rust", "llm"]
}
```

The `loop_iterations` in the `RenderResult` will contain:

```rust
[
    LoopInfo {
        variable: "task",
        collection: "tasks",
        iteration_count: 3,
        range: Range { start: (1, 1), end: (3, 12) },
    },
    LoopInfo {
        variable: "tag",
        collection: "tags",
        iteration_count: 2,
        range: Range { start: (5, 1), end: (7, 12) },
    },
]
```

## Debugging Loops

### Inspecting Iteration Counts

Use `loop_iterations` to verify loops executed the expected number of times:

```rust
let result = render(&template, &context)?;

for loop_info in &result.loop_iterations {
    println!(
        "Loop '{}' in '{}' ran {} iterations (lines {}-{})",
        loop_info.variable,
        loop_info.collection,
        loop_info.iteration_count,
        loop_info.range.start.0,
        loop_info.range.end.0,
    );
}
```

### Common Debugging Scenarios

!!! example "Prompt is too long"
    Check `loop_iterations` for loops with high `iteration_count` values. A collection with hundreds of items will produce a very long prompt. Consider filtering or truncating the collection in your context pre-processing.

!!! example "Expected content is missing"
    If a loop produced `iteration_count: 0`, the collection was empty. Verify that your context file provides the expected array data.

!!! example "Variable not found inside loop"
    If you receive a `MissingVariable` error for a property accessed on a loop variable, check that every item in the collection has the expected structure. A single malformed item will cause the render to fail.

## Best Practices

1. **Validate collection contents** -- Ensure all items in a collection have the expected properties before rendering.
2. **Guard loops with conditionals** -- Use `{% if collection %}` before loops to handle empty collections gracefully.
3. **Monitor iteration counts** -- Use `LoopInfo` to detect unexpectedly large iterations that could exceed token limits.
4. **Keep loop bodies concise** -- Each iteration adds to your prompt length. Be deliberate about what content repeats.
5. **Use descriptive loop variable names** -- Prefer `{% for task in tasks %}` over `{% for t in tasks %}` for clearer debugging output.
