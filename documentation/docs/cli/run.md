# promptdbg run

## Synopsis

```
promptdbg run [OPTIONS] <FILE>
```

## Description

Execute a prompt file against a configured LLM provider. The `run` command parses the prompt file, resolves template variables, sends the composed prompt to the provider, and displays the response.

This is the primary command for testing prompts end-to-end. It performs template rendering, applies any configured rules, and streams the LLM response to stdout.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to execute |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--context <JSON>` | | Inline JSON object providing template variable values |
| `--context-file <PATH>` | | Path to a JSON file containing template variable values |
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! info "Context Resolution"
    When both `--context` and `--context-file` are provided, the inline JSON values take precedence and are merged on top of the file-based context.

## Examples

### Basic Execution

Run a prompt file with default settings:

```bash
promptdbg run prompt.md
```

### With Inline Context

Provide template variables as inline JSON:

```bash
promptdbg run prompt.md --context '{"name": "Alice", "language": "Python"}'
```

### With Context File

Load template variables from a JSON file:

```bash
promptdbg run prompt.md --context-file vars.json
```

### JSON Output

Capture the full response including metadata in JSON format:

```bash
promptdbg run prompt.md --format json
```

??? example "JSON Output Structure"
    ```json
    {
      "response": {
        "content": "The LLM response text...",
        "model": "gpt-4",
        "provider": "openai",
        "usage": {
          "prompt_tokens": 150,
          "completion_tokens": 89,
          "total_tokens": 239
        }
      },
      "template": {
        "variables_resolved": ["name", "language"],
        "render_time_ms": 2
      },
      "elapsed_ms": 1523
    }
    ```

### Verbose Mode

Enable debug logging for troubleshooting:

```bash
promptdbg run prompt.md --context '{"topic": "rust"}' -v
```

### Pipeline Usage

Pipe JSON output into other tools:

```bash
promptdbg run prompt.md --format json | jq '.response.content'
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Prompt executed successfully |
| `1` | General runtime error |
| `2` | Invalid arguments or missing file |
| `3` | Configuration error (no provider available) |
| `4` | Provider error (API failure, timeout, rate limit) |

## See Also

- [promptdbg render](render.md) - Render template without LLM execution
- [promptdbg debug](debug.md) - Interactive debugging with breakpoints
- [promptdbg analyze](analyze.md) - Static analysis of prompt files
- [Global Options](global-options.md) - Common options for all commands
