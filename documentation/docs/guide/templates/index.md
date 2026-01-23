# Template Syntax Overview

PromptDbg uses a Rust-style template engine to define, render, and debug LLM prompts. Templates are written in `.prompt.rtpl` files and provide a structured way to build dynamic prompts with full introspection and debugging capabilities.

## What Are `.prompt.rtpl` Files?

A `.prompt.rtpl` (Rust Template Prompt Language) file is a text-based template that combines static prompt content with dynamic expressions. Unlike plain text prompts, `.prompt.rtpl` files are parsed into an intermediate representation (IR) that PromptDbg can analyze, instrument, and debug.

```title="greeting.prompt.rtpl"
// @rule RULE:GREETING category=style
// @provider openai model=gpt-4

Hello, {{ user.name }}!

{% if user.role == "admin" %}
You have full access to all features.
{% else %}
Welcome to the platform.
{% endif %}

{% for task in tasks %}
- {{ task.title }}: {{ task.description }}
{% endfor %}
```

## File Extension Conventions

| Extension | Purpose |
|-----------|---------|
| `.prompt.rtpl` | Primary template file |
| `.prompt.ctx.json` | Context data file (variables for rendering) |

!!! info "Why `.prompt.rtpl`?"
    The `.prompt.rtpl` extension signals to PromptDbg tooling (CLI, VS Code extension) that the file should be parsed with the Rust template engine. This enables syntax highlighting, diagnostics, and debugger integration.

## Syntax Elements

PromptDbg templates support four core syntax elements:

### Variable Interpolation

Embed dynamic values using double curly braces:

```
{{ variable }}
{{ user.name }}
```

Variables are resolved from the provided context at render time. See [Variables](variables.md) for full details.

### Conditionals

Control prompt content with conditional blocks:

```
{% if condition %}
  ...
{% else %}
  ...
{% endif %}
```

Supports equality (`==`, `!=`) and negation (`not`, `!`) operators. See [Conditionals](conditionals.md) for full details.

### Loops

Iterate over collections to generate repeated content:

```
{% for item in items %}
  {{ item.name }}
{% endfor %}
```

See [Loops](loops.md) for full details.

### Annotations

Metadata comments that define rules, conditions, breakpoints, and provider overrides:

```
// @rule RULE:NAME category=style
// @condition CONDITION:NAME
// @breakpoint BREAKPOINT:NAME conditionRef=CONDITION:NAME
// @provider openai model=gpt-4
```

See [Annotations](annotations.md) for full details.

## How Templates Relate to the Debugging Pipeline

Templates sit at the beginning of the PromptDbg debugging pipeline. Understanding this flow is key to effective prompt debugging:

```mermaid
graph LR
    A[.prompt.rtpl] --> B[Parser]
    B --> C[IR Nodes]
    C --> D[Renderer]
    D --> E[RenderResult]
    E --> F[Debugger / Analysis]
```

1. **Parse** -- The template file is parsed into an abstract syntax tree of IR nodes.
2. **Annotate** -- Annotations are extracted and mapped to their corresponding IR nodes.
3. **Render** -- The template is rendered with a given context, producing a `RenderResult`.
4. **Inspect** -- The `RenderResult` contains full introspection data: which variables were accessed, which branches were taken, how many loop iterations occurred, and any warnings.

### RenderResult

The `render` function returns a `RenderResult` struct containing:

| Field | Type | Description |
|-------|------|-------------|
| `output` | `String` | The fully rendered prompt text |
| `variables_used` | `Vec<String>` | List of variable names accessed during rendering |
| `branches_taken` | `Vec<BranchInfo>` | Details about conditional branch execution |
| `warnings` | `Vec<Warning>` | Non-fatal issues encountered during rendering |
| `variable_accesses` | `Vec<VariableAccess>` | Detailed variable access tracking with location info |
| `loop_iterations` | `Vec<LoopInfo>` | Loop execution metadata |

!!! tip "Debugging with RenderResult"
    The `RenderResult` is what powers PromptDbg's debugging features. Every variable access, branch decision, and loop iteration is tracked, giving you complete visibility into how your prompt was constructed.

## Next Steps

- [Variables](variables.md) -- Learn about variable interpolation and type handling
- [Conditionals](conditionals.md) -- Control flow in templates
- [Loops](loops.md) -- Iterating over collections
- [Annotations](annotations.md) -- Metadata and debugging hooks
- [Context Files](context-files.md) -- Providing data to your templates
