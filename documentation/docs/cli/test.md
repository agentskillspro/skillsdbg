# promptdbg test

## Synopsis

```
promptdbg test [OPTIONS] <FILE>
```

## Description

Generate test cases for the rules defined in a prompt file. The `test` command analyzes the prompt's rule structure and produces test scenarios that exercise different branches, constraints, and edge cases.

Generated tests include input contexts, expected behaviors, and assertions that can be used to validate prompt behavior across changes. This enables regression testing for prompt engineering workflows.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to generate tests for |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--node <ID>` | | Target a specific rule node by ID (generates tests only for that node) |
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! info "Node IDs"
    Node IDs correspond to the IR node identifiers shown by `promptdbg analyze`. Use `analyze` first to identify which nodes you want to generate tests for.

## Test Output Structure

Each generated test case includes:

| Field | Description |
|-------|-------------|
| `name` | Descriptive name for the test scenario |
| `node_id` | The rule node this test targets |
| `context` | Input template variables for the test |
| `assertions` | Expected behaviors to verify |
| `description` | Human-readable explanation of what the test validates |
| `category` | Test category: `positive`, `negative`, `edge_case`, `boundary` |

### Assertion Types

| Type | Description |
|------|-------------|
| `contains` | Response should contain the specified text |
| `not_contains` | Response should not contain the specified text |
| `matches_format` | Response should match format constraints (e.g., markdown, JSON) |
| `token_limit` | Response should stay within token bounds |
| `variable_resolved` | Template variable should resolve to expected value |

## Examples

### Generate All Tests

Generate tests for all rules in a prompt file:

```bash
promptdbg test prompt.md
```

??? example "Pretty Output"
    ```
    Test Cases for: prompt.md

    [1] positive: Basic name interpolation (node 2)
        Context: {"name": "Alice", "language": "Python"}
        Asserts:
          - contains: "Alice"
          - contains: "Python"
          - matches_format: markdown

    [2] negative: Missing required variable (node 2)
        Context: {"language": "Python"}
        Asserts:
          - error: unresolved_variable

    [3] edge_case: Empty string variable (node 2)
        Context: {"name": "", "language": "Python"}
        Asserts:
          - not_contains: "undefined"
          - not_contains: "null"

    [4] boundary: Maximum length input (node 3)
        Context: {"name": "A very long name...", "language": "Python"}
        Asserts:
          - token_limit: 500

    Generated 4 test cases for 2 rule nodes.
    ```

### Target Specific Node

Generate tests only for a specific rule:

```bash
promptdbg test prompt.md --node 3
```

### JSON Output

Get structured test cases for integration with test frameworks:

```bash
promptdbg test prompt.md --format json
```

??? example "JSON Output"
    ```json
    {
      "file": "prompt.md",
      "test_cases": [
        {
          "name": "Basic name interpolation",
          "node_id": 2,
          "category": "positive",
          "description": "Verifies that template variables are correctly interpolated in the system prompt",
          "context": {
            "name": "Alice",
            "language": "Python"
          },
          "assertions": [
            { "type": "contains", "value": "Alice" },
            { "type": "contains", "value": "Python" },
            { "type": "matches_format", "value": "markdown" }
          ]
        },
        {
          "name": "Missing required variable",
          "node_id": 2,
          "category": "negative",
          "description": "Ensures proper error handling when a required variable is not provided",
          "context": {
            "language": "Python"
          },
          "assertions": [
            { "type": "error", "value": "unresolved_variable" }
          ]
        }
      ],
      "summary": {
        "total": 4,
        "by_category": {
          "positive": 1,
          "negative": 1,
          "edge_case": 1,
          "boundary": 1
        },
        "nodes_covered": [2, 3]
      }
    }
    ```

### Export for Test Runner

Generate tests and save for later execution:

```bash
promptdbg test prompt.md --format json > tests/prompt-tests.json
```

### Combine with Run for Validation

Execute generated test contexts against the prompt:

```bash
promptdbg test prompt.md --format json | \
  jq -r '.test_cases[0].context | @json' | \
  xargs -I {} promptdbg run prompt.md --context '{}'
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Test cases generated successfully |
| `1` | General error (file parse failure) |
| `2` | Invalid arguments, missing file, or invalid node ID |

## See Also

- [promptdbg analyze](analyze.md) - View IR nodes and their IDs
- [promptdbg run](run.md) - Execute prompts with test contexts
- [promptdbg render](render.md) - Verify template rendering with test contexts
- [Global Options](global-options.md) - Common options for all commands
