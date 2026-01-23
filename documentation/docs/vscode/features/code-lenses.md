# Code Lenses

Code lenses appear as clickable actions above rules, conditions, and sections in your `.prompt.rtpl` files. They provide quick access to common operations without leaving the editor.

---

## Available Code Lenses

### Run Tests

Appears above any rule that has associated test cases.

```
  Run Tests | 3 passing
// @rule greet_user
{{ system_prompt }}
```

- **Trigger**: Runs all tests associated with the rule
- **Output**: Results displayed in the Test Results panel
- **Shortcut**: Click the lens or use ++ctrl+shift+t++

!!! info "Test Discovery"
    Tests are discovered from `.test.rtpl` files in the same directory or a `tests/` subdirectory that reference the rule by name.

### Toggle Breakpoint

Appears above rule and condition annotations, providing a quick way to add or remove breakpoints.

```
  Toggle Breakpoint
// @rule process_input
{% if user.authenticated %}
```

- **Trigger**: Adds or removes a breakpoint at the annotation line
- **Visual**: A red dot appears in the gutter when active
- **Shortcut**: Click the lens or press ++f9++

### Generate Tests

Appears above rules that do not have existing test coverage.

```
  Generate Tests
// @rule format_output
{{ response | format }}
```

- **Trigger**: Generates test cases for the rule using the configured provider
- **Output**: Creates or updates the corresponding `.test.rtpl` file
- **Shortcut**: Click the lens or use ++ctrl+shift+g++

!!! tip "Test Generation"
    Generated tests use the configured LLM provider to create meaningful test inputs and expected outputs based on the rule's template structure and annotations.

### Debug Prompt

Appears above the top-level rule in a template file.

```
  Debug Prompt
// @rule main
// @provider openai
// @model gpt-4
{{ system_prompt }}
```

- **Trigger**: Starts a debug session for the prompt template
- **Output**: Opens the Debug view with the trace panel
- **Shortcut**: Click the lens or press ++f5++

---

## Where Code Lenses Appear

Code lenses are positioned based on the template structure:

| Location | Lenses Shown |
|----------|--------------|
| Top-level `// @rule` | Debug Prompt, Run Tests, Generate Tests |
| Nested `// @rule` | Run Tests, Toggle Breakpoint, Generate Tests |
| `// @condition` | Toggle Breakpoint |
| `// @section` | Run Tests |

### Example Layout

```
  Debug Prompt | Run Tests | Generate Tests
// @rule main
// @provider anthropic
// @model claude-3-opus

You are a helpful assistant.

  Toggle Breakpoint
// @condition user.is_premium
{% if user.is_premium %}
You have access to advanced features.
{% endif %}

  Run Tests | Toggle Breakpoint
// @rule format_response
{{ response | format }}
```

---

## Code Lens States

Code lenses update their display based on context:

| State | Display | Meaning |
|-------|---------|---------|
| Ready | `Run Tests` | Action available |
| Running | `Running Tests...` | Currently executing |
| Passing | `Run Tests | 5 passing` | Last run succeeded |
| Failing | `Run Tests | 2 failing` | Last run had failures |
| No Tests | `Generate Tests` | No tests found for this rule |
| Error | `Run Tests | Error` | Execution error occurred |

---

## Configuration

### Enabling/Disabling Code Lenses

Control which code lenses appear via settings:

```json
{
  "promptdbg.codeLens.enabled": true,
  "promptdbg.codeLens.runTests": true,
  "promptdbg.codeLens.toggleBreakpoint": true,
  "promptdbg.codeLens.generateTests": true,
  "promptdbg.codeLens.debugPrompt": true
}
```

### Refresh Behavior

Code lenses refresh automatically when:

- The document is saved
- The document content changes (after a debounce period)
- Test results are updated
- Breakpoints are added or removed

!!! note "Performance"
    Code lens computation is handled by the language server and cached. The refresh debounce is 500ms by default to avoid excessive server requests during rapid editing.

---

## Keyboard Shortcuts

| Action | Shortcut | Context |
|--------|----------|---------|
| Run Tests (current rule) | ++ctrl+shift+t++ | Cursor on a rule |
| Toggle Breakpoint | ++f9++ | Cursor on annotation |
| Generate Tests | ++ctrl+shift+g++ | Cursor on a rule |
| Debug Prompt | ++f5++ | Any position in file |

---

## Troubleshooting

!!! warning "Code Lenses Not Appearing"
    If code lenses are not visible:

    1. Ensure the language server is running (check Output panel)
    2. Verify `editor.codeLens` is set to `true` in VS Code settings
    3. Check that the file has a `.prompt.rtpl` extension
    4. Reload the window with ++ctrl+shift+p++ and "Developer: Reload Window"
