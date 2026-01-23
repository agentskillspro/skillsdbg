# prompt_template

The `prompt_template` crate provides template parsing, rendering, and annotation extraction for PromptDbg prompt files. It handles variable interpolation, conditional branches, loops, and structured annotations.

## Overview

This crate provides:

- **Template Rendering** -- Variable substitution, conditionals, and loops with full tracing
- **Annotation Parsing** -- Extraction of `@rule`, `@condition`, `@breakpoint`, and `@provider` annotations
- **Detailed Diagnostics** -- Comprehensive error reporting with source locations

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `render()` | Function | Render a template with context variables | [render.md](render.md) |
| `parse_annotations()` | Function | Extract annotations from template source | [parse-annotations.md](parse-annotations.md) |
| `RenderResult` | Struct | Detailed rendering output with tracing info | [render-result.md](render-result.md) |
| `BranchInfo` | Struct | Information about conditional branches | [render-result.md](render-result.md#branchinfo) |
| `VariableAccess` | Struct | Record of variable usage | [render-result.md](render-result.md#variableaccess) |
| `LoopInfo` | Struct | Information about loop iterations | [render-result.md](render-result.md#loopinfo) |
| `Annotation` | Struct | A parsed annotation | [parse-annotations.md](parse-annotations.md#annotation) |
| `AnnotationKind` | Enum | Types of annotations | [parse-annotations.md](parse-annotations.md#annotationkind) |
| `TemplateError` | Enum | Error types during parsing/rendering | [template-error.md](template-error.md) |

## Quick Example

```rust
use prompt_template::render;
use serde_json::json;

let template = r#"
You are a helpful assistant.

{% if user_type == "admin" %}
You have full access to all system commands.
{% else %}
You have standard user permissions.
{% endif %}

Hello, {{ user_name }}!
"#;

let context = json!({
    "user_type": "admin",
    "user_name": "Alice"
});

let result = render(template, &context)?;
println!("{}", result.output);
// Output includes the admin branch and "Hello, Alice!"
```

## Template Syntax

### Variables

```
{{ variable_name }}
{{ nested.property }}
```

### Conditionals

```
{% if condition %}
  ...content...
{% elif other_condition %}
  ...content...
{% else %}
  ...content...
{% endif %}
```

### Loops

```
{% for item in collection %}
  {{ item }}
{% endfor %}
```

### Annotations

```
{# @rule id="safety" category="safety" #}
{# @condition id="auth-check" #}
{# @breakpoint id="bp-1" #}
{# @provider model="gpt-4" #}
```

## Dependencies

- `prompt_ir` -- For `TextRange`, `IRNode`, and related types
- `serde_json` -- For `Value` context handling
