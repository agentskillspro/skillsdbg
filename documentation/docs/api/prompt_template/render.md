# render()

The primary entry point for template rendering. Processes a template string with a JSON context, performing variable substitution, conditional evaluation, and loop expansion while tracking all operations for debugging.

## Signature

```rust
pub fn render(
    template: &str,
    context: &serde_json::Value,
) -> Result<RenderResult, TemplateError>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `template` | `&str` | The template source text containing variables, conditionals, and loops |
| `context` | `&serde_json::Value` | A JSON object providing variable values for substitution |

## Returns

- `Ok(RenderResult)` -- The rendered output along with detailed tracing information
- `Err(TemplateError)` -- An error if parsing or rendering fails

## Behavior

The `render()` function performs the following steps:

1. **Parse** the template into an AST (abstract syntax tree)
2. **Evaluate** conditionals against the provided context
3. **Substitute** variable references with their values
4. **Expand** loops over collection values
5. **Track** all operations (variable accesses, branch decisions, loop iterations)
6. **Return** the final output with comprehensive tracing data

## Examples

### Basic Variable Substitution

```rust
use prompt_template::render;
use serde_json::json;

let template = "Hello, {{ name }}! You are {{ age }} years old.";
let context = json!({
    "name": "Alice",
    "age": 30
});

let result = render(template, &context)?;
assert_eq!(result.output, "Hello, Alice! You are 30 years old.");
assert_eq!(result.variables_used.len(), 2);
```

### Conditional Branches

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
{% if role == "admin" %}
Full access granted.
{% elif role == "moderator" %}
Moderate access granted.
{% else %}
Standard access only.
{% endif %}
"#;

let context = json!({ "role": "moderator" });
let result = render(template, &context)?;

assert!(result.output.contains("Moderate access granted"));
assert_eq!(result.branches_taken.len(), 1);
assert_eq!(result.branches_taken[0].condition, "role == \"moderator\"");
assert!(result.branches_taken[0].taken);
```

### Loop Expansion

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
Available tools:
{% for tool in tools %}
- {{ tool.name }}: {{ tool.description }}
{% endfor %}
"#;

let context = json!({
    "tools": [
        {"name": "search", "description": "Search the web"},
        {"name": "calculate", "description": "Perform math"},
    ]
});

let result = render(template, &context)?;
assert!(result.output.contains("- search: Search the web"));
assert_eq!(result.loop_iterations[0].iteration_count, 2);
```

### Nested Properties

```rust
use prompt_template::render;
use serde_json::json;

let template = "User {{ user.profile.name }} from {{ user.location.city }}";
let context = json!({
    "user": {
        "profile": {"name": "Bob"},
        "location": {"city": "London"}
    }
});

let result = render(template, &context)?;
assert_eq!(result.output, "User Bob from London");
```

### Error Handling

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

let template = "Hello, {{ name }}!";
let context = json!({}); // Missing 'name' variable

match render(template, &context) {
    Ok(result) => {
        // Some implementations render missing variables as empty
        println!("Output: {}", result.output);
    }
    Err(TemplateError::MissingVariable(var)) => {
        eprintln!("Missing variable: {}", var);
    }
    Err(e) => eprintln!("Error: {:?}", e),
}
```

### Inspecting Render Details

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
{% if premium %}
Premium features: {{ features }}
{% endif %}
Hello {{ user }}!
"#;

let context = json!({
    "premium": true,
    "features": "advanced analytics, priority support",
    "user": "Alice"
});

let result = render(template, &context)?;

// Check which variables were accessed
for access in &result.variable_accesses {
    println!("Variable '{}' = {:?} at line {}", access.name, access.value, access.line);
}

// Check branch decisions
for branch in &result.branches_taken {
    println!("Condition '{}': taken={}", branch.condition, branch.taken);
}

// Check for warnings
for warning in &result.warnings {
    eprintln!("Warning: {}", warning);
}
```

## Performance Notes

!!! tip "Template Caching"
    The `render()` function parses the template on every call. For repeated rendering
    of the same template with different contexts, consider using the
    [`Cache`](../prompt_runtime/cache.md) system in `prompt_runtime` which caches
    parsed IR representations.

## Related Types

- [`RenderResult`](render-result.md) -- The return type containing output and trace data
- [`TemplateError`](template-error.md) -- Error types that can occur during rendering
- [`parse_annotations()`](parse-annotations.md) -- Extract annotations without rendering
- [`execute()`](../prompt_runtime/execute.md) -- Combines rendering with LLM execution
