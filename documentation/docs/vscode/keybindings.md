# Keybindings

The PromptDbg extension provides default keyboard shortcuts for common actions. All keybindings can be customized to fit your workflow.

---

## Default Keybindings

### Core Actions

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Debug Prompt | ++f5++ | ++f5++ | `.prompt.rtpl` file active |
| Run Tests | ++ctrl+shift+t++ | ++cmd+shift+t++ | `.prompt.rtpl` file active |
| Analyze Template | ++ctrl+shift+a++ | ++cmd+shift+a++ | `.prompt.rtpl` file active |
| Render Template | ++ctrl+shift+r++ | ++cmd+shift+r++ | `.prompt.rtpl` file active |
| Generate Tests | ++ctrl+shift+g++ | ++cmd+shift+g++ | Cursor on a rule |

### Debugging

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Continue / Start | ++f5++ | ++f5++ | Debug session active |
| Step Over | ++f10++ | ++f10++ | Debug session paused |
| Step Into | ++f11++ | ++f11++ | Debug session paused |
| Step Out | ++shift+f11++ | ++shift+f11++ | Debug session paused |
| Restart | ++ctrl+shift+f5++ | ++cmd+shift+f5++ | Debug session active |
| Stop | ++shift+f5++ | ++shift+f5++ | Debug session active |

### Breakpoints

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Toggle Breakpoint | ++f9++ | ++f9++ | Editor focused |
| Inline Breakpoint | ++shift+f9++ | ++shift+f9++ | Editor focused |
| Add Conditional Breakpoint | ++ctrl+f9++ | ++cmd+f9++ | Editor focused |

### Trace Navigation

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Previous Step | ++alt+left++ | ++option+left++ | Trace panel focused |
| Next Step | ++alt+right++ | ++option+right++ | Trace panel focused |
| First Step | ++alt+home++ | ++option+fn+left++ | Trace panel focused |
| Last Step | ++alt+end++ | ++option+fn+right++ | Trace panel focused |
| Jump to Source | ++enter++ | ++enter++ | Trace step selected |

### Navigation

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Go to Symbol (File) | ++ctrl+shift+o++ | ++cmd+shift+o++ | Editor focused |
| Go to Symbol (Workspace) | ++ctrl+t++ | ++cmd+t++ | Any context |
| Peek Definition | ++alt+f12++ | ++option+f12++ | Cursor on reference |
| Format Template | ++shift+alt+f++ | ++shift+option+f++ | Editor focused |

### Debug Console

| Action | Windows / Linux | macOS | When |
|--------|----------------|-------|------|
| Focus Debug Console | ++ctrl+shift+y++ | ++cmd+shift+y++ | Any context |
| Previous Command | ++up++ | ++up++ | Console input focused |
| Next Command | ++down++ | ++down++ | Console input focused |
| Accept Suggestion | ++tab++ | ++tab++ | Suggestion visible |

---

## Customizing Keybindings

### Via the UI

1. Press ++ctrl+k++ ++ctrl+s++ to open Keyboard Shortcuts
2. Search for "promptdbg"
3. Click the pencil icon next to a command
4. Press your desired key combination
5. Press ++enter++ to confirm

### Via `keybindings.json`

Press ++ctrl+shift+p++ and select "Preferences: Open Keyboard Shortcuts (JSON)" to edit directly:

```json
[
  {
    "key": "ctrl+d",
    "command": "promptdbg.debug",
    "when": "resourceExtname == '.rtpl'"
  },
  {
    "key": "ctrl+shift+b",
    "command": "promptdbg.toggleBreakpoint",
    "when": "editorTextFocus && resourceExtname == '.rtpl'"
  },
  {
    "key": "ctrl+alt+t",
    "command": "promptdbg.runTests",
    "when": "editorTextFocus && resourceExtname == '.rtpl'"
  }
]
```

---

## Context (When Clauses)

Keybindings use `when` clauses to determine when they are active:

| When Clause | Meaning |
|-------------|---------|
| `resourceExtname == '.rtpl'` | Current file is a template |
| `editorTextFocus` | Editor has text focus |
| `debugState == 'running'` | Debug session is running |
| `debugState == 'stopped'` | Debug session is paused |
| `promptdbg.serverRunning` | Language server is active |
| `promptdbg.tracePanel.focused` | Trace panel has focus |
| `promptdbg.debugConsole.focused` | Debug console has focus |

### Combining Conditions

```json
{
  "key": "f5",
  "command": "promptdbg.debug",
  "when": "resourceExtname == '.rtpl' && !inDebugMode"
}
```

---

## Removing Default Keybindings

To remove a default keybinding, add a negation entry:

```json
{
  "key": "ctrl+shift+t",
  "command": "-promptdbg.runTests"
}
```

---

## Chord Keybindings

You can create two-key chord bindings for less frequent actions:

```json
[
  {
    "key": "ctrl+p ctrl+d",
    "command": "promptdbg.debug",
    "when": "resourceExtname == '.rtpl'"
  },
  {
    "key": "ctrl+p ctrl+t",
    "command": "promptdbg.runTests",
    "when": "resourceExtname == '.rtpl'"
  },
  {
    "key": "ctrl+p ctrl+a",
    "command": "promptdbg.analyze",
    "when": "resourceExtname == '.rtpl'"
  },
  {
    "key": "ctrl+p ctrl+r",
    "command": "promptdbg.render",
    "when": "resourceExtname == '.rtpl'"
  }
]
```

!!! tip "Chord Prefix"
    Using a chord prefix like ++ctrl+p++ groups all PromptDbg actions under a common key sequence, avoiding conflicts with other extensions.

---

## Conflict Resolution

If a keybinding conflicts with another extension or VS Code default:

1. Open Keyboard Shortcuts (++ctrl+k++ ++ctrl+s++)
2. Search for the conflicting key combination
3. Review all commands bound to that key
4. Right-click the one you want to change and select "Change Keybinding"

!!! warning "Common Conflicts"

    | Key | PromptDbg | Potential Conflict |
    |-----|-----------|-------------------|
    | ++ctrl+shift+t++ | Run Tests | Reopen closed tab |
    | ++ctrl+shift+g++ | Generate Tests | Source Control view |
    | ++ctrl+shift+r++ | Render Template | Refactor command |
    | ++ctrl+shift+a++ | Analyze | Select All Occurrences |

    If you experience conflicts, rebind the PromptDbg commands using chord sequences to avoid overlap.

---

## Recommended Configurations

=== "Vim-Style"

    ```json
    [
      {"key": "space d", "command": "promptdbg.debug", "when": "vim.mode == 'Normal' && resourceExtname == '.rtpl'"},
      {"key": "space t", "command": "promptdbg.runTests", "when": "vim.mode == 'Normal' && resourceExtname == '.rtpl'"},
      {"key": "space a", "command": "promptdbg.analyze", "when": "vim.mode == 'Normal' && resourceExtname == '.rtpl'"}
    ]
    ```

=== "Chord-Based"

    ```json
    [
      {"key": "ctrl+p ctrl+d", "command": "promptdbg.debug", "when": "resourceExtname == '.rtpl'"},
      {"key": "ctrl+p ctrl+t", "command": "promptdbg.runTests", "when": "resourceExtname == '.rtpl'"},
      {"key": "ctrl+p ctrl+a", "command": "promptdbg.analyze", "when": "resourceExtname == '.rtpl'"},
      {"key": "ctrl+p ctrl+g", "command": "promptdbg.generateTests", "when": "resourceExtname == '.rtpl'"}
    ]
    ```

=== "Function Keys"

    ```json
    [
      {"key": "f5", "command": "promptdbg.debug", "when": "resourceExtname == '.rtpl'"},
      {"key": "f6", "command": "promptdbg.runTests", "when": "resourceExtname == '.rtpl'"},
      {"key": "f7", "command": "promptdbg.analyze", "when": "resourceExtname == '.rtpl'"},
      {"key": "f8", "command": "promptdbg.render", "when": "resourceExtname == '.rtpl'"}
    ]
    ```
