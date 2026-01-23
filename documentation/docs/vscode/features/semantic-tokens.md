# Semantic Tokens

Semantic tokens provide context-aware syntax highlighting that goes beyond what the TextMate grammar can offer. The PromptDbg language server analyzes your templates and classifies tokens by their semantic meaning, enabling more accurate and informative coloring.

---

## How Semantic Tokens Work

Unlike TextMate grammars (which use regex patterns), semantic tokens are computed by the language server after parsing and analyzing the template. This means:

- Variables are colored based on whether they are defined or undefined
- Annotations are classified by their specific type
- Directives are distinguished from regular keywords
- Cross-reference resolution affects highlighting

```mermaid
graph LR
    A[File Content] --> B[TextMate Grammar]
    A --> C[Language Server Parse]
    B --> D[Basic Highlighting]
    C --> E[Semantic Analysis]
    E --> F[Semantic Tokens]
    D --> G[Final Rendering]
    F --> G
```

!!! info "Override Behavior"
    Semantic tokens override TextMate tokens when both apply to the same range. This allows the language server to correct or refine the initial highlighting provided by the grammar.

---

## Token Types

The extension defines the following semantic token types:

### Template Syntax Tokens

| Token Type | Description | Example |
|-----------|-------------|---------|
| `templateExpression` | Expression content within `{{ }}` | `{{ user.name }}` |
| `templateBlock` | Block statement content within `{% %}` | `{% if active %}` |
| `templateComment` | Comment content within `{# #}` | `{# note #}` |
| `delimiter` | Template delimiters themselves | `{{`, `}}`, `{%`, `%}` |

### Annotation Tokens

| Token Type | Description | Example |
|-----------|-------------|---------|
| `annotationRule` | Rule annotation identifier | `// @rule main` |
| `annotationCondition` | Condition annotation identifier | `// @condition ready` |
| `annotationProvider` | Provider annotation value | `// @provider openai` |
| `annotationModel` | Model annotation value | `// @model gpt-4` |
| `annotationParameter` | Parameter annotations | `// @temperature 0.7` |
| `annotationBreakpoint` | Breakpoint annotation | `// @breakpoint check` |

### Variable Tokens

| Token Type | Description | Example |
|-----------|-------------|---------|
| `variable` | Defined template variable | `{{ name }}` |
| `variableUndefined` | Undefined/unresolved variable | `{{ unknwn }}` |
| `variableBuiltin` | Built-in variables | `{{ loop.index }}` |
| `property` | Object property access | `{{ user.email }}` |

### Directive Tokens

| Token Type | Description | Example |
|-----------|-------------|---------|
| `directiveKeyword` | Control flow keywords | `if`, `for`, `endif` |
| `directiveFilter` | Filter function names | `upper`, `trim` |
| `directiveOperator` | Comparison/logical operators | `==`, `and`, `not` |

---

## Token Modifiers

Modifiers provide additional classification for token types:

| Modifier | Meaning | Applied To |
|----------|---------|-----------|
| `declaration` | First occurrence / definition | Variables, rules |
| `readonly` | Cannot be reassigned | Built-in variables |
| `deprecated` | Marked as deprecated | Old annotation syntax |
| `async` | Involves provider call | Rules with provider |
| `defaultLibrary` | Built-in filter/variable | `loop`, `self`, `upper` |

### Modifier Combinations

Tokens can have multiple modifiers:

```
{{ loop.index }}
   ^^^^^^^^^^
   Token type: variableBuiltin
   Modifiers: readonly, defaultLibrary
```

```
// @rule main
        ^^^^
   Token type: annotationRule
   Modifiers: declaration, async
```

---

## Semantic Token Legend

The full token legend registered with VS Code:

```json
{
  "tokenTypes": [
    "templateExpression",
    "templateBlock",
    "templateComment",
    "delimiter",
    "annotationRule",
    "annotationCondition",
    "annotationProvider",
    "annotationModel",
    "annotationParameter",
    "annotationBreakpoint",
    "variable",
    "variableUndefined",
    "variableBuiltin",
    "property",
    "directiveKeyword",
    "directiveFilter",
    "directiveOperator"
  ],
  "tokenModifiers": [
    "declaration",
    "readonly",
    "deprecated",
    "async",
    "defaultLibrary"
  ]
}
```

---

## Customizing Semantic Token Colors

Override semantic token colors in your `settings.json`:

```json
{
  "editor.semanticTokenColorCustomizations": {
    "[Default Dark+]": {
      "rules": {
        "templateExpression": "#E8A838",
        "annotationRule": "#4EC9B0",
        "annotationCondition": "#DCDCAA",
        "variable": "#9CDCFE",
        "variableUndefined": {
          "foreground": "#FF6B6B",
          "fontStyle": "underline"
        },
        "variableBuiltin": {
          "foreground": "#C586C0",
          "fontStyle": "italic"
        },
        "directiveKeyword": "#C586C0",
        "directiveFilter": "#DCDCAA",
        "*.declaration": {
          "fontStyle": "bold"
        },
        "*.deprecated": {
          "fontStyle": "strikethrough"
        }
      }
    }
  }
}
```

!!! tip "Wildcard Modifiers"
    Use `*.modifier` syntax to apply styles to all token types with a specific modifier. For example, `*.declaration` makes all declarations bold.

---

## Enabling/Disabling Semantic Tokens

### Global Toggle

```json
{
  "editor.semanticHighlighting.enabled": true
}
```

### Per-Language Toggle

```json
{
  "[promptdbg-template]": {
    "editor.semanticHighlighting.enabled": true
  }
}
```

---

## Token Inspection

Use the **Developer: Inspect Editor Tokens and Scopes** command (++ctrl+shift+p++ then search) to inspect the semantic token at the cursor position:

```
Semantic Token:
  Type: annotationRule
  Modifiers: declaration, async
  Range: [3, 8] - [3, 12]

TextMate Scopes:
  entity.name.tag.annotation.promptdbg
  comment.line.annotation.promptdbg
  source.promptdbg
```

This is useful for debugging theme issues or understanding why a token is colored a certain way.

---

## Performance

Semantic tokens are computed in two modes:

| Mode | Trigger | Scope |
|------|---------|-------|
| Full | File open, major edits | Entire document |
| Range | Scrolling, minor edits | Visible range only |

!!! note "Rendering Delay"
    Semantic tokens may take a moment to appear after opening a large file. During this time, TextMate highlighting provides baseline coloring. The semantic tokens overlay once the server completes analysis.
