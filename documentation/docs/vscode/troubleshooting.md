# Troubleshooting

This page covers common issues with the PromptDbg VS Code extension and how to resolve them.

---

## Server Not Starting

### Symptoms

- No syntax highlighting beyond basic TextMate colors
- No diagnostics appearing
- Output panel shows errors related to the server binary
- Status bar shows "PromptDbg: Stopped"

### Solutions

!!! failure "Error: `promptdbg` not found in PATH"

    **Cause**: The extension cannot locate the `promptdbg` binary.

    **Fix**:

    1. Verify the binary is installed:
        ```bash
        which promptdbg
        promptdbg --version
        ```

    2. If installed to a custom location, set the path explicitly:
        ```json
        {
          "promptdbg.serverPath": "/path/to/promptdbg"
        }
        ```

    3. If not installed, install it:
        ```bash
        cargo install promptdbg
        ```

    4. Reload VS Code after installing or updating PATH:
        ++ctrl+shift+p++ > "Developer: Reload Window"

!!! failure "Error: Permission denied"

    **Cause**: The binary exists but is not executable.

    **Fix**:
    ```bash
    chmod +x $(which promptdbg)
    ```

!!! failure "Error: Server crashed on startup"

    **Cause**: Version mismatch or corrupted installation.

    **Fix**:

    1. Update the binary:
        ```bash
        cargo install promptdbg --force
        ```

    2. Check the Output panel for specific error messages:
        ++ctrl+shift+u++ > Select "PromptDbg" from dropdown

    3. Try running the server manually to see errors:
        ```bash
        promptdbg server --stdio
        ```

---

## LSP Issues

### No Diagnostics

!!! warning "Diagnostics not appearing"

    **Possible causes and fixes**:

    === "Server Not Connected"

        Check the status bar. If it shows "PromptDbg: Stopped", restart the server:
        ++ctrl+shift+p++ > "PromptDbg: Restart Server"

    === "Diagnostics Disabled"

        Verify the setting is enabled:
        ```json
        {
          "promptdbg.diagnostics.enabled": true
        }
        ```

    === "Wrong File Extension"

        Diagnostics only activate for `.prompt.rtpl` files. Verify your file has the correct extension.

    === "File Too Large"

        Very large template files may timeout during analysis. Check the Output panel for timeout messages.

### No Document Symbols

If the Outline view is empty or symbols are missing:

1. Ensure the file has valid `// @rule`, `// @condition`, or `// @section` annotations
2. Check that the language server is running (status bar)
3. Try closing and reopening the file
4. Check symbol settings:
    ```json
    {
      "promptdbg.symbols.showBreakpoints": true,
      "promptdbg.symbols.showConditions": true,
      "promptdbg.symbols.groupBySections": true
    }
    ```

### Semantic Tokens Not Working

!!! warning "Semantic highlighting not visible"

    1. Ensure semantic highlighting is enabled:
        ```json
        {
          "editor.semanticHighlighting.enabled": true
        }
        ```

    2. Wait a moment after opening the file -- semantic tokens load after the language server parses the file

    3. Some themes may not differentiate semantic tokens. Try switching to "Dark+" or "Light+" to verify

    4. Use "Developer: Inspect Editor Tokens and Scopes" to check what tokens are applied

### Code Lenses Not Appearing

1. Check that code lenses are enabled globally:
    ```json
    {
      "editor.codeLens": true
    }
    ```

2. Check PromptDbg-specific code lens settings:
    ```json
    {
      "promptdbg.codeLens.enabled": true
    }
    ```

3. Ensure the file contains valid annotations (code lenses attach to `// @rule` and `// @condition` lines)

---

## Debug Failures

### Debug Session Does Not Start

!!! failure "Error: No launch configuration found"

    **Fix**: Create a `.vscode/launch.json` with a PromptDbg configuration:

    ```json
    {
      "version": "0.2.0",
      "configurations": [
        {
          "type": "promptdbg",
          "request": "launch",
          "name": "Debug Prompt",
          "program": "${file}"
        }
      ]
    }
    ```

    Or use ++ctrl+shift+p++ > "Debug: Add Configuration" and select a PromptDbg template.

!!! failure "Error: Cannot connect to debug adapter"

    **Cause**: The DAP server failed to start.

    **Fix**:

    1. Check that `promptdbg` supports the `--dap` flag:
        ```bash
        promptdbg --help | grep dap
        ```

    2. Update to the latest version:
        ```bash
        cargo install promptdbg --force
        ```

    3. Check the Debug Console output for specific error messages.

### Breakpoints Not Being Hit

| Symptom | Cause | Fix |
|---------|-------|-----|
| Breakpoints stay grey (unverified) | Invalid breakpoint location | Move to a valid line (annotation, expression, or block) |
| Breakpoints verified but not hit | Code path not executed | Check conditions and template flow |
| Breakpoints hit in wrong order | Misunderstanding evaluation order | Review the [breakpoints guide](debugging/breakpoints.md) |
| All breakpoints skipped | Session ended before reaching them | Set `stopOnEntry: true` to verify session starts |

### Variables Not Showing

During a debug session, if the Variables view is empty:

1. Ensure the session is paused (not running)
2. Check the Call Stack view -- you should see at least one frame
3. Try stepping once with ++f10++ to populate variables
4. Check if `templateContext` or `input` is provided in launch config

### Provider Call Failures

!!! failure "Error: Provider authentication failed"

    **Fix**:

    1. Verify the API key environment variable is set:
        ```bash
        echo $OPENAI_API_KEY     # For OpenAI
        echo $ANTHROPIC_API_KEY  # For Anthropic
        ```

    2. Check that VS Code can access environment variables (may require restart after setting them)

    3. Use `envApiKey` in launch config to specify a custom variable:
        ```json
        {
          "envApiKey": "MY_CUSTOM_KEY"
        }
        ```

!!! failure "Error: Provider timeout"

    **Fix**:

    1. Check network connectivity
    2. For Ollama, verify the server is running:
        ```bash
        curl http://localhost:11434/api/tags
        ```
    3. Try with `templateOnly: true` to isolate the issue

---

## Performance Issues

### Slow Language Server

| Symptom | Likely Cause | Fix |
|---------|-------------|-----|
| High CPU usage | Large file analysis | Split into smaller templates |
| Slow diagnostics | Short debounce delay | Increase `promptdbg.diagnostics.delay` |
| Editor lag | Verbose tracing enabled | Set `promptdbg.trace.server` to `"off"` |
| Memory growth | Many open templates | Close unused template files |

### Slow Debug Sessions

1. Use `templateOnly: true` when testing template logic
2. Reduce `promptdbg.trace.maxSteps` for long-running templates
3. Disable partial answers if not needed:
    ```json
    {
      "promptdbg.trace.showPartialAnswers": false
    }
    ```

---

## Extension Logs

### Viewing Logs

Access extension logs for diagnostics:

1. Open the Output panel: ++ctrl+shift+u++
2. Select one of the following channels:

| Channel | Content |
|---------|---------|
| PromptDbg | General extension messages |
| PromptDbg Language Server | LSP communication (if trace enabled) |
| PromptDbg Debug Adapter | DAP communication |

### Enabling Verbose Logging

For debugging extension issues, enable full tracing:

```json
{
  "promptdbg.trace.server": "verbose"
}
```

!!! warning "Performance Impact"
    Verbose tracing significantly impacts performance and generates large log files. Only enable it temporarily for debugging purposes.

### Collecting Logs for Bug Reports

1. Enable verbose tracing
2. Reproduce the issue
3. Copy the Output panel content from "PromptDbg Language Server"
4. Include in your GitHub issue along with:
    - Extension version
    - `promptdbg --version` output
    - VS Code version (++ctrl+shift+p++ > "About")
    - Operating system

---

## Common Error Messages

| Error Message | Meaning | Fix |
|--------------|---------|-----|
| `Server binary not found` | Cannot locate `promptdbg` | Install or set `serverPath` |
| `Failed to parse template` | Syntax error in file | Check for unclosed delimiters |
| `Provider not configured` | No API key detected | Set environment variable |
| `Debug adapter connection refused` | DAP server failed | Restart extension and check binary |
| `Breakpoint location invalid` | Breakpoint on wrong line | Move to annotation/expression line |
| `Template context is empty` | No input provided | Add `input` to launch config |
| `Server crashed` | Unhandled error in server | Update binary, report bug |
| `Unsupported protocol version` | Version mismatch | Update both extension and binary |

---

## Resetting the Extension

If all else fails, reset the extension to a clean state:

1. Disable the extension
2. Delete the extension storage:
    ```bash
    rm -rf ~/.vscode/extensions/promptdbg.promptdbg-*
    ```
3. Reinstall from the Marketplace
4. Reload VS Code

---

## Getting Help

If your issue is not covered here:

1. Check [GitHub Issues](https://github.com/promptdbg/promptdbg-vscode/issues) for known problems
2. Search the [Discussions](https://github.com/promptdbg/promptdbg-vscode/discussions) for community solutions
3. File a new issue with:
    - Steps to reproduce
    - Expected vs. actual behavior
    - Extension and server versions
    - Relevant log output
