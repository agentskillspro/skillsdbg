# promptdbg lsp

## Synopsis

```
promptdbg lsp [OPTIONS]
```

## Description

Start the PromptDbg Language Server Protocol (LSP) daemon. The LSP server provides real-time diagnostics, code completions, hover information, and code actions for prompt files within supported editors.

The server communicates over stdio (stdin/stdout) and implements the LSP specification. It is designed to be launched by editors and IDE extensions rather than invoked directly by users.

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--verbose` | `-v` | Enable debug logging (written to stderr) |
| `--config <PATH>` | | Path to configuration file |

!!! info "Transport"
    The LSP server exclusively uses stdio transport. JSON-RPC messages are read from stdin and written to stdout. Diagnostic and log output goes to stderr.

## Capabilities

The PromptDbg LSP server advertises the following capabilities:

### Text Document Capabilities

| Capability | Description |
|------------|-------------|
| `textDocument/didOpen` | Track opened prompt files |
| `textDocument/didChange` | Incremental sync for real-time analysis |
| `textDocument/didClose` | Clean up resources for closed files |
| `textDocument/publishDiagnostics` | Real-time lint diagnostics |
| `textDocument/completion` | Template variable and rule completions |
| `textDocument/hover` | Hover info for variables, rules, and constraints |
| `textDocument/codeAction` | Quick-fix actions for diagnostics |
| `textDocument/definition` | Go-to-definition for variable references |
| `textDocument/formatting` | Document formatting |

### Workspace Capabilities

| Capability | Description |
|------------|-------------|
| `workspace/configuration` | Read editor-side settings |
| `workspace/didChangeConfiguration` | React to settings changes |

## Editor Integration

### VS Code

The PromptDbg VS Code extension automatically manages the LSP server lifecycle. No manual configuration is needed if the extension is installed.

For manual configuration, add to `settings.json`:

```json
{
  "promptdbg.lsp.path": "promptdbg",
  "promptdbg.lsp.args": ["lsp"],
  "promptdbg.lsp.trace.server": "verbose"
}
```

### Neovim (nvim-lspconfig)

Add to your Neovim configuration:

```lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

configs.promptdbg = {
  default_config = {
    cmd = { 'promptdbg', 'lsp' },
    filetypes = { 'markdown', 'promptdbg' },
    root_dir = lspconfig.util.root_pattern('.promptdbg.toml', '.git'),
    settings = {},
  },
}

lspconfig.promptdbg.setup({})
```

### Helix

Add to `~/.config/helix/languages.toml`:

```toml
[[language]]
name = "promptdbg"
scope = "source.promptdbg"
file-types = ["prompt", "prompt.md"]
language-servers = ["promptdbg-lsp"]

[language-server.promptdbg-lsp]
command = "promptdbg"
args = ["lsp"]
```

### Sublime Text (LSP Package)

Add to LSP package settings:

```json
{
  "clients": {
    "promptdbg": {
      "enabled": true,
      "command": ["promptdbg", "lsp"],
      "selector": "text.html.markdown",
      "settings": {}
    }
  }
}
```

### Emacs (lsp-mode)

```elisp
(with-eval-after-load 'lsp-mode
  (add-to-list 'lsp-language-id-configuration '(promptdbg-mode . "promptdbg"))
  (lsp-register-client
   (make-lsp-client
    :new-connection (lsp-stdio-connection '("promptdbg" "lsp"))
    :major-modes '(promptdbg-mode markdown-mode)
    :server-id 'promptdbg-lsp)))
```

## Examples

### Direct Launch (Testing)

Start the LSP server directly for testing:

```bash
promptdbg lsp
```

The server will wait for JSON-RPC messages on stdin.

### With Verbose Logging

Debug LSP communication issues:

```bash
promptdbg lsp -v 2>/tmp/promptdbg-lsp.log
```

!!! tip "Debugging LSP Issues"
    Use `-v` and redirect stderr to a file to capture detailed protocol traces without interfering with the stdio transport.

### Verify Server Starts

Send an initialize request manually:

```bash
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}' | promptdbg lsp
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Server shut down cleanly (received shutdown/exit) |
| `1` | Server crashed or encountered fatal error |
| `2` | Invalid arguments |
| `3` | Configuration error |

## See Also

- [promptdbg dap](dap.md) - Debug Adapter Protocol server
- [promptdbg analyze](analyze.md) - CLI equivalent of LSP diagnostics
- [promptdbg fix](fix.md) - CLI equivalent of LSP code actions
- [Global Options](global-options.md) - Common options for all commands
