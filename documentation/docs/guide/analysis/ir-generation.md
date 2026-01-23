# IR Generation

The first step in the PromptDbg analysis pipeline is generating an Intermediate Representation (IR) from your template source. The IR is a structured graph of typed nodes that all subsequent analysis -- linting, fix suggestions, test generation, and breakpoint placement -- operates on.

## How IR Is Produced

When you call `generate_ir`, the analysis SLM parses your `.prompt.rtpl` file and produces a `PromptIR` structure:

```rust
pub struct PromptIR {
    pub nodes: Vec<IRNode>,
    pub source_map: SourceMap,
    pub metadata: IRMetadata,
}
```

The generation process:

1. **Tokenization** -- The template source is split into tokens (text, expressions, annotations, control flow).
2. **Structural analysis** -- The SLM identifies logical sections, rules, conditions, and directives.
3. **Node construction** -- Each identified element becomes a typed `IRNode` with a deterministic ID.
4. **Source mapping** -- Every node retains a reference back to its source location (line, column, span).

```mermaid
graph TD
    A[Template Source] --> B[Tokenizer]
    B --> C[Structural Analysis]
    C --> D[Node Construction]
    D --> E[PromptIR]
    E --> F[Source Map]
```

## Node Types

Each IR node has a specific type that describes its role in the template:

| Node Type | Description | Example |
|-----------|-------------|---------|
| `Rule` | A named behavioral rule defined via `@rule` annotation | `// @rule RULE:GREETING category=style` |
| `Condition` | A conditional branch or guard clause | `{% if user.role == "admin" %}` |
| `Breakpoint` | An explicit breakpoint defined via `@breakpoint` annotation | `// @breakpoint BP:ENTRY` |
| `Section` | A logical block of template content | A paragraph of static text or a group of related nodes |
| `Directive` | A provider or configuration directive | `// @provider openai model=gpt-4` |

### Node Structure

Every node shares a common structure:

```rust
pub struct IRNode {
    pub id: String,
    pub kind: NodeKind,  // Rule, Condition, Breakpoint, Section, Directive
    pub span: SourceSpan,
    pub children: Vec<String>,  // Child node IDs
    pub metadata: NodeMetadata,
}
```

### Examples by Type

=== "Rule"

    ```
    // @rule RULE:FORMAT category=style priority=high
    Always respond in bullet points.
    ```

    Produces a `Rule` node with:

    - `id`: `"rule_format_1"`
    - `kind`: `NodeKind::Rule`
    - `metadata.category`: `"style"`
    - `metadata.priority`: `"high"`

=== "Condition"

    ```
    {% if user.is_premium %}
    You have access to advanced features.
    {% endif %}
    ```

    Produces a `Condition` node with:

    - `id`: `"cond_is_premium_5"`
    - `kind`: `NodeKind::Condition`
    - `children`: References to the body content node(s)

=== "Section"

    ```
    You are a helpful assistant specializing in {{ domain }}.
    Please provide concise, actionable answers.
    ```

    Produces a `Section` node containing the text and its embedded variable references.

=== "Directive"

    ```
    // @provider anthropic model=claude-3-sonnet
    ```

    Produces a `Directive` node with provider configuration metadata.

=== "Breakpoint"

    ```
    // @breakpoint BP:CHECK conditionRef=COND:ADMIN
    ```

    Produces a `Breakpoint` node linked to its condition reference.

## Deterministic IDs

Node IDs are generated deterministically from the node's content and position in the template. This means:

- The same template always produces the same node IDs.
- IDs are stable across re-analysis if the relevant source has not changed.
- Cross-session references (e.g., breakpoint hits, test targets) remain valid.

!!! info "ID Format"
    Node IDs follow the pattern `{type}_{name}_{line}`, where `type` is the lowercase node kind, `name` is derived from the annotation or content, and `line` is the source line number. For example: `rule_greeting_3`, `cond_is_admin_12`, `section_intro_1`.

## Confidence Scores

Some nodes carry a `confidence` field (0.0 to 1.0) indicating how certain the SLM is about its classification:

```rust
pub struct NodeMetadata {
    pub confidence: f64,  // 0.0 - 1.0
    pub labels: Vec<String>,
    pub attributes: HashMap<String, String>,
}
```

| Confidence Range | Interpretation |
|-----------------|----------------|
| 0.9 -- 1.0 | High confidence; annotation-based or unambiguous structure |
| 0.7 -- 0.9 | Good confidence; clear structural patterns detected |
| 0.5 -- 0.7 | Moderate confidence; heuristic-based classification |
| Below 0.5 | Low confidence; may require human review |

!!! warning "Low-Confidence Nodes"
    Nodes with confidence below 0.5 are still included in the IR but are flagged in the editor with a hint diagnostic. You can raise confidence by adding explicit annotations to your template.

## Caching Behavior

IR generation results are cached using a content-addressed scheme:

1. **Hash computation** -- A SHA-256 hash is computed from the template source text.
2. **Cache lookup** -- If a cached IR exists for this hash, it is returned immediately.
3. **Cache miss** -- On a miss, the SLM generates fresh IR and stores it with a TTL of 1 hour (default).

This means:

- Reopening a file does not trigger re-analysis if content is unchanged.
- Editing a single character invalidates the cache for that file.
- Cross-file references (e.g., context files) are tracked separately.

See [Content-Addressed Cache](../caching/content-addressed.md) for implementation details.

## Inspecting IR in the Editor

The VS Code extension provides an **IR Explorer** panel that visualizes the generated IR:

- Tree view of all nodes with their types and IDs
- Click a node to highlight its source location
- Confidence scores shown as color-coded badges
- Child relationships displayed as expandable subtrees

## Inspecting IR via CLI

Use the `promptdbg ir` command to generate and display IR:

```bash
# Generate IR for a template
promptdbg ir show my-prompt.prompt.rtpl

# Output as JSON for programmatic use
promptdbg ir show my-prompt.prompt.rtpl --format json

# Show only nodes of a specific type
promptdbg ir show my-prompt.prompt.rtpl --filter kind=Rule
```

## Next Steps

- [Lint Rules](lint-rules.md) -- Diagnostics that operate on the generated IR
- [Auto-fixes](autofixes.md) -- Fixes that modify IR nodes
- [Breakpoint Suggestions](breakpoint-suggestions.md) -- Suggested breakpoints based on IR structure
