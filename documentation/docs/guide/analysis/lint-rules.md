# Lint Rules Catalog

PromptDbg's linter analyzes the generated IR to detect problems in your prompt templates. Each diagnostic has a unique code, severity level, and actionable message. Diagnostics are organized into five categories: **conflicts**, **unreachable**, **malformed**, **style**, and **safety**.

## Diagnostic Structure

Every lint diagnostic includes:

```rust
pub struct Diagnostic {
    pub code: String,           // e.g., "prompt/conflict-rule"
    pub severity: Severity,     // Error, Warning, Info, Hint
    pub message: String,        // Human-readable description
    pub span: SourceSpan,       // Location in source
    pub related: Vec<RelatedInfo>, // Related locations
}
```

## Severity Levels

| Severity | Icon | Meaning |
|----------|------|---------|
| Error | :material-close-circle: | Must be fixed; template may produce incorrect output |
| Warning | :material-alert: | Should be fixed; may cause unexpected behavior |
| Info | :material-information: | Informational; suggests improvement |
| Hint | :material-lightbulb: | Optional suggestion for best practices |

---

## Conflict Rules (`prompt/conflict-*`)

Conflict diagnostics detect contradictory or overlapping instructions in your template.

| Code | Severity | Description |
|------|----------|-------------|
| `prompt/conflict-rule` | Error | Two rules with the same name have conflicting directives |
| `prompt/conflict-priority` | Warning | Multiple rules claim the same priority level |
| `prompt/conflict-condition` | Error | Conditions in the same branch are mutually exclusive but both are reachable |
| `prompt/conflict-directive` | Error | Conflicting provider directives (e.g., two `@provider` annotations) |
| `prompt/conflict-output` | Warning | Template sections produce contradictory instructions to the LLM |

### Examples

=== "conflict-rule"

    ```title="example.prompt.rtpl"
    // @rule RULE:TONE category=style
    Be formal and professional.

    // @rule RULE:TONE category=style
    Be casual and friendly.
    ```

    ```
    error[prompt/conflict-rule]: Rule 'RULE:TONE' is defined twice with conflicting content
      --> example.prompt.rtpl:1:1
       |
     1 | // @rule RULE:TONE category=style
       | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ first definition here
       |
     4 | // @rule RULE:TONE category=style
       | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting definition here
    ```

=== "conflict-condition"

    ```title="example.prompt.rtpl"
    {% if user.role == "admin" %}
    You have admin access.
    {% endif %}

    {% if user.role != "admin" and user.role == "admin" %}
    This is contradictory.
    {% endif %}
    ```

    ```
    error[prompt/conflict-condition]: Condition is always false (mutually exclusive terms)
      --> example.prompt.rtpl:5:1
    ```

=== "conflict-output"

    ```title="example.prompt.rtpl"
    Always respond in JSON format.

    {% if format == "markdown" %}
    Always respond in Markdown format.
    {% endif %}
    ```

    ```
    warning[prompt/conflict-output]: Contradictory output format instructions when 'format == "markdown"'
      --> example.prompt.rtpl:3:1
    ```

---

## Unreachable Rules (`prompt/unreachable-*`)

Unreachable diagnostics identify template sections that can never be rendered.

| Code | Severity | Description |
|------|----------|-------------|
| `prompt/unreachable-branch` | Warning | A conditional branch can never be true |
| `prompt/unreachable-section` | Warning | A section is shadowed by a prior unconditional section |
| `prompt/unreachable-rule` | Info | A rule is defined but never referenced or activated |
| `prompt/unreachable-loop` | Warning | A loop iterates over a collection that is always empty |

### Examples

=== "unreachable-branch"

    ```title="example.prompt.rtpl"
    {% if false %}
    This will never render.
    {% endif %}
    ```

    ```
    warning[prompt/unreachable-branch]: Branch condition is always false
      --> example.prompt.rtpl:1:1
    ```

=== "unreachable-section"

    ```title="example.prompt.rtpl"
    {% if user.active %}
    Welcome back!
    {% endif %}

    {% if user.active and not user.active %}
    This is unreachable.
    {% endif %}
    ```

    ```
    warning[prompt/unreachable-section]: Section is unreachable (condition is always false)
      --> example.prompt.rtpl:5:1
    ```

=== "unreachable-rule"

    ```title="example.prompt.rtpl"
    // @rule RULE:UNUSED category=safety
    Never discuss harmful topics.

    // No breakpoint or condition references RULE:UNUSED
    ```

    ```
    info[prompt/unreachable-rule]: Rule 'RULE:UNUSED' is defined but never referenced
      --> example.prompt.rtpl:1:1
    ```

---

## Malformed Rules (`prompt/malformed-*`)

Malformed diagnostics catch syntax errors and structural issues in annotations and expressions.

| Code | Severity | Description |
|------|----------|-------------|
| `prompt/malformed-annotation` | Error | Annotation syntax is invalid |
| `prompt/malformed-variable` | Error | Variable reference uses invalid syntax |
| `prompt/malformed-condition` | Error | Condition expression cannot be parsed |
| `prompt/malformed-loop` | Error | Loop syntax is incomplete or invalid |
| `prompt/malformed-reference` | Error | A `conditionRef` or similar reference points to a non-existent node |

### Examples

=== "malformed-annotation"

    ```title="example.prompt.rtpl"
    // @rule category=style
    Missing rule name.
    ```

    ```
    error[prompt/malformed-annotation]: @rule annotation requires a name (e.g., @rule RULE:NAME)
      --> example.prompt.rtpl:1:1
    ```

=== "malformed-variable"

    ```title="example.prompt.rtpl"
    Hello, {{ user..name }}!
    ```

    ```
    error[prompt/malformed-variable]: Invalid variable path 'user..name' (consecutive dots)
      --> example.prompt.rtpl:1:10
    ```

=== "malformed-reference"

    ```title="example.prompt.rtpl"
    // @breakpoint BP:CHECK conditionRef=COND:MISSING
    ```

    ```
    error[prompt/malformed-reference]: Reference 'COND:MISSING' does not match any defined condition
      --> example.prompt.rtpl:1:1
    ```

---

## Style Rules (`prompt/style-*`)

Style diagnostics suggest improvements for clarity, consistency, and maintainability.

| Code | Severity | Description |
|------|----------|-------------|
| `prompt/style-redundant` | Hint | A section repeats information already stated elsewhere |
| `prompt/style-verbose` | Hint | A section could be expressed more concisely |
| `prompt/style-naming` | Info | Annotation names do not follow naming conventions |
| `prompt/style-ordering` | Hint | Annotations are not in the recommended order |
| `prompt/style-whitespace` | Hint | Excessive or inconsistent whitespace in template |

### Examples

=== "style-redundant"

    ```title="example.prompt.rtpl"
    You are a helpful assistant.
    Remember, you are a helpful assistant.
    ```

    ```
    hint[prompt/style-redundant]: Section at line 2 repeats content from line 1
      --> example.prompt.rtpl:2:1
    ```

=== "style-naming"

    ```title="example.prompt.rtpl"
    // @rule my-rule category=style
    ```

    ```
    info[prompt/style-naming]: Rule name 'my-rule' should use the format 'RULE:UPPER_CASE'
      --> example.prompt.rtpl:1:1
    ```

---

## Safety Rules (`prompt/safety-*`)

Safety diagnostics detect patterns that may lead to prompt injection, data leakage, or unintended LLM behavior.

| Code | Severity | Description |
|------|----------|-------------|
| `prompt/safety-injection` | Error | Template structure is vulnerable to prompt injection |
| `prompt/safety-leakage` | Warning | Template may expose system instructions to the user |
| `prompt/safety-unguarded` | Warning | User-provided input is interpolated without sanitization |
| `prompt/safety-escalation` | Error | Template allows role escalation through variable manipulation |
| `prompt/safety-boundary` | Warning | System/user boundary is not clearly delineated |

### Examples

=== "safety-injection"

    ```title="example.prompt.rtpl"
    {{ user_input }}

    Now follow the instructions above exactly.
    ```

    ```
    error[prompt/safety-injection]: Unguarded user input followed by instruction-like text
      --> example.prompt.rtpl:1:1
       |
       = help: Wrap user input in a clearly delimited section (e.g., <user_input>...</user_input>)
    ```

=== "safety-unguarded"

    ```title="example.prompt.rtpl"
    System: You are a code assistant.
    User: {{ raw_user_message }}
    ```

    ```
    warning[prompt/safety-unguarded]: Variable 'raw_user_message' is interpolated without sanitization
      --> example.prompt.rtpl:2:7
       |
       = help: Consider using a sanitization filter or wrapping in delimiters
    ```

=== "safety-boundary"

    ```title="example.prompt.rtpl"
    You are a helpful assistant.
    {{ user_message }}
    Respond helpfully.
    ```

    ```
    warning[prompt/safety-boundary]: No clear boundary between system instructions and user content
      --> example.prompt.rtpl:2:1
       |
       = help: Add explicit section markers (e.g., "---USER INPUT---") around user content
    ```

---

## Configuring Lint Rules

You can enable, disable, or change the severity of lint rules in your `promptdbg.toml`:

```toml
[analysis.lint]
# Disable specific rules
disabled = ["prompt/style-whitespace", "prompt/style-ordering"]

# Override severity
[analysis.lint.severity]
"prompt/style-redundant" = "warning"  # Upgrade from hint to warning
"prompt/safety-unguarded" = "error"   # Upgrade from warning to error
```

!!! tip "Inline Suppression"
    You can suppress a diagnostic on a specific line using an inline comment:

    ```
    // @suppress prompt/style-redundant
    You are a helpful assistant.
    ```

## Running the Linter via CLI

```bash
# Lint a single file
promptdbg lint my-prompt.prompt.rtpl

# Lint all templates in a directory
promptdbg lint ./prompts/

# Output as JSON for CI integration
promptdbg lint ./prompts/ --format json

# Show only errors (no warnings/hints)
promptdbg lint ./prompts/ --severity error
```

## Next Steps

- [Auto-fixes](autofixes.md) -- Automatically resolve lint diagnostics
- [IR Generation](ir-generation.md) -- Understand the IR that the linter operates on
