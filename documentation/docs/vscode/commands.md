# Commands

The PromptDbg extension registers several commands that can be executed from the Command Palette, keyboard shortcuts, or code lenses.

---

## Command Reference

### Core Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.debug` | PromptDbg: Debug Prompt | ++f5++ | Start debugging the current template |
| `promptdbg.runTests` | PromptDbg: Run Tests | ++ctrl+shift+t++ | Run tests for the current rule or file |
| `promptdbg.analyze` | PromptDbg: Analyze Template | ++ctrl+shift+a++ | Run static analysis on the template |
| `promptdbg.render` | PromptDbg: Render Template | ++ctrl+shift+r++ | Render the template with mock data |

### Debug Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.debug.stepOver` | Step Over | ++f10++ | Step to next rule/line |
| `promptdbg.debug.stepInto` | Step Into | ++f11++ | Step into nested rule |
| `promptdbg.debug.stepOut` | Step Out | ++shift+f11++ | Step out of current rule |
| `promptdbg.debug.continue` | Continue | ++f5++ | Resume execution |
| `promptdbg.debug.restart` | Restart | ++ctrl+shift+f5++ | Restart debug session |
| `promptdbg.debug.stop` | Stop | ++shift+f5++ | End debug session |

### Breakpoint Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.toggleBreakpoint` | Toggle Breakpoint | ++f9++ | Add/remove breakpoint at cursor |
| `promptdbg.addConditionalBreakpoint` | Add Conditional Breakpoint | -- | Add breakpoint with condition |
| `promptdbg.addLogpoint` | Add Logpoint | -- | Add a logpoint at cursor |
| `promptdbg.removeAllBreakpoints` | Remove All Breakpoints | -- | Clear all breakpoints |

### Editor Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.generateTests` | PromptDbg: Generate Tests | ++ctrl+shift+g++ | Generate tests for current rule |
| `promptdbg.goToSymbol` | Go to Symbol | ++ctrl+shift+o++ | Open symbol picker |
| `promptdbg.peekDefinition` | Peek Definition | ++alt+f12++ | Peek at rule definition |
| `promptdbg.formatTemplate` | Format Template | ++shift+alt+f++ | Format the template file |

### Trace Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.trace.show` | PromptDbg: Show Trace Panel | -- | Open the trace panel |
| `promptdbg.trace.export` | PromptDbg: Export Trace | -- | Export trace data |
| `promptdbg.trace.clear` | PromptDbg: Clear Trace | -- | Clear the trace timeline |
| `promptdbg.trace.previousStep` | Previous Trace Step | ++alt+left++ | Navigate to previous step |
| `promptdbg.trace.nextStep` | Next Trace Step | ++alt+right++ | Navigate to next step |

### Server Commands

| Command ID | Title | Default Keybinding | Description |
|-----------|-------|-------------------|-------------|
| `promptdbg.server.restart` | PromptDbg: Restart Server | -- | Restart the language server |
| `promptdbg.server.showOutput` | PromptDbg: Show Server Output | -- | Open the server output channel |
| `promptdbg.server.showStatus` | PromptDbg: Show Server Status | -- | Display server status info |

---

## Command Details

### `promptdbg.debug`

Starts a debug session for the current template file.

**Behavior:**

1. Uses the active launch configuration from `.vscode/launch.json`
2. If no configuration exists, prompts to create one
3. Starts the PromptDbg debug adapter
4. Opens the Debug view and Trace Panel

**Context:**

- Available when a `.prompt.rtpl` file is active
- Also available via the "Debug Prompt" code lens

---

### `promptdbg.runTests`

Runs tests for the current rule or the entire file.

**Behavior:**

1. Discovers test files (`.test.rtpl`) associated with the current rule
2. Executes all tests using the configured provider
3. Displays results in the Test Results panel

**Context:**

- When cursor is on a rule: runs tests for that rule only
- When cursor is elsewhere: runs all tests for the file
- Also available via the "Run Tests" code lens

---

### `promptdbg.analyze`

Runs static analysis on the current template.

**Behavior:**

1. Parses the template
2. Checks for lint warnings and errors
3. Validates provider configuration
4. Reports results as diagnostics

**Context:**

- Available on any `.prompt.rtpl` file
- Results appear in the Problems panel

!!! tip "Analyze vs. Live Diagnostics"
    Live diagnostics run automatically as you type. The `analyze` command performs a deeper analysis including cross-file reference checking and provider validation that is not done in real-time.

---

### `promptdbg.render`

Renders the template with provided or mock data without invoking the LLM provider.

**Behavior:**

1. Prompts for input data (or uses `templateContext` from launch config)
2. Evaluates the template
3. Shows the rendered output in a new editor tab

**Context:**

- Available on any `.prompt.rtpl` file
- Equivalent to debugging with `templateOnly: true`

---

## Accessing Commands

### Command Palette

Press ++ctrl+shift+p++ and type "PromptDbg" to see all available commands:

```
> PromptDbg
  PromptDbg: Debug Prompt
  PromptDbg: Run Tests
  PromptDbg: Analyze Template
  PromptDbg: Render Template
  PromptDbg: Generate Tests
  PromptDbg: Show Trace Panel
  PromptDbg: Export Trace
  PromptDbg: Restart Server
  PromptDbg: Show Server Output
  PromptDbg: Show Server Status
```

### Context Menu

Right-click in a `.prompt.rtpl` file to access commands from the context menu:

```
Context Menu:
  PromptDbg: Debug Prompt
  PromptDbg: Run Tests
  PromptDbg: Analyze Template
  ---
  PromptDbg: Toggle Breakpoint
  PromptDbg: Generate Tests
```

### Editor Title Bar

The editor title bar shows quick-access buttons for common commands when a `.prompt.rtpl` file is active:

| Button | Command | Icon |
|--------|---------|------|
| Debug | `promptdbg.debug` | :material-bug: |
| Run Tests | `promptdbg.runTests` | :material-play: |
| Analyze | `promptdbg.analyze` | :material-magnify: |

---

## Command Activation

Commands are activated based on context:

| Context | Commands Available |
|---------|-------------------|
| No `.prompt.rtpl` open | Server commands only |
| `.prompt.rtpl` open, no debug session | All except debug-step commands |
| Active debug session | All commands |
| Debug session paused | All commands including step/continue |

---

## Custom Command Sequences

You can combine commands in VS Code tasks or keybinding sequences:

```json
{
  "key": "ctrl+shift+d",
  "command": "runCommands",
  "args": {
    "commands": [
      "promptdbg.analyze",
      "promptdbg.debug"
    ]
  },
  "when": "resourceExtname == '.rtpl'"
}
```

This example runs analysis first, then starts debugging if analysis passes.
