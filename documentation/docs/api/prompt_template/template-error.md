# TemplateError

Error types returned when template parsing or rendering fails. Each variant provides specific context about what went wrong and where.

## Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TemplateError {
    ParseError { line: u32, message: String },
    MissingVariable(String),
    InvalidExpression(String),
    UnclosedBlock(String),
}
```

## Variants

### `ParseError`

A syntax error encountered during template parsing.

| Field | Type | Description |
|-------|------|-------------|
| `line` | `u32` | Zero-based line number where the error occurred |
| `message` | `String` | Description of the syntax error |

**Common causes:**

- Malformed `{{` or `}}` delimiters
- Invalid expression syntax within `{% %}` blocks
- Unexpected tokens in condition expressions

**Example:**

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

let template = "Hello {{ name | invalid_filter }}";
let context = json!({"name": "Alice"});

match render(template, &context) {
    Err(TemplateError::ParseError { line, message }) => {
        eprintln!("Parse error at line {}: {}", line, message);
    }
    _ => {}
}
```

---

### `MissingVariable`

A variable referenced in the template was not found in the provided context.

| Field | Type | Description |
|-------|------|-------------|
| (inner) | `String` | The name of the missing variable |

**Example:**

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

let template = "Hello {{ user_name }}!";
let context = json!({}); // No variables provided

match render(template, &context) {
    Err(TemplateError::MissingVariable(var)) => {
        eprintln!("Missing variable: '{}'", var);
        // Output: Missing variable: 'user_name'
    }
    _ => {}
}
```

!!! note "Strict vs. Lenient Mode"
    Whether missing variables produce an error or a warning depends on
    the template engine configuration. By default, missing variables
    produce an error. In lenient mode, they render as empty strings
    and appear in `RenderResult::warnings`.

---

### `InvalidExpression`

An expression within a conditional or output block could not be evaluated.

| Field | Type | Description |
|-------|------|-------------|
| (inner) | `String` | Description of the invalid expression |

**Common causes:**

- Type mismatch in comparisons (e.g., comparing string to number)
- Unsupported operators
- Invalid nested property access

**Example:**

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

let template = r#"{% if name > 5 %}yes{% endif %}"#;
let context = json!({"name": "Alice"}); // Can't compare string > number

match render(template, &context) {
    Err(TemplateError::InvalidExpression(expr)) => {
        eprintln!("Invalid expression: {}", expr);
    }
    _ => {}
}
```

---

### `UnclosedBlock`

A block statement (`if`, `for`) was opened but never closed with the matching end tag.

| Field | Type | Description |
|-------|------|-------------|
| (inner) | `String` | The type of unclosed block (e.g., `"if"`, `"for"`) |

**Example:**

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

let template = r#"
{% if admin %}
Admin content here.
"#; // Missing {% endif %}

let context = json!({"admin": true});

match render(template, &context) {
    Err(TemplateError::UnclosedBlock(block_type)) => {
        eprintln!("Unclosed block: '{}'", block_type);
        // Output: Unclosed block: 'if'
    }
    _ => {}
}
```

## Error Handling Patterns

### Comprehensive Match

```rust
use prompt_template::{render, TemplateError};
use serde_json::json;

fn render_with_diagnostics(template: &str, context: &serde_json::Value) -> String {
    match render(template, context) {
        Ok(result) => {
            for warning in &result.warnings {
                eprintln!("[WARN] {}", warning);
            }
            result.output
        }
        Err(TemplateError::ParseError { line, message }) => {
            eprintln!("[ERROR] Line {}: {}", line, message);
            String::new()
        }
        Err(TemplateError::MissingVariable(var)) => {
            eprintln!("[ERROR] Variable '{}' not found in context", var);
            String::new()
        }
        Err(TemplateError::InvalidExpression(expr)) => {
            eprintln!("[ERROR] Cannot evaluate: {}", expr);
            String::new()
        }
        Err(TemplateError::UnclosedBlock(block)) => {
            eprintln!("[ERROR] Missing {{% end{} %}}", block);
            String::new()
        }
    }
}
```

### Converting to PromptDiagnostic

```rust
use prompt_template::TemplateError;
use prompt_ir::{PromptDiagnostic, TextRange};

fn template_error_to_diagnostic(err: &TemplateError) -> PromptDiagnostic {
    match err {
        TemplateError::ParseError { line, message } => {
            PromptDiagnostic::error(
                message.clone(),
                TextRange { start_line: *line, start_col: 0, end_line: *line, end_col: 0 },
            ).with_code("PD001")
        }
        TemplateError::MissingVariable(var) => {
            PromptDiagnostic::error(
                format!("Missing variable: '{}'", var),
                TextRange { start_line: 0, start_col: 0, end_line: 0, end_col: 0 },
            ).with_code("PD009")
        }
        TemplateError::InvalidExpression(expr) => {
            PromptDiagnostic::error(
                format!("Invalid expression: {}", expr),
                TextRange { start_line: 0, start_col: 0, end_line: 0, end_col: 0 },
            ).with_code("PD001")
        }
        TemplateError::UnclosedBlock(block) => {
            PromptDiagnostic::error(
                format!("Unclosed '{}' block", block),
                TextRange { start_line: 0, start_col: 0, end_line: 0, end_col: 0 },
            ).with_code("PD001")
        }
    }
}
```

## Display Implementation

`TemplateError` implements `std::fmt::Display` for human-readable messages:

```rust
use prompt_template::TemplateError;

let err = TemplateError::ParseError {
    line: 5,
    message: "unexpected token '}'".to_string(),
};

println!("{}", err);
// Output: "Parse error at line 5: unexpected token '}'"
```

## Related Types

- [`render()`](render.md) -- Function that returns `Result<RenderResult, TemplateError>`
- [`RenderResult`](render-result.md) -- Successful rendering output
- [`PromptDiagnostic`](../prompt_ir/diagnostics.md) -- Diagnostic type for LSP integration
- [`RuntimeError`](../prompt_runtime/execute.md) -- Runtime errors that may wrap `TemplateError`
