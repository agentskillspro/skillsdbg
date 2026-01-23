# Debugging Overview

The PromptDbg VS Code extension provides a full-featured debugging experience for prompt templates using the Debug Adapter Protocol (DAP). Set breakpoints, step through template evaluation, inspect variables, and trace LLM interactions in real time.

---

## Key Capabilities

| Capability | Description |
|-----------|-------------|
| Breakpoints | Line breakpoints, conditional breakpoints, logpoints |
| Stepping | Step over, step into, step out, continue |
| Variable Inspection | View template context, provider responses, rule state |
| Trace Panel | Timeline view of template evaluation and LLM calls |
| Debug Console | Evaluate expressions and inspect state interactively |

---

## Getting Started

### 1. Create a Launch Configuration

Add a debug configuration to your `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug Prompt",
      "program": "${file}",
      "provider": "openai",
      "model": "gpt-4"
    }
  ]
}
```

### 2. Set Breakpoints

Click in the gutter next to a line number, or press ++f9++ to toggle a breakpoint on a rule or condition annotation.

### 3. Start Debugging

Press ++f5++ or click the "Debug Prompt" code lens to start a debug session.

---

## Debug Session Flow

```mermaid
sequenceDiagram
    participant U as User (VS Code)
    participant E as Extension (DAP Client)
    participant S as PromptDbg Server (DAP)
    participant P as LLM Provider

    U->>E: Start Debug (F5)
    E->>S: Launch Request
    S->>S: Parse Template
    S-->>E: Stopped (breakpoint/entry)
    U->>E: Continue/Step
    E->>S: Continue Request
    S->>P: Send Prompt
    P-->>S: Response
    S-->>E: Stopped (next breakpoint)
    U->>E: Inspect Variables
    E->>S: Variables Request
    S-->>E: Variable Values
    U->>E: Continue
    E->>S: Continue Request
    S-->>E: Terminated
```

---

## Debug Views

During a debug session, the following views are available:

### Variables View

Displays the current template context organized into scopes:

- **Template Context**: User-provided input variables
- **Rule State**: Current rule being evaluated and its annotations
- **Provider Response**: Last response from the LLM provider
- **Trace Data**: Accumulated trace information

### Call Stack

Shows the evaluation path through rules and conditions:

```
CALL STACK
  main (template.prompt.rtpl:1)
  greet_user (template.prompt.rtpl:12)
  format_response (template.prompt.rtpl:25)
```

### Breakpoints View

Lists all breakpoints with their status:

- :material-circle:{ style="color: red" } Active breakpoint
- :material-circle-outline: Unverified breakpoint
- :material-circle:{ style="color: grey" } Disabled breakpoint

### Trace Panel

A dedicated panel showing the timeline of template evaluation. See [Trace Panel](trace-panel.md) for details.

---

## Debug Toolbar

The debug toolbar appears at the top of the editor during a session:

| Button | Action | Shortcut |
|--------|--------|----------|
| Continue | Resume execution | ++f5++ |
| Step Over | Step to next rule/line | ++f10++ |
| Step Into | Step into nested rule | ++f11++ |
| Step Out | Step out of current rule | ++shift+f11++ |
| Restart | Restart debug session | ++ctrl+shift+f5++ |
| Stop | End debug session | ++shift+f5++ |

---

## Debugging Sections

Explore each debugging topic in detail:

- [Launch Configurations](launch-config.md) -- Configure debug sessions
- [Breakpoints](breakpoints.md) -- Set and manage breakpoints
- [Debug Console](console.md) -- Interactive evaluation
- [Trace Panel](trace-panel.md) -- Timeline and trace visualization

---

## Quick Reference

!!! tip "Common Workflows"

    === "Debug Current File"

        1. Open a `.prompt.rtpl` file
        2. Press ++f5++ (uses active launch config)
        3. Step through with ++f10++

    === "Debug with Input"

        1. Create a launch config with `input` field
        2. Set breakpoints on rules
        3. Press ++f5++ and inspect variables

    === "Template-Only Debug"

        1. Set `"templateOnly": true` in launch config
        2. Press ++f5++ to debug without calling the provider
        3. Inspect template rendering without LLM costs
