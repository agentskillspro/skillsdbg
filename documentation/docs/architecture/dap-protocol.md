# DAP Protocol

PromptDbg implements the [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) to enable step-through debugging of prompt execution. This page documents the supported commands, breakpoint handling, trace delivery, and error handling.

## Session Lifecycle

```mermaid
sequenceDiagram
    participant Client as Editor (DAP Client)
    participant Adapter as prompt_dap

    Client->>Adapter: initialize
    Adapter-->>Client: InitializeResponse (capabilities)
    Client->>Adapter: launch (program, config)
    Adapter-->>Client: LaunchResponse
    Adapter-->>Client: initialized event

    Client->>Adapter: setBreakpoints
    Adapter-->>Client: SetBreakpointsResponse
    Client->>Adapter: configurationDone
    Adapter-->>Client: ConfigurationDoneResponse

    Note over Adapter: Execution begins

    loop Execution
        Adapter-->>Client: stopped event
        Client->>Adapter: stackTrace / variables / evaluate
        Adapter-->>Client: responses
        Client->>Adapter: continue / next
    end

    Adapter-->>Client: terminated event
    Client->>Adapter: disconnect
    Adapter-->>Client: DisconnectResponse
```

## Capabilities

The `initialize` response declares the following DAP capabilities:

```json
{
  "supportsConfigurationDoneRequest": true,
  "supportsFunctionBreakpoints": false,
  "supportsConditionalBreakpoints": true,
  "supportsHitConditionalBreakpoints": true,
  "supportsEvaluateForHovers": true,
  "supportsSetVariable": true,
  "supportsStepBack": false,
  "supportsRestartFrame": false,
  "supportsGotoTargetsRequest": false,
  "supportsStepInTargetsRequest": false,
  "supportsCompletionsRequest": true,
  "supportsModulesRequest": false,
  "supportsExceptionOptions": true,
  "supportsValueFormattingOptions": true,
  "supportTerminateDebuggee": true,
  "supportsDelayedStackTraceLoading": true,
  "supportsLogPoints": true
}
```

## Commands

### `launch`

Starts a debug session for a prompt file.

**Request:**
```json
{
  "command": "launch",
  "arguments": {
    "program": "${workspaceFolder}/prompt.md",
    "provider": "openai",
    "model": "gpt-4",
    "variables": {
      "persona": "helpful assistant",
      "context": "customer support"
    },
    "stopOnEntry": true,
    "timeout": 30000,
    "traceLevel": "full"
  }
}
```

**Response:**
```json
{
  "success": true
}
```

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `program` | `string` | Yes | Path to the prompt file to debug |
| `provider` | `string` | No | Override the configured provider |
| `model` | `string` | No | Override the configured model |
| `variables` | `object` | No | Variable overrides for template expansion |
| `stopOnEntry` | `boolean` | No | Pause at the first IR node (default: `false`) |
| `timeout` | `number` | No | Provider call timeout in ms (default: `30000`) |
| `traceLevel` | `string` | No | `"minimal"`, `"standard"`, or `"full"` |

### `setBreakpoints`

Sets breakpoints in a prompt source file. Breakpoints are mapped to IR nodes.

**Request:**
```json
{
  "command": "setBreakpoints",
  "arguments": {
    "source": { "path": "/workspace/prompt.md" },
    "breakpoints": [
      { "line": 5 },
      { "line": 12, "condition": "tokens > 100" },
      { "line": 20, "hitCondition": "3" },
      { "line": 25, "logMessage": "Reached section: {section_name}" }
    ]
  }
}
```

**Response:**
```json
{
  "breakpoints": [
    { "id": 1, "verified": true, "line": 5, "message": "TemplateBlock node" },
    { "id": 2, "verified": true, "line": 12, "message": "ProviderCall node" },
    { "id": 3, "verified": false, "line": 20, "message": "No mappable IR node at this line" },
    { "id": 4, "verified": true, "line": 25, "message": "Text node (logpoint)" }
  ]
}
```

!!! note "Breakpoint Conditions"
    Conditional breakpoints support expressions that reference template variables and runtime state. The expression `tokens > 100` breaks only if the accumulated token count exceeds 100 at that point in execution.

### `continue`

Resumes execution until the next breakpoint or end of prompt.

**Request:**
```json
{
  "command": "continue",
  "arguments": {
    "threadId": 1
  }
}
```

The adapter emits a `stopped` event when a breakpoint is hit, or a `terminated` event when execution completes.

### `next`

Steps to the next sibling IR node (step over). Does not descend into nested template blocks.

**Request:**
```json
{
  "command": "next",
  "arguments": {
    "threadId": 1,
    "granularity": "statement"
  }
}
```

**Granularity options:**

| Granularity | Behavior |
|-------------|----------|
| `statement` | Advance to the next IR node at the same depth |
| `line` | Advance to the next source line with an IR node |
| `instruction` | Advance to the very next IR node (including children) |

### `evaluate`

Evaluates an expression in the current execution context.

**Request:**
```json
{
  "command": "evaluate",
  "arguments": {
    "expression": "${persona}",
    "frameId": 0,
    "context": "watch"
  }
}
```

**Response:**
```json
{
  "result": "helpful assistant",
  "type": "string",
  "variablesReference": 0
}
```

Supported expression types:

| Expression | Example | Returns |
|-----------|---------|---------|
| Variable reference | `${persona}` | Current variable value |
| Expanded text | `expand(current_node)` | Fully expanded prompt text for the node |
| Token count | `tokens(current_node)` | Estimated token count for the node |
| Trace entry | `trace(last)` | Most recent provider response |
| IR info | `ir(current_node)` | Node kind, span, and children count |

## Breakpoint Handling

### Source-to-IR Mapping

Breakpoints are mapped from source lines to IR nodes using the following algorithm:

```mermaid
graph TD
    A["Receive breakpoint line"] --> B{"IR node at line?"}
    B -->|Yes| C{"Node is breakable?"}
    B -->|No| D["Search adjacent lines"]
    C -->|Yes| E["Verify breakpoint"]
    C -->|No| F["Mark unverified"]
    D --> G{"Found node within 2 lines?"}
    G -->|Yes| H["Adjust to found line"]
    G -->|No| F
    H --> C
    E --> I["Register in BreakpointManager"]
```

### Breakable Node Types

Not all IR node types are valid breakpoint targets:

| Node Kind | Breakable | Reason |
|-----------|-----------|--------|
| `ProviderCall` | Yes | Execution pause before/after provider call |
| `Variable` | Yes | Inspect variable value at expansion time |
| `Conditional` | Yes | Inspect branch condition evaluation |
| `Loop` | Yes | Inspect iteration state |
| `Text` | Yes | Inspect accumulated prompt text |
| `Comment` | No | Comments produce no runtime effect |
| `Metadata` | No | Metadata is processed at parse time only |

### Hit Counts

When a breakpoint has a `hitCondition`, the adapter tracks how many times execution passes through the node:

```json
{
  "line": 8,
  "hitCondition": "3"
}
```

This breakpoint only triggers on the 3rd hit -- useful for breaking inside loops on a specific iteration.

## Trace Delivery

During debugging, trace data is delivered to the client through DAP events and variable scopes.

### Stopped Event with Trace Context

When execution pauses, the `stopped` event includes trace context:

```json
{
  "event": "stopped",
  "body": {
    "reason": "breakpoint",
    "threadId": 1,
    "hitBreakpointIds": [2],
    "description": "ProviderCall: gpt-4"
  }
}
```

### Stack Trace

The stack trace represents the IR node hierarchy:

```json
{
  "stackFrames": [
    {
      "id": 0,
      "name": "ProviderCall: gpt-4",
      "source": { "path": "/workspace/prompt.md" },
      "line": 12,
      "column": 1
    },
    {
      "id": 1,
      "name": "Section: user_message",
      "source": { "path": "/workspace/prompt.md" },
      "line": 7,
      "column": 1
    },
    {
      "id": 2,
      "name": "Document: prompt.md",
      "source": { "path": "/workspace/prompt.md" },
      "line": 1,
      "column": 1
    }
  ]
}
```

### Variables

Variables are organized into scopes:

| Scope | Contents |
|-------|----------|
| **Template Variables** | Current values of all template variables |
| **Node State** | Current node kind, expanded text, token estimate |
| **Trace** | Latest provider request/response, latency, tokens used |
| **Accumulated** | Total tokens, total latency, call count so far |

```json
{
  "scopes": [
    { "name": "Template Variables", "variablesReference": 100 },
    { "name": "Node State", "variablesReference": 101 },
    { "name": "Trace", "variablesReference": 102 },
    { "name": "Accumulated", "variablesReference": 103 }
  ]
}
```

### Output Events

Provider responses are also delivered as `output` events for the debug console:

```json
{
  "event": "output",
  "body": {
    "category": "stdout",
    "output": "[gpt-4] Response (1.2s, 54 tokens):\nHello Alice, how can I help you today?\n",
    "source": { "path": "/workspace/prompt.md" },
    "line": 12
  }
}
```

## Error Handling

### Provider Errors During Debug

When a provider call fails during debugging, the adapter pauses execution and reports the error:

```mermaid
sequenceDiagram
    participant Client as Editor
    participant Adapter as prompt_dap
    participant RT as prompt_runtime
    participant Provider as LLM Provider

    Note over Adapter: Executing at ProviderCall node

    Adapter->>RT: Execute node
    RT->>Provider: HTTPS request
    Provider--xRT: 429 Rate Limited

    RT-->>Adapter: ProviderRateLimitError
    Adapter-->>Client: stopped event (exception)
    Adapter-->>Client: output event (error details)

    Note over Client: Debug console shows:<br/>"Rate limited by openai.<br/>Retry after: 30s"

    Client->>Adapter: continue
    Note over Adapter: Retries after delay
```

### Error Categories in Debug Context

| Error | Debug Behavior | Console Message |
|-------|---------------|-----------------|
| `ProviderAuthError` | Pause, show diagnostic | "Authentication failed for {provider}. Check your API key in environment variables." |
| `ProviderTimeoutError` | Pause, offer retry | "Provider timed out after {elapsed}ms. Use 'continue' to retry or 'disconnect' to end session." |
| `ProviderRateLimitError` | Pause, wait and retry | "Rate limited by {provider}. Retry after: {seconds}s. Use 'continue' to wait and retry." |
| `TemplateParseError` | Pause at error node | "Template error at line {line}: {message}" |
| `SlmConnectionError` | Continue with fallback | "SLM unavailable, using regex fallback. Some debug information may be less detailed." |

### Exception Breakpoints

Users can configure the adapter to break on specific error types:

```json
{
  "command": "setExceptionBreakpoints",
  "arguments": {
    "filters": ["provider_error", "template_error"],
    "filterOptions": [
      { "filterId": "provider_error", "condition": "type == 'timeout'" }
    ]
  }
}
```

Available exception filters:

| Filter ID | Breaks On |
|-----------|-----------|
| `provider_error` | Any provider error (auth, timeout, rate limit) |
| `template_error` | Template parse or expansion errors |
| `all_errors` | Any error during execution |

!!! tip "Debug Session Recovery"
    If a provider error occurs, the debug session remains active. You can modify variables using `setVariable`, fix configuration issues, and then `continue` execution. The adapter will retry the failed provider call with the updated state.
