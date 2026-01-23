# promptdbg debug

## Synopsis

```
promptdbg debug [OPTIONS] <FILE>
```

## Description

Start an interactive debugging session for a prompt file. The `debug` command provides a step-through debugging experience for prompt execution, allowing you to set breakpoints, inspect template state, examine intermediate representations, and control execution flow.

The debugger pauses at breakpoints and presents an interactive console where you can inspect variables, step through rule nodes, evaluate expressions, and continue or abort execution.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to debug |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--context <JSON>` | | Inline JSON object providing template variable values |
| `--context-file <PATH>` | | Path to a JSON file containing template variable values |
| `--template-only` | | Debug template rendering only (no LLM calls) |
| `--stop-on-entry` | | Break immediately at the first node before execution |
| `--format <FORMAT>` | | Output format for inspection results: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! warning "Interactive Mode"
    The `debug` command requires an interactive terminal (TTY). It cannot be used in non-interactive pipelines. For automated debugging scenarios, use the [DAP server](dap.md) instead.

## Interactive Controls

Once the debugger pauses at a breakpoint, the following commands are available:

| Command | Short | Description |
|---------|-------|-------------|
| `continue` | `c` | Resume execution until the next breakpoint |
| `step` | `s` | Step to the next rule node |
| `next` | `n` | Step over (skip children of current node) |
| `inspect` | `i` | Display current node state and variables |
| `vars` | `v` | Show all template variables and their current values |
| `ir` | | Display the IR representation of the current node |
| `breakpoint <ID>` | `b <ID>` | Set a breakpoint at the specified node ID |
| `delete <ID>` | `d <ID>` | Remove breakpoint at the specified node ID |
| `list` | `l` | List all active breakpoints |
| `eval <EXPR>` | `e <EXPR>` | Evaluate a template expression in current scope |
| `backtrace` | `bt` | Show the execution stack trace |
| `quit` | `q` | Abort the debugging session |

## Examples

### Basic Debug Session

Start debugging with stop-on-entry:

```bash
promptdbg debug prompt.md --stop-on-entry
```

??? example "Session Transcript"
    ```
    PromptDbg Debugger v0.1.0
    Loaded: prompt.md (5 nodes)
    Stopped at entry: node[0] (RuleDefinition)

    dbg> inspect
    Node: RuleDefinition
      ID: 0
      Type: system_prompt
      Children: 2

    dbg> step
    Stopped at: node[1] (TemplateBlock)

    dbg> vars
    Variables:
      name = "Alice"
      language = "Python"

    dbg> continue
    Execution complete.
    ```

### Template-Only Debugging

Debug template rendering without making LLM calls:

```bash
promptdbg debug prompt.md --template-only --context '{"user": "Bob"}'
```

### With Context File

```bash
promptdbg debug prompt.md --context-file test-vars.json --stop-on-entry
```

### Debugging a Specific Section

Combine with stop-on-entry to navigate to a specific area:

```bash
promptdbg debug complex-prompt.md --stop-on-entry
```

Then use breakpoint commands interactively:

```
dbg> breakpoint 3
Breakpoint set at node[3] (ResponseRule)
dbg> continue
Stopped at: node[3] (ResponseRule)
dbg> ir
{
  "type": "ResponseRule",
  "constraints": ["max_tokens: 500", "format: markdown"],
  "parent": 1
}
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Debug session completed or exited normally |
| `1` | General runtime error during debugging |
| `2` | Invalid arguments or missing file |
| `3` | Configuration error |
| `4` | Provider error (when not in template-only mode) |

## See Also

- [promptdbg run](run.md) - Execute without debugging
- [promptdbg breakpoints](breakpoints.md) - Get suggested breakpoint locations
- [promptdbg dap](dap.md) - Debug Adapter Protocol for editor integration
- [Global Options](global-options.md) - Common options for all commands
