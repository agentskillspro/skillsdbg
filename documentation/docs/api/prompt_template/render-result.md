# RenderResult, BranchInfo, VariableAccess, and LoopInfo

Detailed output types from template rendering, providing both the rendered text and comprehensive tracing information for debugging.

## RenderResult

The result of rendering a template, containing the output text and detailed tracing data about every operation performed during rendering.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderResult {
    pub output: String,
    pub variables_used: Vec<String>,
    pub branches_taken: Vec<BranchInfo>,
    pub warnings: Vec<String>,
    pub variable_accesses: Vec<VariableAccess>,
    pub loop_iterations: Vec<LoopInfo>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `output` | `String` | The fully rendered template text |
| `variables_used` | `Vec<String>` | Deduplicated list of variable names that were substituted |
| `branches_taken` | `Vec<BranchInfo>` | Details about each conditional branch evaluated |
| `warnings` | `Vec<String>` | Non-fatal warnings generated during rendering |
| `variable_accesses` | `Vec<VariableAccess>` | Ordered log of every variable access with values |
| `loop_iterations` | `Vec<LoopInfo>` | Information about each loop that was expanded |

### Example

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
{% if premium %}Welcome, premium user {{ name }}!{% endif %}
{% for item in items %}* {{ item }}
{% endfor %}
"#;

let context = json!({
    "premium": true,
    "name": "Alice",
    "items": ["Task A", "Task B", "Task C"]
});

let result = render(template, &context)?;

// Rendered output
println!("{}", result.output);

// Variables that were used
assert!(result.variables_used.contains(&"name".to_string()));
assert!(result.variables_used.contains(&"premium".to_string()));

// Branch information
assert_eq!(result.branches_taken.len(), 1);
assert!(result.branches_taken[0].taken);

// Loop information
assert_eq!(result.loop_iterations.len(), 1);
assert_eq!(result.loop_iterations[0].iteration_count, 3);

// Any warnings
for warning in &result.warnings {
    eprintln!("Warning: {}", warning);
}
```

---

## BranchInfo

Detailed information about a conditional branch evaluation.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchInfo {
    pub condition: String,
    pub taken: bool,
    pub range: TextRange,
    pub condition_line: u32,
    pub evaluated_value: Option<String>,
    pub branch_executed: String,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `condition` | `String` | The condition expression as written in the template |
| `taken` | `bool` | Whether this branch was executed |
| `range` | [`TextRange`](../prompt_ir/ir-node.md#textrange) | Source range of the entire if/elif/else block |
| `condition_line` | `u32` | Line number of the condition expression |
| `evaluated_value` | `Option<String>` | String representation of the evaluated condition value |
| `branch_executed` | `String` | Which branch was taken (`"if"`, `"elif"`, `"else"`) |

### Example

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"{% if score > 90 %}A{% elif score > 80 %}B{% else %}C{% endif %}"#;
let context = json!({"score": 85});
let result = render(template, &context)?;

let branch = &result.branches_taken[0];
assert_eq!(branch.condition, "score > 80");
assert!(branch.taken);
assert_eq!(branch.branch_executed, "elif");
println!("Line {}: condition '{}' evaluated to {:?}",
    branch.condition_line,
    branch.condition,
    branch.evaluated_value
);
```

!!! info "Multiple Branches"
    For an if/elif/else chain, `branches_taken` contains one entry for each branch
    in the chain. The `taken` field indicates which one was actually executed.
    Only one branch in a chain will have `taken == true`.

---

## VariableAccess

A record of a single variable access during rendering, including the resolved value.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableAccess {
    pub name: String,
    pub value: Option<String>,
    pub value_type: String,
    pub line: u32,
    pub column: u32,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `name` | `String` | The variable name (may include dot notation for nested access) |
| `value` | `Option<String>` | String representation of the resolved value (`None` if undefined) |
| `value_type` | `String` | Type of the value (e.g., `"string"`, `"number"`, `"boolean"`, `"array"`, `"null"`) |
| `line` | `u32` | Zero-based line number where the access occurs |
| `column` | `u32` | Zero-based column where the access occurs |

### Example

```rust
use prompt_template::render;
use serde_json::json;

let template = "Name: {{ user.name }}, Age: {{ user.age }}";
let context = json!({
    "user": {"name": "Bob", "age": 25}
});

let result = render(template, &context)?;

for access in &result.variable_accesses {
    println!("{}:{} - {} = {:?} ({})",
        access.line,
        access.column,
        access.name,
        access.value,
        access.value_type
    );
}
// Output:
// 0:8 - user.name = Some("Bob") (string)
// 0:28 - user.age = Some("25") (number)
```

### Detecting Undefined Variables

```rust
let undefined: Vec<_> = result.variable_accesses
    .iter()
    .filter(|a| a.value.is_none())
    .collect();

if !undefined.is_empty() {
    for access in &undefined {
        eprintln!("Undefined variable '{}' at line {}:{}", access.name, access.line, access.column);
    }
}
```

---

## LoopInfo

Information about a loop expansion during rendering.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopInfo {
    pub variable: String,
    pub collection: String,
    pub iteration_count: usize,
    pub range: TextRange,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `variable` | `String` | The loop variable name (e.g., `item` in `for item in items`) |
| `collection` | `String` | The collection expression being iterated |
| `iteration_count` | `usize` | Number of iterations performed |
| `range` | [`TextRange`](../prompt_ir/ir-node.md#textrange) | Source range of the for/endfor block |

### Example

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
{% for tool in tools %}
Tool: {{ tool.name }}
{% endfor %}
{% for step in steps %}
Step {{ step.number }}: {{ step.action }}
{% endfor %}
"#;

let context = json!({
    "tools": [{"name": "search"}, {"name": "calculate"}],
    "steps": [
        {"number": 1, "action": "Plan"},
        {"number": 2, "action": "Execute"},
        {"number": 3, "action": "Verify"}
    ]
});

let result = render(template, &context)?;

for loop_info in &result.loop_iterations {
    println!("Loop '{}' over '{}': {} iterations (lines {}-{})",
        loop_info.variable,
        loop_info.collection,
        loop_info.iteration_count,
        loop_info.range.start_line,
        loop_info.range.end_line
    );
}
// Output:
// Loop 'tool' over 'tools': 2 iterations (lines 1-3)
// Loop 'step' over 'steps': 3 iterations (lines 4-6)
```

### Empty Collections

```rust
let template = "{% for x in items %}{{ x }}{% endfor %}";
let context = json!({"items": []});
let result = render(template, &context)?;

assert_eq!(result.loop_iterations[0].iteration_count, 0);
assert_eq!(result.output.trim(), "");
```

## Debugging with RenderResult

The comprehensive tracing data in `RenderResult` enables powerful debugging workflows:

```rust
use prompt_template::render;
use serde_json::json;

let result = render(template, &context)?;

// 1. Verify all expected variables were used
let expected_vars = vec!["user", "role", "permissions"];
for var in &expected_vars {
    if !result.variables_used.contains(&var.to_string()) {
        eprintln!("Expected variable '{}' was not used in template", var);
    }
}

// 2. Check which branch was taken
for branch in &result.branches_taken {
    if branch.taken {
        println!("Active branch: '{}' at line {}", branch.condition, branch.condition_line);
    }
}

// 3. Detect potential issues
if result.warnings.is_empty() {
    println!("Clean render -- no warnings");
} else {
    for w in &result.warnings {
        eprintln!("Render warning: {}", w);
    }
}
```

## Related Types

- [`render()`](render.md) -- Function that produces `RenderResult`
- [`TemplateError`](template-error.md) -- Error type when rendering fails
- [`TextRange`](../prompt_ir/ir-node.md#textrange) -- Source location type
- [`ExecutionResult`](../prompt_runtime/debug-config.md#executionresult) -- Runtime result that includes `RenderResult`
