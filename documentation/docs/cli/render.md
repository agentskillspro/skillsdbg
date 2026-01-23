# promptdbg render

## Synopsis

```
promptdbg render [OPTIONS] <FILE>
```

## Description

Render a prompt template without executing it against an LLM provider. The `render` command resolves all template variables, evaluates template expressions, and outputs the final composed prompt text.

This is useful for verifying that templates produce the expected output before spending API credits on LLM calls, and for inspecting how context values are interpolated into the prompt structure.

The output includes both the rendered text and variable resolution tracking, showing which variables were used, which were provided but unused, and which were expected but missing.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to render |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--context <JSON>` | | Inline JSON object providing template variable values |
| `--context-file <PATH>` | | Path to a JSON file containing template variable values |
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! info "Context Resolution Order"
    When both `--context` and `--context-file` are provided, inline JSON values are merged on top of file-based context, allowing selective overrides.

## Output

### Pretty Format

In pretty mode, the rendered prompt text is output directly, followed by a tracking summary showing variable resolution status.

### JSON Format

The JSON output includes:

- **rendered** - The fully rendered prompt text
- **variables** - Resolution tracking for each variable
- **warnings** - Any issues encountered during rendering (e.g., missing optional variables)
- **elapsed_ms** - Rendering time in milliseconds

## Examples

### Basic Render

Render a prompt with inline context:

```bash
promptdbg render prompt.md --context '{"name": "Alice", "task": "summarize"}'
```

??? example "Pretty Output"
    ```
    === Rendered Prompt ===

    You are a helpful assistant. The user's name is Alice.

    Please summarize the following content in a concise manner.

    === Variable Tracking ===
    [resolved] name = "Alice"
    [resolved] task = "summarize"

    Rendered in 1ms
    ```

### With Context File

Load variables from an external file:

```bash
promptdbg render prompt.md --context-file scenarios/test-case-1.json
```

### JSON Output

Get structured output for programmatic use:

```bash
promptdbg render prompt.md --context '{"name": "Bob"}' --format json
```

??? example "JSON Output"
    ```json
    {
      "rendered": "You are a helpful assistant. The user's name is Bob.\n\nPlease help with the following request.\n",
      "variables": {
        "resolved": [
          { "name": "name", "value": "Bob", "span": { "line": 3, "col": 45 } }
        ],
        "missing": [
          { "name": "task", "default_used": true, "default_value": "help", "span": { "line": 5, "col": 8 } }
        ],
        "unused": []
      },
      "warnings": [
        "Variable 'task' used default value 'help'"
      ],
      "elapsed_ms": 1
    }
    ```

### Override Context File with Inline Values

```bash
promptdbg render prompt.md \
  --context-file base-vars.json \
  --context '{"name": "Override Name"}'
```

### Dry-Run Before Execution

Preview what will be sent to the LLM:

```bash
# Preview the rendered prompt
promptdbg render prompt.md --context-file prod-vars.json

# If satisfied, execute it
promptdbg run prompt.md --context-file prod-vars.json
```

!!! tip "Workflow Tip"
    Use `render` as a pre-flight check before `run` to avoid wasting API credits on incorrectly templated prompts.

### Detect Missing Variables

```bash
promptdbg render prompt.md --context '{}' --format json | jq '.variables.missing'
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Template rendered successfully (warnings may be present) |
| `1` | Render error (unresolvable variable with no default, syntax error) |
| `2` | Invalid arguments or missing file |

## See Also

- [promptdbg run](run.md) - Execute rendered prompt against an LLM
- [promptdbg analyze](analyze.md) - Static analysis without rendering
- [promptdbg debug](debug.md) - Debug with `--template-only` for interactive rendering
- [Global Options](global-options.md) - Common options for all commands
