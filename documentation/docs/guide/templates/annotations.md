# Annotations

Annotations are special comments in `.prompt.rtpl` files that provide metadata for the debugging pipeline. They define rules, conditions, breakpoints, and provider overrides that PromptDbg uses to analyze and instrument your prompts.

## Annotation Syntax

All annotations follow the same basic pattern:

```
// @type NAME attribute=value attribute=value
```

- `//` -- Comment prefix (annotations are valid comments)
- `@type` -- The annotation type (`@rule`, `@condition`, `@breakpoint`, `@provider`)
- `NAME` -- A unique identifier for the annotation (format: `TYPE:NAME`)
- `attribute=value` -- Zero or more key-value attributes

!!! info "Annotations Are Comments"
    Annotations use the `//` comment syntax and do not produce any output in the rendered prompt. They are purely metadata for the debugging and analysis pipeline.

## Rules

Rules define assertions or constraints about your prompt. They are used by the analysis engine to validate prompt behavior.

### Syntax

```
// @rule RULE:NAME category=value priority=value triggers=value
```

### Attributes

| Attribute | Required | Description |
|-----------|----------|-------------|
| `category` | No | Classification of the rule (e.g., `style`, `safety`, `format`, `content`) |
| `priority` | No | Importance level (e.g., `high`, `medium`, `low`) |
| `triggers` | No | Event or condition that activates the rule |

### Examples

```title="rules.prompt.rtpl"
// @rule RULE:TONE category=style priority=high
// @rule RULE:LENGTH category=format triggers=output_length
// @rule RULE:SAFETY category=safety priority=high

You are a helpful assistant. Please keep responses concise and professional.

{{ user_query }}
```

!!! tip "Rule Categories"
    Use categories to organize rules by concern:

    - `style` -- Tone, voice, formatting preferences
    - `safety` -- Content safety and guardrails
    - `format` -- Output structure and length constraints
    - `content` -- Topic-specific requirements

### Multiple Rules

A template can have multiple rules. Each applies independently:

```title="multi-rule.prompt.rtpl"
// @rule RULE:PROFESSIONAL_TONE category=style priority=high
// @rule RULE:MAX_TOKENS category=format priority=medium
// @rule RULE:NO_PII category=safety priority=high

Respond to the following query in a professional manner.
Do not include any personally identifiable information.

{{ query }}
```

## Conditions

Conditions define named boolean expressions that can be referenced by breakpoints and other annotations.

### Syntax

```
// @condition CONDITION:NAME
```

### Examples

```title="conditions.prompt.rtpl"
// @condition CONDITION:IS_ADMIN
// @condition CONDITION:HAS_CONTEXT
// @condition CONDITION:RETRY_EXCEEDED

{% if user.role == "admin" %}
Admin-specific instructions here.
{% endif %}
```

Conditions act as semantic labels for the logical state your template checks. They provide a stable identifier that breakpoints can reference, even if the underlying template logic changes.

## Breakpoints

Breakpoints define points in the template where the debugger should pause execution. They can be unconditional or tied to a condition.

### Syntax

```
// @breakpoint BREAKPOINT:NAME conditionRef=CONDITION:NAME
```

### Attributes

| Attribute | Required | Description |
|-----------|----------|-------------|
| `conditionRef` | No | Reference to a `@condition` annotation; breakpoint triggers only when condition is met |

### Unconditional Breakpoints

```title="unconditional-bp.prompt.rtpl"
// @breakpoint BREAKPOINT:BEFORE_QUERY

Process the following query:
{{ query }}
```

The debugger will pause at this point on every render.

### Conditional Breakpoints

```title="conditional-bp.prompt.rtpl"
// @condition CONDITION:IS_RETRY
// @breakpoint BREAKPOINT:RETRY_PAUSE conditionRef=CONDITION:IS_RETRY

{% if retry_count != 0 %}
This is retry attempt {{ retry_count }}.
{% endif %}

{{ query }}
```

The debugger only pauses at `BREAKPOINT:RETRY_PAUSE` when the `CONDITION:IS_RETRY` condition is active.

!!! note "Breakpoint and Condition Pairing"
    A breakpoint's `conditionRef` must reference a `@condition` defined in the same template file. Cross-file condition references are not supported.

## Provider Overrides

The `@provider` annotation specifies per-file LLM provider configuration, overriding any global or project-level settings.

### Syntax

```
// @provider PROVIDER_NAME attribute=value
```

### Attributes

Provider attributes vary by provider type, but common ones include:

| Attribute | Description |
|-----------|-------------|
| `model` | The model identifier (e.g., `gpt-4`, `claude-3-opus`) |
| `temperature` | Sampling temperature |
| `max_tokens` | Maximum output tokens |

### Examples

=== "OpenAI"

    ```title="openai.prompt.rtpl"
    // @provider openai model=gpt-4

    Analyze the following code for potential issues:
    {{ code_snippet }}
    ```

=== "Anthropic"

    ```title="anthropic.prompt.rtpl"
    // @provider anthropic model=claude-3-opus

    Provide a detailed explanation of:
    {{ topic }}
    ```

=== "With Parameters"

    ```title="custom-params.prompt.rtpl"
    // @provider openai model=gpt-4 temperature=0.2 max_tokens=1000

    Generate a concise summary of:
    {{ document }}
    ```

!!! warning "Provider Override Scope"
    The `@provider` annotation applies to the entire template file. You cannot use different providers for different sections within the same file.

## How Annotations Map to IR Nodes

When PromptDbg parses a `.prompt.rtpl` file, annotations are extracted and mapped to corresponding IR (Intermediate Representation) nodes. This mapping is what enables the debugging and analysis features.

### Node Types

```mermaid
graph TD
    A[Template Source] --> B[Parser]
    B --> C[IR Nodes]
    C --> D[RuleNode]
    C --> E[ConditionNode]
    C --> F[BreakpointNode]
    C --> G[ProviderNode]
    C --> H[TextNode]
    C --> I[ExpressionNode]
    C --> J[ConditionalNode]
    C --> K[LoopNode]
```

Each annotation type produces a specific IR node:

| Annotation | IR Node | Purpose |
|------------|---------|---------|
| `@rule` | `RuleNode` | Carries rule metadata for the analyzer |
| `@condition` | `ConditionNode` | Defines a named condition for breakpoint evaluation |
| `@breakpoint` | `BreakpointNode` | Marks a debugger pause point |
| `@provider` | `ProviderNode` | Stores provider configuration |

### Node Relationships

Annotations are positional -- they apply to the template content that follows them. The parser associates each annotation node with subsequent content nodes:

```title="node-relationships.prompt.rtpl"
// @rule RULE:FORMAT category=format
// @breakpoint BREAKPOINT:BEFORE_INSTRUCTIONS

You are a coding assistant.

// @rule RULE:SAFETY category=safety

{% if user.query %}
{{ user.query }}
{% endif %}
```

In this example:

- `RULE:FORMAT` and `BREAKPOINT:BEFORE_INSTRUCTIONS` are associated with the "You are a coding assistant." text node.
- `RULE:SAFETY` is associated with the conditional node that follows it.

## Inferred vs Explicit Nodes

PromptDbg distinguishes between explicitly annotated nodes and inferred nodes:

### Explicit Nodes

Nodes created directly from annotations in the template:

```
// @rule RULE:TONE category=style    <-- Explicit RuleNode
// @condition CONDITION:ADMIN        <-- Explicit ConditionNode
```

### Inferred Nodes

Nodes that PromptDbg generates automatically based on template structure:

- **Conditional branches** automatically generate inferred condition nodes for tracking
- **Loop constructs** generate inferred iteration nodes
- **Variable accesses** generate inferred expression nodes

!!! info "Inferred Node Visibility"
    Inferred nodes appear in the debugger and analysis output alongside explicit nodes. They are marked with an `inferred: true` flag to distinguish them from user-defined annotations.

### Why Inferred Nodes Matter

Inferred nodes ensure that the debugger has complete coverage of your template, even for constructs that lack explicit annotations:

```title="inferred-example.prompt.rtpl"
// Only the rule is explicit:
// @rule RULE:GREETING category=style

Hello, {{ user.name }}!          <-- Inferred ExpressionNode for variable access

{% if premium %}                  <-- Inferred ConditionNode for branch tracking
Premium content here.
{% endif %}
```

Without inferred nodes, the debugger would only be able to track explicitly annotated points. With them, you get full pipeline visibility by default.

## Best Practices

1. **Use consistent naming conventions** -- Follow the `TYPE:DESCRIPTIVE_NAME` pattern (e.g., `RULE:MAX_LENGTH`, `CONDITION:IS_ADMIN`).
2. **Place annotations before their target content** -- Annotations apply to the content that follows them.
3. **Keep provider annotations at the top** -- Place `@provider` as the first annotation in the file for visibility.
4. **Pair conditions with breakpoints** -- Define conditions for any state you might want to break on during debugging.
5. **Categorize rules consistently** -- Establish a set of categories (`style`, `safety`, `format`, `content`) and use them across your project.
6. **Document complex annotation relationships** -- When breakpoints reference conditions, keep them close together in the file for readability.
