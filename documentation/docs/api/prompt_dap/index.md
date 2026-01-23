# prompt_dap

The `prompt_dap` crate implements the Debug Adapter Protocol (DAP) for PromptDbg, enabling interactive debugging of prompt execution in VS Code and other DAP-compatible editors.

## Overview

This crate provides:

- **DebugSession** -- Manages the state of a debug execution
- **DebugServer** -- Handles DAP protocol communication
- **Execution Control** -- Step, continue, pause, and variable inspection

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `DebugSession` | Struct | Debug execution state | [Below](#debugsession) |
| `ExecutionState` | Enum | Current session state | [Below](#executionstate) |
| `DebugServer` | Struct | DAP protocol handler | [Below](#debugserver) |
| DAP Commands | Handlers | Standard DAP command implementations | [commands.md](commands.md) |
| DAP Events | Emissions | Events sent to the debug client | [events.md](events.md) |

## DebugSession

Manages the complete state of a prompt debug session.

### Definition

```rust
pub struct DebugSession {
    pub source_path: String,
    pub source_content: String,
    pub ir: PromptIR,
    pub context: serde_json::Value,
    pub breakpoints: Vec<BreakpointLocation>,
    pub state: ExecutionState,
    pub trace: Option<PromptTrace>,
    pub current_step: usize,
    pub variables: HashMap<String, String>,
    pub template_only: bool,
    pub render_result: Option<RenderResult>,
    pub stop_on_entry: bool,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `source_path` | `String` | Path to the source prompt file |
| `source_content` | `String` | The prompt content being debugged |
| `ir` | [`PromptIR`](../prompt_ir/prompt-ir.md) | Parsed intermediate representation |
| `context` | `Value` | Template variable context |
| `breakpoints` | `Vec<BreakpointLocation>` | Active breakpoint locations |
| `state` | [`ExecutionState`](#executionstate) | Current execution state |
| `trace` | `Option<PromptTrace>` | Execution trace (populated during execution) |
| `current_step` | `usize` | Current step index in the trace |
| `variables` | `HashMap<String, String>` | Current variable values at this point |
| `template_only` | `bool` | Whether to skip LLM execution |
| `render_result` | `Option<RenderResult>` | Template rendering output |
| `stop_on_entry` | `bool` | Whether to pause before execution |

### Example

```rust
use prompt_dap::{DebugSession, ExecutionState};
use prompt_runtime::BreakpointLocation;
use serde_json::json;

let session = DebugSession {
    source_path: "/workspace/system.prompt".to_string(),
    source_content: prompt_content.clone(),
    ir: parsed_ir,
    context: json!({"user": "Alice", "role": "admin"}),
    breakpoints: vec![
        BreakpointLocation::at_line(10),
        BreakpointLocation::at_line(20).with_condition("role == \"admin\""),
    ],
    state: ExecutionState::NotStarted,
    trace: None,
    current_step: 0,
    variables: HashMap::new(),
    template_only: false,
    render_result: None,
    stop_on_entry: true,
};
```

---

## ExecutionState

Represents the current state of the debug session.

### Definition

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionState {
    NotStarted,
    Running,
    Paused { line: u32, reason: String },
    Stopped { reason: String },
}
```

### Variants

| Variant | Description | DAP StoppedEvent Reason |
|---------|-------------|------------------------|
| `NotStarted` | Session created but not yet launched | N/A |
| `Running` | Execution in progress | N/A |
| `Paused { line, reason }` | Paused at a specific line with reason | `"breakpoint"`, `"step"`, `"entry"` |
| `Stopped { reason }` | Execution completed or terminated | `"completed"`, `"exception"`, `"terminated"` |

### State Transitions

```
NotStarted --> Running --> Paused --> Running --> Stopped
     |                       ^          |
     |                       |          |
     +-- (stop_on_entry) --> Paused     +---> Paused (breakpoint)
```

### Example

```rust
use prompt_dap::ExecutionState;

let state = ExecutionState::Paused {
    line: 15,
    reason: "breakpoint".to_string(),
};

match &state {
    ExecutionState::NotStarted => println!("Ready to launch"),
    ExecutionState::Running => println!("Executing..."),
    ExecutionState::Paused { line, reason } => {
        println!("Paused at line {} ({})", line, reason);
    }
    ExecutionState::Stopped { reason } => {
        println!("Stopped: {}", reason);
    }
}
```

---

## DebugServer

Handles DAP protocol communication over a transport (stdio or TCP socket).

### Definition

```rust
pub struct DebugServer {
    // Internal: transport, session state, message handlers
}
```

### Behavior

The `DebugServer`:

1. Listens for DAP requests on the configured transport
2. Dispatches requests to the appropriate handler
3. Manages `DebugSession` lifecycle
4. Emits DAP events (stopped, output, terminated)

### Usage

```rust
use prompt_dap::DebugServer;

// Typically started by the LSP server via prompt/startDebug
let server = DebugServer::new(config);
server.listen(port).await;
```

## Debug Workflow

A typical debug session follows this flow:

```
1. Client sends: initialize
2. Server responds: capabilities
3. Client sends: launch (with context, breakpoints)
4. Server responds: ok
5. Server emits: initialized event
6. Client sends: setBreakpoints
7. Server responds: verified breakpoints
8. Client sends: configurationDone
9. Server starts execution, emits: stopped (entry or breakpoint)
10. Client sends: stackTrace, variables, scopes
11. Client sends: continue / stepIn / stepOut / next
12. Server continues, emits: stopped (next breakpoint or end)
13. ... repeat 10-12 ...
14. Server emits: terminated
15. Client sends: disconnect
```

## Quick Example

```typescript
// VS Code launch configuration (launch.json)
{
    "type": "promptdbg",
    "request": "launch",
    "name": "Debug Prompt",
    "program": "${file}",
    "context": {
        "user_name": "Alice",
        "user_role": "admin"
    },
    "templateOnly": false,
    "stopOnEntry": true,
    "provider": {
        "kind": "anthropic",
        "model": "claude-sonnet-4-20250514"
    }
}
```

## Dependencies

- `prompt_ir` -- Shared types (`PromptIR`, `PromptTrace`, `BreakpointLocation`)
- `prompt_runtime` -- Execution engine (`execute_with_details`, `DebugConfig`)
- `prompt_template` -- Template rendering (`RenderResult`)
- `serde` / `serde_json` -- Protocol serialization
- `tokio` -- Async runtime

## Related Documentation

- [DAP Commands](commands.md) -- All supported DAP commands
- [DAP Events](events.md) -- Events emitted by the server
- [`DebugConfig`](../prompt_runtime/debug-config.md) -- Runtime debug configuration
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Execution trace
- [`prompt/startDebug`](../prompt_lsp/custom-methods.md#promptstartdebug) -- LSP method to initiate debugging
