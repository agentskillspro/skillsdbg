# promptdbg analyze

## Synopsis

```
promptdbg analyze [OPTIONS] <FILE>
```

## Description

Parse a prompt file, generate its Intermediate Representation (IR), and run lint diagnostics. The `analyze` command performs static analysis on prompt files without executing them against an LLM provider.

The output includes both the IR tree structure and any diagnostic messages (warnings, errors, suggestions) identified by the built-in lint rules. This is useful for validating prompt files before execution, integrating into CI pipelines, and understanding the structure of complex prompts.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to analyze |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

## Output Structure

The analysis output consists of two sections:

### IR (Intermediate Representation)

The IR is a tree structure representing the parsed prompt file. Each node has:

- **id** - Unique node identifier
- **type** - Node type (e.g., `RuleDefinition`, `TemplateBlock`, `Constraint`)
- **span** - Source location (line and column range)
- **children** - Nested child nodes
- **metadata** - Type-specific properties

### Diagnostics

Each diagnostic includes:

- **severity** - One of `error`, `warning`, `info`, `hint`
- **message** - Human-readable description of the issue
- **span** - Source location where the issue was detected
- **code** - Machine-readable diagnostic code (e.g., `E001`, `W003`)
- **fix** - Optional suggested fix (available via `promptdbg fix`)

## Examples

### Basic Analysis

Analyze a prompt file with pretty output:

```bash
promptdbg analyze prompt.md
```

??? example "Pretty Output"
    ```
    IR Tree:
      [0] RuleDefinition (system_prompt) @ 1:1-15:3
        [1] TemplateBlock @ 2:1-5:3
          [2] Variable (name) @ 3:5-3:15
        [3] ResponseRule @ 7:1-10:3
          [4] Constraint (max_tokens: 500) @ 8:5-8:25
          [5] Constraint (format: markdown) @ 9:5-9:24

    Diagnostics:
      warning[W003]: Unused template variable 'language' @ 1:1
      info[I001]: Consider adding a temperature constraint @ 7:1-10:3

    2 diagnostics (0 errors, 1 warning, 1 info)
    ```

### JSON Output

Generate machine-readable analysis output:

```bash
promptdbg analyze prompt.md --format json
```

??? example "JSON Output"
    ```json
    {
      "ir": {
        "root": {
          "id": 0,
          "type": "RuleDefinition",
          "metadata": { "role": "system_prompt" },
          "span": { "start": { "line": 1, "col": 1 }, "end": { "line": 15, "col": 3 } },
          "children": [
            {
              "id": 1,
              "type": "TemplateBlock",
              "span": { "start": { "line": 2, "col": 1 }, "end": { "line": 5, "col": 3 } },
              "children": [
                {
                  "id": 2,
                  "type": "Variable",
                  "metadata": { "name": "name" },
                  "span": { "start": { "line": 3, "col": 5 }, "end": { "line": 3, "col": 15 } },
                  "children": []
                }
              ]
            }
          ]
        }
      },
      "diagnostics": [
        {
          "severity": "warning",
          "code": "W003",
          "message": "Unused template variable 'language'",
          "span": { "start": { "line": 1, "col": 1 }, "end": { "line": 1, "col": 1 } },
          "fix": null
        }
      ],
      "summary": {
        "total": 2,
        "errors": 0,
        "warnings": 1,
        "info": 1,
        "hints": 0
      }
    }
    ```

### CI Pipeline Integration

Use JSON output and exit codes for CI checks:

```bash
promptdbg analyze prompt.md --format json || echo "Analysis found errors"
```

!!! tip "CI/CD Integration"
    The `analyze` command exits with code `5` when diagnostics include at least one error-severity issue. Warnings and info messages do not cause a non-zero exit.

### Verbose Analysis

Include parser debug information:

```bash
promptdbg analyze prompt.md -v
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Analysis completed with no errors (warnings/info may be present) |
| `1` | General runtime error (file parse failure) |
| `2` | Invalid arguments or missing file |
| `5` | Analysis completed with at least one error-severity diagnostic |

## See Also

- [promptdbg fix](fix.md) - Preview or apply suggested fixes from analysis
- [promptdbg render](render.md) - Render templates to verify output
- [promptdbg breakpoints](breakpoints.md) - Get breakpoint suggestions based on IR
- [Global Options](global-options.md) - Common options for all commands
