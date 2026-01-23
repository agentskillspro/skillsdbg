# Extension Settings

The PromptDbg extension provides several configurable settings to customize its behavior. All settings are prefixed with `promptdbg.` and can be configured in your VS Code settings.

---

## Accessing Settings

Open settings via:

- ++ctrl+comma++ to open the Settings UI
- Search for "promptdbg" to filter extension settings
- Or edit `settings.json` directly (++ctrl+shift+p++ > "Preferences: Open Settings (JSON)")

---

## Server Settings

Settings that control the PromptDbg language server.

### `promptdbg.serverPath`

Path to the `promptdbg` binary. If not set, the extension looks for `promptdbg` in your system `PATH`.

| Property | Value |
|----------|-------|
| Type | `string` |
| Default | `""` (uses PATH) |
| Scope | Machine |

```json
{
  "promptdbg.serverPath": "/usr/local/bin/promptdbg"
}
```

!!! tip "When to Set This"
    Set this if:

    - The `promptdbg` binary is not in your PATH
    - You want to use a specific version for this workspace
    - You have multiple versions installed

### `promptdbg.trace.server`

Controls the verbosity of communication tracing between VS Code and the language server.

| Property | Value |
|----------|-------|
| Type | `string` |
| Default | `"off"` |
| Scope | Window |
| Values | `"off"`, `"messages"`, `"verbose"` |

```json
{
  "promptdbg.trace.server": "messages"
}
```

| Value | Description |
|-------|-------------|
| `off` | No tracing output |
| `messages` | Log LSP messages (request/response) |
| `verbose` | Log full message payloads and server stderr |

!!! info "Viewing Trace Output"
    When tracing is enabled, output appears in the Output panel under "PromptDbg Language Server Trace". This is useful for debugging LSP communication issues.

---

## Diagnostics Settings

Settings that control diagnostic behavior.

### `promptdbg.diagnostics.enabled`

Enable or disable all diagnostics from the language server.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

```json
{
  "promptdbg.diagnostics.enabled": true
}
```

### `promptdbg.diagnostics.severity`

Override severity levels for specific diagnostic codes.

| Property | Value |
|----------|-------|
| Type | `object` |
| Default | `{}` |
| Scope | Window |

```json
{
  "promptdbg.diagnostics.severity": {
    "W001": "error",
    "W002": "hint",
    "I001": "off",
    "I002": "off"
  }
}
```

Valid severity values: `"error"`, `"warning"`, `"info"`, `"hint"`, `"off"`

### `promptdbg.diagnostics.delay`

Debounce delay (in milliseconds) before diagnostics are recomputed after a text change.

| Property | Value |
|----------|-------|
| Type | `number` |
| Default | `300` |
| Scope | Window |

```json
{
  "promptdbg.diagnostics.delay": 500
}
```

---

## Code Lens Settings

Settings that control code lens display.

### `promptdbg.codeLens.enabled`

Enable or disable all code lenses.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.codeLens.runTests`

Show "Run Tests" code lens above rules with tests.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.codeLens.toggleBreakpoint`

Show "Toggle Breakpoint" code lens above rules and conditions.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.codeLens.generateTests`

Show "Generate Tests" code lens above rules without tests.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.codeLens.debugPrompt`

Show "Debug Prompt" code lens above top-level rules.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

```json
{
  "promptdbg.codeLens.enabled": true,
  "promptdbg.codeLens.runTests": true,
  "promptdbg.codeLens.toggleBreakpoint": true,
  "promptdbg.codeLens.generateTests": true,
  "promptdbg.codeLens.debugPrompt": true
}
```

---

## Symbol Settings

Settings that control document symbols and the Outline view.

### `promptdbg.symbols.showBreakpoints`

Include breakpoint annotations in the document symbol tree.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.symbols.showConditions`

Include condition annotations in the document symbol tree.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.symbols.groupBySections`

Nest rules under their parent sections in the symbol tree.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

---

## Trace Settings

Settings that control the Trace Panel during debugging.

### `promptdbg.trace.enabled`

Enable the Trace Panel during debug sessions.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.trace.maxSteps`

Maximum number of trace steps to record in a single session.

| Property | Value |
|----------|-------|
| Type | `number` |
| Default | `1000` |
| Scope | Window |

### `promptdbg.trace.showPartialAnswers`

Show accumulated partial answers in the trace timeline.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.trace.showProviderDetails`

Show full provider request/response details in trace steps.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.trace.showTimestamps`

Display timestamps on timeline nodes.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.trace.diffMode`

Show diffs instead of full content in partial answers.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `false` |
| Scope | Window |

---

## Breakpoint Settings

### `promptdbg.breakpoints.showInlineHints`

Show hit count hints inline next to breakpoints during debugging.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.breakpoints.breakOnFirstRule`

Automatically break on the first rule evaluation (equivalent to `stopOnEntry`).

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `false` |
| Scope | Window |

### `promptdbg.breakpoints.breakOnProviderCall`

Automatically break before every LLM provider call.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `false` |
| Scope | Window |

---

## Console Settings

### `promptdbg.console.showContextChanges`

Show automatic context change notifications in the Debug Console.

| Property | Value |
|----------|-------|
| Type | `boolean` |
| Default | `true` |
| Scope | Window |

### `promptdbg.console.maxOutputLength`

Maximum character length for console output before truncation.

| Property | Value |
|----------|-------|
| Type | `number` |
| Default | `5000` |
| Scope | Window |

### `promptdbg.console.historySize`

Number of commands to keep in console history.

| Property | Value |
|----------|-------|
| Type | `number` |
| Default | `100` |
| Scope | Window |

---

## All Settings at a Glance

```json
{
  // Server
  "promptdbg.serverPath": "",
  "promptdbg.trace.server": "off",

  // Diagnostics
  "promptdbg.diagnostics.enabled": true,
  "promptdbg.diagnostics.severity": {},
  "promptdbg.diagnostics.delay": 300,

  // Code Lenses
  "promptdbg.codeLens.enabled": true,
  "promptdbg.codeLens.runTests": true,
  "promptdbg.codeLens.toggleBreakpoint": true,
  "promptdbg.codeLens.generateTests": true,
  "promptdbg.codeLens.debugPrompt": true,

  // Symbols
  "promptdbg.symbols.showBreakpoints": true,
  "promptdbg.symbols.showConditions": true,
  "promptdbg.symbols.groupBySections": true,

  // Trace
  "promptdbg.trace.enabled": true,
  "promptdbg.trace.maxSteps": 1000,
  "promptdbg.trace.showPartialAnswers": true,
  "promptdbg.trace.showProviderDetails": true,
  "promptdbg.trace.showTimestamps": true,
  "promptdbg.trace.diffMode": false,

  // Breakpoints
  "promptdbg.breakpoints.showInlineHints": true,
  "promptdbg.breakpoints.breakOnFirstRule": false,
  "promptdbg.breakpoints.breakOnProviderCall": false,

  // Console
  "promptdbg.console.showContextChanges": true,
  "promptdbg.console.maxOutputLength": 5000,
  "promptdbg.console.historySize": 100
}
```

---

## Setting Scopes

| Scope | Applies To | Location |
|-------|-----------|----------|
| Machine | Current machine only | User settings |
| Window | Current window/workspace | User or workspace settings |
| Resource | Per-file/folder | Workspace folder settings |

!!! note "Workspace Settings"
    Most PromptDbg settings can be overridden at the workspace level in `.vscode/settings.json`. This allows per-project configuration.
