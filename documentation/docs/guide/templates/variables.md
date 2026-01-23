# Variables

Variables are the primary mechanism for injecting dynamic content into your prompt templates. PromptDbg tracks every variable access during rendering, giving you full visibility into how your prompts consume data.

## Interpolation Syntax

Use double curly braces to embed a variable value in your template output:

```title="basic.prompt.rtpl"
Hello, {{ name }}! You have {{ message_count }} new messages.
```

When rendered with the context `{ "name": "Alice", "message_count": 5 }`, this produces:

```
Hello, Alice! You have 5 new messages.
```

!!! note "Whitespace Handling"
    Spaces inside the braces are optional but recommended for readability. `{{name}}` and `{{ name }}` are equivalent.

## Dot-Path Access

Access nested properties using dot notation:

```title="nested.prompt.rtpl"
User: {{ user.name }}
Email: {{ user.contact.email }}
Organization: {{ user.org.name }}
```

With the context:

```json
{
  "user": {
    "name": "Alice",
    "contact": {
      "email": "alice@example.com"
    },
    "org": {
      "name": "Acme Corp"
    }
  }
}
```

This produces:

```
User: Alice
Email: alice@example.com
Organization: Acme Corp
```

Dot-path access works to arbitrary depth. Each segment of the path is resolved sequentially against the current value.

## Type Coercion

Variables in the context can be any JSON-compatible type. When rendered into the template output, values are coerced to their string representation:

| Type | Example Value | Rendered Output |
|------|--------------|-----------------|
| `string` | `"hello"` | `hello` |
| `number` | `42` | `42` |
| `boolean` | `true` | `true` |
| `array` | `[1, 2, 3]` | `[1, 2, 3]` |
| `object` | `{"a": 1}` | `{"a": 1}` |
| `null` | `null` | _(empty string)_ |

!!! warning "Array and Object Coercion"
    While arrays and objects will render as their JSON string representation, this is rarely what you want in a prompt. Use [loops](loops.md) to iterate over arrays, and dot-path access to extract specific object fields.

### Boolean Coercion

Boolean values render as their literal string form:

```title="boolean.prompt.rtpl"
Debug mode: {{ debug_enabled }}
```

With `{ "debug_enabled": true }` renders as:

```
Debug mode: true
```

### Null Coercion

Null values render as an empty string, producing no visible output:

```title="null.prompt.rtpl"
Prefix: {{ optional_prefix }}Content here.
```

With `{ "optional_prefix": null }` renders as:

```
Prefix: Content here.
```

## Missing Variable Behavior

When a template references a variable that does not exist in the provided context, the renderer raises a `TemplateError::MissingVariable` error:

```title="missing.prompt.rtpl"
Hello, {{ undefined_variable }}!
```

```rust
// Error produced:
TemplateError::MissingVariable {
    name: "undefined_variable".to_string(),
    line: 1,
    column: 10,
}
```

!!! danger "Missing Variables Are Errors"
    Unlike some template engines that silently render empty strings for missing variables, PromptDbg treats missing variables as errors by default. This catches typos and misconfigured contexts early, before prompts reach your LLM provider.

### Handling Optional Variables

If a variable may not be present, explicitly provide a `null` value in your context file:

```json
{
  "required_field": "value",
  "optional_field": null
}
```

This ensures the template renders without error, producing an empty string for the optional field.

## Variable Tracking in RenderResult

After rendering, the `RenderResult` provides two levels of variable tracking:

### `variables_used`

A simple list of all variable names that were accessed during rendering:

```rust
let result = render(&template, &context)?;
println!("{:?}", result.variables_used);
// ["user.name", "user.role", "tasks"]
```

### `variable_accesses`

A detailed log of every variable access, including source location and resolved value:

```rust
for access in &result.variable_accesses {
    println!(
        "Variable '{}' = {:?} ({}:{}) type={}",
        access.name,
        access.value,
        access.line,
        access.column,
        access.value_type
    );
}
```

## VariableAccess

The `VariableAccess` struct provides full introspection for each variable reference in the template:

| Field | Type | Description |
|-------|------|-------------|
| `name` | `String` | The full variable path (e.g., `"user.name"`) |
| `value` | `Value` | The resolved value from the context |
| `value_type` | `String` | The type of the resolved value (`"string"`, `"number"`, `"boolean"`, `"array"`, `"object"`, `"null"`) |
| `line` | `usize` | Line number in the template (1-indexed) |
| `column` | `usize` | Column number in the template (1-indexed) |

### Example

Given the template:

```title="example.prompt.rtpl"
System: You are helping {{ user.name }}.
Their role is {{ user.role }}.
```

And context:

```json
{
  "user": {
    "name": "Alice",
    "role": "engineer"
  }
}
```

The `variable_accesses` in the `RenderResult` will contain:

```rust
[
    VariableAccess {
        name: "user.name",
        value: Value::String("Alice"),
        value_type: "string",
        line: 1,
        column: 25,
    },
    VariableAccess {
        name: "user.role",
        value: Value::String("engineer"),
        value_type: "string",
        line: 2,
        column: 16,
    },
]
```

!!! tip "Using Variable Tracking for Debugging"
    Variable tracking helps you answer questions like:

    - Which variables were actually used in a given render pass?
    - What values did they resolve to?
    - Are there unused variables in my context that could be removed?
    - Where in the template is each variable referenced?

## Best Practices

1. **Use descriptive variable names** -- Prefer `user.display_name` over `n` for clarity in debugging output.
2. **Provide all variables** -- Ensure your context includes every variable referenced in the template, even if some are `null`.
3. **Prefer dot-path access** -- Structure your context as nested objects rather than flat key-value pairs for better organization.
4. **Check `variable_accesses`** -- After rendering, inspect the access log to verify variables resolved to expected values.
