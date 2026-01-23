# DAP Commands

This page documents all Debug Adapter Protocol commands supported by the PromptDbg debug server.

## Lifecycle Commands

### initialize

Initialize the debug adapter, exchanging capabilities.

**Request:**

```json
{
  "command": "initialize",
  "arguments": {
    "clientID": "vscode",
    "adapterID": "promptdbg",
    "linesStartAt1": true,
    "columnsStartAt1": true,
    "supportsVariableType": true,
    "supportsEvaluateForHovers": true
  }
}
```

**Response:**

```json
{
  "body": {
    "supportsConfigurationDoneRequest": true,
    "supportsFunctionBreakpoints": false,
    "supportsConditionalBreakpoints": true,
    "supportsEvaluateForHovers": true,
    "supportsStepBack": true,
    "supportsSetVariable": true,
    "supportsRestartRequest": true,
    "supportsTerminateRequest": true
  }
}
```

### Supported Capabilities

| Capability | Supported | Description |
|-----------|-----------|-------------|
| `supportsConfigurationDoneRequest` | Yes | Client must send `configurationDone` |
| `supportsConditionalBreakpoints` | Yes | Breakpoints with conditions |
| `supportsEvaluateForHovers` | Yes | Evaluate expressions on hover |
| `supportsStepBack` | Yes | Step backward through trace |
| `supportsSetVariable` | Yes | Modify context variables |
| `supportsRestartRequest` | Yes | Restart execution |
| `supportsTerminateRequest` | Yes | Terminate execution |
| `supportsFunctionBreakpoints` | No | Not applicable to prompts |

---

### launch

Start a new debug session with the specified configuration.

**Request:**

```json
{
  "command": "launch",
  "arguments": {
    "program": "/workspace/system.prompt",
    "context": {
      "user_name": "Alice",
      "user_role": "admin"
    },
    "templateOnly": false,
    "stopOnEntry": true,
    "provider": {
      "kind": "anthropic",
      "model": "claude-sonnet-4-20250514",
      "apiKeyEnv": "ANTHROPIC_API_KEY"
    }
  }
}
```

**Launch Arguments:**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `program` | `string` | Yes | Path to the prompt file |
| `context` | `object` | No | Template variable values |
| `templateOnly` | `boolean` | No | Skip LLM execution (default: `false`) |
| `stopOnEntry` | `boolean` | No | Pause before execution (default: `false`) |
| `provider` | `object` | No | Provider configuration override |
| `provider.kind` | `string` | No | Provider kind (`openai`, `anthropic`, etc.) |
| `provider.model` | `string` | No | Model identifier |
| `provider.apiKeyEnv` | `string` | No | Environment variable for API key |

**Behavior:**

1. Reads prompt file from `program` path
2. Parses annotations and generates IR
3. Sets up execution with provided context
4. If `stopOnEntry`, emits `stopped` event with reason `"entry"`
5. Otherwise, begins execution

---

### configurationDone

Signal that the client has finished initial configuration (breakpoints, etc.).

**Request:**

```json
{
  "command": "configurationDone"
}
```

**Behavior:** Starts execution if not already paused at entry.

---

### disconnect

End the debug session and clean up resources.

**Request:**

```json
{
  "command": "disconnect",
  "arguments": {
    "terminateDebuggee": true
  }
}
```

---

## Breakpoint Commands

### setBreakpoints

Set breakpoints for a source file, replacing any previously set breakpoints.

**Request:**

```json
{
  "command": "setBreakpoints",
  "arguments": {
    "source": {
      "path": "/workspace/system.prompt"
    },
    "breakpoints": [
      { "line": 10 },
      { "line": 20, "condition": "user_role == \"admin\"" },
      { "line": 30 }
    ]
  }
}
```

**Response:**

```json
{
  "body": {
    "breakpoints": [
      { "id": 1, "verified": true, "line": 10 },
      { "id": 2, "verified": true, "line": 20, "message": "Conditional: user_role == \"admin\"" },
      { "id": 3, "verified": false, "line": 30, "message": "No IR node at this line" }
    ]
  }
}
```

**Breakpoint Verification:**

| Status | Meaning |
|--------|---------|
| `verified: true` | Breakpoint is at a valid location (within an IR node) |
| `verified: false` | Breakpoint location has no associated IR node; may not hit |

!!! info "Breakpoint Adjustment"
    If a breakpoint is set on a line between IR nodes, the server may adjust
    it to the nearest node boundary. The response includes the actual line.

---

## Execution Control Commands

### continue

Resume execution after a pause.

**Request:**

```json
{
  "command": "continue",
  "arguments": {
    "threadId": 1
  }
}
```

**Behavior:** Resumes execution until the next breakpoint or completion.

---

### next

Step to the next trace step (step over).

**Request:**

```json
{
  "command": "next",
  "arguments": {
    "threadId": 1
  }
}
```

**Behavior:** Advances to the next `TraceStep` in the execution trace. Emits `stopped` event with reason `"step"`.

---

### stepIn

Step into a node's execution (currently same as `next` for prompts).

**Request:**

```json
{
  "command": "stepIn",
  "arguments": {
    "threadId": 1
  }
}
```

**Behavior:** For prompt debugging, behaves identically to `next`.

---

### stepOut

Step out of the current node (advance to the next node boundary).

**Request:**

```json
{
  "command": "stepOut",
  "arguments": {
    "threadId": 1
  }
}
```

**Behavior:** Advances to the next IR node boundary in the trace.

---

### stepBack

Step backward to the previous trace step.

**Request:**

```json
{
  "command": "stepBack",
  "arguments": {
    "threadId": 1
  }
}
```

**Behavior:** Moves the current step index backward in the recorded trace. Variables and state are restored from the trace history.

!!! tip "Step Back"
    Since PromptDbg records a complete trace, stepping back is instantaneous --
    it simply moves the cursor in the recorded trace without re-execution.

---

### terminate

Terminate the current execution.

**Request:**

```json
{
  "command": "terminate"
}
```

**Behavior:** Stops execution immediately. Emits `terminated` event.

---

### restart

Restart execution from the beginning.

**Request:**

```json
{
  "command": "restart"
}
```

**Behavior:** Resets the session to `NotStarted` state and re-launches with the same configuration.

---

## Inspection Commands

### threads

List all threads (PromptDbg uses a single thread).

**Request:**

```json
{
  "command": "threads"
}
```

**Response:**

```json
{
  "body": {
    "threads": [
      { "id": 1, "name": "Prompt Execution" }
    ]
  }
}
```

---

### stackTrace

Get the current execution stack.

**Request:**

```json
{
  "command": "stackTrace",
  "arguments": {
    "threadId": 1
  }
}
```

**Response:**

```json
{
  "body": {
    "stackFrames": [
      {
        "id": 1,
        "name": "Execution Step 2",
        "source": {
          "path": "/workspace/system.prompt"
        },
        "line": 15,
        "column": 0,
        "moduleId": "rule-safety"
      }
    ],
    "totalFrames": 1
  }
}
```

The stack frame maps the current trace step to a source location via the IR node-line mapping.

---

### scopes

Get available variable scopes for a stack frame.

**Request:**

```json
{
  "command": "scopes",
  "arguments": {
    "frameId": 1
  }
}
```

**Response:**

```json
{
  "body": {
    "scopes": [
      {
        "name": "Context Variables",
        "variablesReference": 1,
        "expensive": false
      },
      {
        "name": "Template State",
        "variablesReference": 2,
        "expensive": false
      },
      {
        "name": "Rules Active",
        "variablesReference": 3,
        "expensive": false
      }
    ]
  }
}
```

---

### variables

Get variables for a given scope.

**Request:**

```json
{
  "command": "variables",
  "arguments": {
    "variablesReference": 1
  }
}
```

**Response:**

```json
{
  "body": {
    "variables": [
      { "name": "user_name", "value": "\"Alice\"", "type": "string" },
      { "name": "user_role", "value": "\"admin\"", "type": "string" },
      { "name": "premium", "value": "true", "type": "boolean" },
      { "name": "tools", "value": "[\"search\", \"export\"]", "type": "array" }
    ]
  }
}
```

---

### evaluate

Evaluate an expression in the current context.

**Request:**

```json
{
  "command": "evaluate",
  "arguments": {
    "expression": "user_role == \"admin\"",
    "context": "hover"
  }
}
```

**Response:**

```json
{
  "body": {
    "result": "true",
    "type": "boolean"
  }
}
```

**Contexts:**

| Context | Behavior |
|---------|----------|
| `"hover"` | Evaluate for hover tooltip |
| `"watch"` | Evaluate for watch panel |
| `"repl"` | Evaluate in debug console |

---

### setVariable

Modify a variable value in the current context.

**Request:**

```json
{
  "command": "setVariable",
  "arguments": {
    "variablesReference": 1,
    "name": "user_role",
    "value": "\"user\""
  }
}
```

**Response:**

```json
{
  "body": {
    "value": "\"user\"",
    "type": "string"
  }
}
```

!!! warning "Re-execution Required"
    Modifying variables does not automatically re-execute the prompt.
    Use the `restart` command to re-execute with the modified context.

## Related Types

- [`DebugSession`](index.md#debugsession) -- Session state
- [`ExecutionState`](index.md#executionstate) -- State enumeration
- [DAP Events](events.md) -- Events emitted by the server
- [`BreakpointLocation`](../prompt_runtime/debug-config.md#breakpointlocation) -- Breakpoint type
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Trace used for step navigation
