# promptdbg breakpoints

## Synopsis

```
promptdbg breakpoints [OPTIONS] <FILE>
```

## Description

Analyze a prompt file and suggest optimal breakpoint locations for debugging. The `breakpoints` command examines the IR structure, identifies key decision points, template boundaries, and constraint nodes, then recommends where to place breakpoints for effective debugging sessions.

Each suggestion includes a confidence score indicating how useful the breakpoint is likely to be, along with a rationale explaining why the location is significant.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to analyze for breakpoint suggestions |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

## Output

Each breakpoint suggestion includes:

| Field | Description |
|-------|-------------|
| `node_id` | The IR node ID where the breakpoint should be set |
| `type` | Node type at the suggested location |
| `span` | Source file location (line and column) |
| `confidence` | Confidence score from 0.0 to 1.0 |
| `reason` | Explanation of why this location is useful for debugging |
| `category` | Suggestion category (see below) |

### Suggestion Categories

| Category | Description |
|----------|-------------|
| `template_boundary` | Transition between template sections |
| `rule_entry` | Entry point of a rule definition |
| `constraint` | Constraint that affects LLM behavior |
| `conditional` | Conditional or branching logic |
| `variable_injection` | Point where external variables are injected |

## Examples

### Basic Usage

Get breakpoint suggestions for a prompt file:

```bash
promptdbg breakpoints prompt.md
```

??? example "Pretty Output"
    ```
    Breakpoint Suggestions for: prompt.md

    #1 [confidence: 0.95] node[0] @ line 1
        Category: rule_entry
        Type: RuleDefinition (system_prompt)
        Reason: Entry point of the primary system prompt rule

    #2 [confidence: 0.88] node[2] @ line 3
        Category: variable_injection
        Type: Variable (name)
        Reason: Template variable injection - inspect resolved value

    #3 [confidence: 0.82] node[3] @ line 7
        Category: rule_entry
        Type: ResponseRule
        Reason: Response constraints defined here affect LLM output

    #4 [confidence: 0.75] node[4] @ line 8
        Category: constraint
        Type: Constraint (max_tokens: 500)
        Reason: Token limit constraint may cause truncation

    4 suggestions (avg confidence: 0.85)
    ```

### JSON Output

Get machine-readable suggestions:

```bash
promptdbg breakpoints prompt.md --format json
```

??? example "JSON Output"
    ```json
    {
      "file": "prompt.md",
      "suggestions": [
        {
          "node_id": 0,
          "type": "RuleDefinition",
          "metadata": { "role": "system_prompt" },
          "span": { "start": { "line": 1, "col": 1 }, "end": { "line": 15, "col": 3 } },
          "confidence": 0.95,
          "category": "rule_entry",
          "reason": "Entry point of the primary system prompt rule"
        },
        {
          "node_id": 2,
          "type": "Variable",
          "metadata": { "name": "name" },
          "span": { "start": { "line": 3, "col": 5 }, "end": { "line": 3, "col": 15 } },
          "confidence": 0.88,
          "category": "variable_injection",
          "reason": "Template variable injection - inspect resolved value"
        }
      ],
      "summary": {
        "total": 4,
        "average_confidence": 0.85,
        "by_category": {
          "rule_entry": 2,
          "variable_injection": 1,
          "constraint": 1
        }
      }
    }
    ```

### Use with Debug Command

Apply suggestions directly in a debug session:

```bash
# First, get suggestions
promptdbg breakpoints prompt.md

# Then start debugging and set breakpoints at suggested nodes
promptdbg debug prompt.md --stop-on-entry
```

```
dbg> breakpoint 0
dbg> breakpoint 2
dbg> breakpoint 3
dbg> continue
```

### Filter High-Confidence Suggestions

Use JSON output with jq to filter by confidence:

```bash
promptdbg breakpoints prompt.md --format json | \
  jq '.suggestions[] | select(.confidence > 0.8)'
```

### Extract Node IDs for Scripting

```bash
promptdbg breakpoints prompt.md --format json | \
  jq -r '.suggestions[].node_id'
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Suggestions generated successfully |
| `1` | General error (file parse failure) |
| `2` | Invalid arguments or missing file |

## See Also

- [promptdbg debug](debug.md) - Start an interactive debug session
- [promptdbg analyze](analyze.md) - View the full IR tree structure
- [promptdbg dap](dap.md) - Editor-integrated debugging via DAP
- [Global Options](global-options.md) - Common options for all commands
