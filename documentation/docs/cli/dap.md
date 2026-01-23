# promptdbg dap

## Synopsis

```
promptdbg dap [OPTIONS]
```

## Description

Start the PromptDbg Debug Adapter Protocol (DAP) daemon. The DAP server enables rich debugging experiences for prompt files within editors that support the Debug Adapter Protocol, such as VS Code, Neovim (nvim-dap), and Emacs (dap-mode).

The server communicates over stdio (stdin/stdout) using the DAP wire protocol and provides the same debugging capabilities as `promptdbg debug` but integrated into the editor's debugging UI.

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--verbose` | `-v` | Enable debug logging (written to stderr) |
| `--config <PATH>` | | Path to configuration file |

!!! info "Transport"
    The DAP server exclusively uses stdio transport. DAP messages are read from stdin and written to stdout. Diagnostic and log output goes to stderr.

## Capabilities

The PromptDbg DAP server advertises the following capabilities:

| Capability | Description |
|------------|-------------|
| `supportsConfigurationDoneRequest` | Supports deferred launch configuration |
| `supportsFunctionBreakpoints` | Breakpoints on rule node types |
| `supportsConditionalBreakpoints` | Breakpoints with expression conditions |
| `supportsHitConditionalBreakpoints` | Breakpoints with hit count conditions |
| `supportsEvaluateForHovers` | Evaluate expressions on hover |
| `supportsStepBack` | Step backward through execution history |
| `supportsSetVariable` | Modify template variables during debugging |
| `supportsSteppingGranularity` | Step by node, line, or instruction |
| `supportsBreakpointLocationsRequest` | Query valid breakpoint positions |

## Launch Configuration

The DAP server supports the following launch request attributes:

| Attribute | Type | Required | Description |
|-----------|------|----------|-------------|
| `program` | string | Yes | Path to the prompt file to debug |
| `context` | object | No | Template variables as a JSON object |
| `contextFile` | string | No | Path to a JSON file with template variables |
| `templateOnly` | boolean | No | Debug template rendering only (no LLM calls) |
| `stopOnEntry` | boolean | No | Break at the first node before execution |

## Editor Integration

### VS Code

Add a launch configuration to `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug Prompt",
      "program": "${file}",
      "context": {
        "name": "Alice",
        "language": "Python"
      },
      "stopOnEntry": true
    },
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug Template Only",
      "program": "${file}",
      "contextFile": "${workspaceFolder}/test-vars.json",
      "templateOnly": true,
      "stopOnEntry": true
    }
  ]
}
```

!!! tip "VS Code Extension"
    The PromptDbg VS Code extension registers the `promptdbg` debug type automatically. Install the extension for the best experience.

### Neovim (nvim-dap)

Add to your Neovim configuration:

```lua
local dap = require('dap')

dap.adapters.promptdbg = {
  type = 'executable',
  command = 'promptdbg',
  args = { 'dap' },
}

dap.configurations.markdown = {
  {
    type = 'promptdbg',
    request = 'launch',
    name = 'Debug Prompt',
    program = '${file}',
    stopOnEntry = true,
    context = {
      name = 'Alice',
    },
  },
  {
    type = 'promptdbg',
    request = 'launch',
    name = 'Debug Template Only',
    program = '${file}',
    templateOnly = true,
    stopOnEntry = true,
  },
}
```

### Emacs (dap-mode)

```elisp
(require 'dap-mode)

(dap-register-debug-provider "promptdbg"
  (lambda (conf)
    (plist-put conf :dap-server-path '("promptdbg" "dap"))
    conf))

(dap-register-debug-template "PromptDbg: Debug Prompt"
  (list :type "promptdbg"
        :request "launch"
        :name "Debug Prompt"
        :program (buffer-file-name)
        :stopOnEntry t))
```

## DAP Events

The server emits the following custom DAP events:

| Event | Description |
|-------|-------------|
| `promptdbg/nodeEnter` | Fired when execution enters a new IR node |
| `promptdbg/variableResolved` | Fired when a template variable is resolved |
| `promptdbg/llmRequest` | Fired before sending a request to the LLM |
| `promptdbg/llmResponse` | Fired when the LLM response is received |

## Examples

### Direct Launch (Testing)

Start the DAP server for testing:

```bash
promptdbg dap
```

### With Verbose Logging

Debug DAP communication:

```bash
promptdbg dap -v 2>/tmp/promptdbg-dap.log
```

### Verify Server Responds

Send an initialize request:

```bash
echo '{"seq":1,"type":"request","command":"initialize","arguments":{"adapterID":"promptdbg"}}' | promptdbg dap
```

## Debugging Workflow

A typical DAP debugging session follows this sequence:

1. Editor launches `promptdbg dap` as a child process
2. Editor sends `initialize` request
3. Server responds with capabilities
4. Editor sends `launch` request with prompt file path and configuration
5. Server parses the file, sets up breakpoints, and begins execution
6. Server sends `stopped` events at breakpoints
7. Editor queries variables, evaluates expressions, and controls execution
8. Session ends with `disconnect` request

```
Editor                          DAP Server
  |                                 |
  |--- initialize --->              |
  |<-- initialize response ---      |
  |--- launch --->                  |
  |<-- initialized event ---        |
  |--- setBreakpoints --->          |
  |<-- setBreakpoints response ---  |
  |--- configurationDone --->       |
  |<-- stopped event ---            |
  |--- variables --->               |
  |<-- variables response ---       |
  |--- continue --->                |
  |<-- terminated event ---         |
  |--- disconnect --->              |
  |                                 |
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Server shut down cleanly (received disconnect) |
| `1` | Server crashed or encountered fatal error |
| `2` | Invalid arguments |
| `3` | Configuration error |

## See Also

- [promptdbg debug](debug.md) - Interactive CLI debugger
- [promptdbg lsp](lsp.md) - Language Server Protocol daemon
- [promptdbg breakpoints](breakpoints.md) - Get breakpoint suggestions
- [Global Options](global-options.md) - Common options for all commands
