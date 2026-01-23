# Syntax Highlighting

The PromptDbg extension provides rich syntax highlighting for `.prompt.rtpl` template files using a TextMate grammar. This provides instant visual feedback for template structure, annotations, variables, and directives.

---

## What Gets Highlighted

### Template Delimiters

Expression and block delimiters are highlighted to visually distinguish template logic from static content.

```
{{ variable_name }}         <- Expression delimiters
{% if condition %}          <- Block delimiters
{% for item in list %}      <- Block delimiters
{% endfor %}                <- Block closing
```

| Syntax | Purpose | Highlight |
|--------|---------|-----------|
| `{{ }}` | Expression output | Bold, accent color |
| `{% %}` | Block statements | Keyword color |
| `{# #}` | Template comments | Comment color (dimmed) |

### Annotations

Annotations begin with `// @` and provide metadata about rules, conditions, and configuration.

```
// @rule greet_user
// @condition user.is_new
// @provider openai
// @model gpt-4
// @temperature 0.7
```

### Variables and References

Variables within expressions are highlighted by type:

```
{{ user.name }}             <- Object property access
{{ items | length }}        <- Filter application
{{ config.model_name }}     <- Configuration reference
```

### String Literals and Numbers

```
{% if role == "assistant" %}    <- String literal
{% if temperature > 0.5 %}     <- Numeric literal
```

---

## TextMate Scopes

The extension assigns the following TextMate scopes for theme compatibility:

### Delimiter Scopes

| Element | Scope | Example |
|---------|-------|---------|
| Expression open | `punctuation.definition.template.begin.promptdbg` | `{{` |
| Expression close | `punctuation.definition.template.end.promptdbg` | `}}` |
| Block open | `punctuation.section.block.begin.promptdbg` | `{%` |
| Block close | `punctuation.section.block.end.promptdbg` | `%}` |
| Comment open | `punctuation.definition.comment.begin.promptdbg` | `{#` |
| Comment close | `punctuation.definition.comment.end.promptdbg` | `#}` |

### Keyword Scopes

| Element | Scope | Example |
|---------|-------|---------|
| Control keywords | `keyword.control.promptdbg` | `if`, `for`, `endfor` |
| Operators | `keyword.operator.promptdbg` | `==`, `!=`, `>` |
| Filter pipe | `keyword.operator.pipe.promptdbg` | `|` |

### Annotation Scopes

| Element | Scope | Example |
|---------|-------|---------|
| Annotation prefix | `comment.line.annotation.promptdbg` | `// @` |
| Annotation keyword | `entity.name.tag.annotation.promptdbg` | `rule`, `condition` |
| Annotation value | `string.unquoted.annotation.promptdbg` | `greet_user` |

### Variable Scopes

| Element | Scope | Example |
|---------|-------|---------|
| Variable name | `variable.other.promptdbg` | `user` |
| Property access | `variable.other.property.promptdbg` | `.name` |
| Filter name | `support.function.filter.promptdbg` | `length`, `upper` |
| Built-in variable | `variable.language.promptdbg` | `loop`, `self` |

---

## Theme Compatibility

The TextMate scopes are designed to work with all VS Code themes. The following themes have been tested for optimal rendering:

- **Dark+** (default dark theme)
- **Light+** (default light theme)
- **One Dark Pro**
- **Dracula**
- **Solarized Dark/Light**
- **Monokai**

!!! tip "Custom Theme Colors"
    You can customize highlighting colors in your `settings.json`:

    ```json
    {
      "editor.tokenColorCustomizations": {
        "textMateRules": [
          {
            "scope": "punctuation.definition.template.begin.promptdbg",
            "settings": {
              "foreground": "#FF9800",
              "fontStyle": "bold"
            }
          },
          {
            "scope": "entity.name.tag.annotation.promptdbg",
            "settings": {
              "foreground": "#4CAF50",
              "fontStyle": "italic"
            }
          }
        ]
      }
    }
    ```

---

## Grammar Structure

The TextMate grammar is defined in `syntaxes/promptdbg.tmLanguage.json` within the extension. Key pattern groups:

```json
{
  "scopeName": "source.promptdbg",
  "patterns": [
    { "include": "#template-expressions" },
    { "include": "#template-blocks" },
    { "include": "#template-comments" },
    { "include": "#annotations" },
    { "include": "#plain-text" }
  ],
  "repository": {
    "template-expressions": {
      "begin": "\\{\\{",
      "end": "\\}\\}",
      "patterns": [
        { "include": "#variables" },
        { "include": "#filters" },
        { "include": "#literals" }
      ]
    }
  }
}
```

---

## Embedded Languages

Within template blocks, the grammar recognizes embedded language constructs:

| Context | Language | Example |
|---------|----------|---------|
| String content | Plain text | Static prompt text |
| Expression blocks | Template expression | `{{ var }}` |
| Annotation values | Identifier | `// @rule name` |

---

## Limitations

!!! note "TextMate vs. Semantic Highlighting"
    TextMate grammars are regex-based and cannot understand the full semantic context. For example:

    - A variable may be highlighted even if it is undefined
    - Type-specific highlighting requires [semantic tokens](semantic-tokens.md)
    - Cross-file references are not resolved at the grammar level

    The [semantic tokens](semantic-tokens.md) feature provides an additional layer of context-aware highlighting once the language server is ready.
