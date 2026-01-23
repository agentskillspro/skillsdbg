# Diagnostics

The PromptDbg extension provides real-time diagnostics for your `.prompt.rtpl` files. Errors, warnings, and informational hints appear inline as you type, helping you catch issues before running or debugging your templates.

---

## Diagnostic Categories

### Template Parse Errors

Parse errors are reported when the template syntax is malformed.

| Severity | Example | Message |
|----------|---------|---------|
| Error | `{{ user.name }` | Unclosed expression delimiter |
| Error | `{% if %}` | Missing condition in if block |
| Error | `{% for %}` | Missing iteration variable |
| Error | `{% endif` | Unclosed block delimiter |
| Error | `{{ | upper }}` | Empty expression before filter |

!!! failure "Parse Error Example"
    ```
    // @rule greet
    Hello, {{ user.name }
                        ^ Error: Expected '}}' to close expression
    ```

### Lint Warnings

Lint warnings identify potential issues that do not prevent execution but may indicate problems.

| Severity | Code | Message |
|----------|------|---------|
| Warning | `W001` | Undefined variable referenced |
| Warning | `W002` | Unused variable defined |
| Warning | `W003` | Unreachable code after unconditional return |
| Warning | `W004` | Duplicate annotation key |
| Warning | `W005` | Filter applied to incompatible type |
| Warning | `W006` | Missing `// @rule` annotation in file |

!!! warning "Lint Warning Example"
    ```
    // @rule process
    {{ user_name }}
       ^^^^^^^^^ Warning [W001]: Variable 'user_name' is not defined
                  in the current template context
    ```

### Provider Configuration Hints

Informational diagnostics help you configure providers correctly.

| Severity | Code | Message |
|----------|------|---------|
| Info | `I001` | Provider not configured (no API key found) |
| Info | `I002` | Model name not recognized for provider |
| Info | `I003` | Temperature value outside recommended range |
| Hint | `H001` | Consider adding `// @model` annotation |
| Hint | `H002` | Consider adding `// @temperature` annotation |

!!! info "Provider Hint Example"
    ```
    // @rule summarize
    // @provider openai
       ^^^^^^^^^^^^^^^^ Info [I001]: OPENAI_API_KEY not found in
                         environment. Set it to enable this provider.
    ```

---

## Diagnostic Display

### Inline Decorations

Diagnostics appear directly in the editor:

- **Errors**: Red squiggly underline
- **Warnings**: Yellow squiggly underline
- **Info/Hints**: Blue dots or faded text

### Problems Panel

All diagnostics are also listed in the Problems panel (++ctrl+shift+m++):

```
PROBLEMS
  template.prompt.rtpl
    Error   [line 5]  Unclosed expression delimiter
    Warning [line 12] Variable 'user_name' is not defined
    Info    [line 2]  OPENAI_API_KEY not found in environment
```

### Hover Information

Hovering over a diagnostic underline shows the full message with details:

```
Variable 'user_name' is not defined in the current template context.

Did you mean 'user.name'?

Source: PromptDbg (W001)
```

---

## Quick Fixes

Some diagnostics offer quick fixes accessible via ++ctrl+period++ or the lightbulb icon:

| Diagnostic | Quick Fix |
|-----------|-----------|
| Undefined variable (similar name exists) | Replace with suggested variable |
| Missing annotation | Insert annotation template |
| Unclosed delimiter | Insert closing delimiter |
| Duplicate annotation | Remove duplicate |
| Unused variable | Remove variable or add ignore comment |

!!! example "Quick Fix in Action"
    ```
    // Before quick fix:
    {{ user_name }}
       ^^^^^^^^^ Did you mean 'user.name'?

    // After applying quick fix:
    {{ user.name }}
    ```

---

## Diagnostic Timing

Diagnostics update in real-time as you edit:

| Event | Delay | Scope |
|-------|-------|-------|
| Character typed | 300ms debounce | Current expression/block |
| Line changed | 500ms debounce | Affected rules |
| File saved | Immediate | Full file |
| File opened | Immediate | Full file |

!!! note "Incremental Updates"
    The language server uses incremental document sync. Only the changed portions of the file are re-analyzed, making diagnostics responsive even in large files.

---

## Configuration

### Severity Overrides

You can adjust diagnostic severity levels in your settings:

```json
{
  "promptdbg.diagnostics.enabled": true,
  "promptdbg.diagnostics.severity": {
    "W001": "error",
    "W002": "hint",
    "I001": "off"
  }
}
```

### Suppressing Diagnostics

Suppress specific diagnostics inline with a comment:

```
{# promptdbg-ignore W001 #}
{{ dynamic_variable }}
```

Or suppress all diagnostics for a block:

```
{# promptdbg-ignore-start #}
{{ unresolved_var_1 }}
{{ unresolved_var_2 }}
{# promptdbg-ignore-end #}
```

---

## Diagnostic Codes Reference

| Code | Category | Severity | Description |
|------|----------|----------|-------------|
| `E001` | Parse | Error | Unclosed delimiter |
| `E002` | Parse | Error | Invalid block syntax |
| `E003` | Parse | Error | Unexpected token |
| `E004` | Parse | Error | Invalid annotation format |
| `W001` | Lint | Warning | Undefined variable |
| `W002` | Lint | Warning | Unused variable |
| `W003` | Lint | Warning | Unreachable code |
| `W004` | Lint | Warning | Duplicate annotation |
| `W005` | Lint | Warning | Type mismatch in filter |
| `W006` | Lint | Warning | Missing rule annotation |
| `I001` | Provider | Info | Provider not configured |
| `I002` | Provider | Info | Unknown model name |
| `I003` | Provider | Info | Value out of range |
| `H001` | Hint | Hint | Suggest model annotation |
| `H002` | Hint | Hint | Suggest temperature annotation |
