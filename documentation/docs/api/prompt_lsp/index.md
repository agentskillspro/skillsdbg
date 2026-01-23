# prompt_lsp

The `prompt_lsp` crate implements a Language Server Protocol (LSP) server for PromptDbg. It provides IDE features including diagnostics, code actions, semantic analysis, and custom prompt-specific operations.

## Overview

This crate provides:

- **LSP Server** -- Full LSP implementation for `.prompt` files
- **Diagnostics** -- Real-time error and warning reporting
- **Code Actions** -- Quick fixes and refactoring suggestions
- **Custom Methods** -- Prompt-specific operations beyond standard LSP

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `PromptDbgServer` | Struct | The main LSP server | [Below](#promptdbgserver) |
| Lifecycle | Methods | `initialize`, `didOpen`, `didChange`, `shutdown` | [lifecycle.md](lifecycle.md) |
| Custom Methods | Requests | `prompt/getIr`, `prompt/listTests`, `prompt/startDebug` | [custom-methods.md](custom-methods.md) |

## PromptDbgServer

The main LSP server struct that handles all protocol communication.

### Definition

```rust
pub struct PromptDbgServer {
    client: Client,
    // Internal state: documents, IR cache, analysis client, etc.
}
```

### Constructor

```rust
impl PromptDbgServer {
    pub fn new(client: Client) -> Self;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `client` | `Client` | The LSP client connection (from `tower-lsp`) |

**Example:**

```rust
use prompt_lsp::PromptDbgServer;
use tower_lsp::{LspService, Server};

let (service, socket) = LspService::new(|client| {
    PromptDbgServer::new(client)
});

// Start the server
Server::new(stdin, stdout, socket).serve(service).await;
```

## Capabilities

The server advertises the following capabilities during initialization:

| Capability | Value | Description |
|------------|-------|-------------|
| `textDocumentSync` | `Full` | Full document sync on every change |
| `completionProvider` | Enabled | Variable and annotation completions |
| `codeActionProvider` | Enabled | Quick fixes from diagnostics |
| `hoverProvider` | Enabled | Hover information for nodes and variables |
| `definitionProvider` | Enabled | Go-to-definition for variables and refs |
| `diagnosticProvider` | Enabled | Push diagnostics on document change |
| `executeCommandProvider` | Custom | Custom prompt commands |

## Supported File Types

The server activates for files matching:

- `*.prompt` -- Primary prompt files
- `*.prompt.md` -- Markdown-formatted prompt files
- `*.prompt.txt` -- Plain text prompt files

## Architecture

```
VS Code / Editor
    |
    | (LSP protocol over stdio/socket)
    v
PromptDbgServer
    |
    +-- Document Manager (tracks open files)
    |
    +-- IR Manager (maintains parsed IR per document)
    |       |
    |       +-- prompt_template::parse_annotations()
    |       +-- prompt_slm::AnalysisClient::generate_ir()
    |
    +-- Diagnostics Publisher
    |       |
    |       +-- prompt_slm::AnalysisClient::lint()
    |
    +-- Code Action Provider
    |       |
    |       +-- prompt_slm::AnalysisClient::suggest_fixes()
    |
    +-- Custom Request Handlers
            |
            +-- prompt/getIr
            +-- prompt/listTests
            +-- prompt/startDebug
```

## Quick Start

### Starting the Server

The server is typically started by the VS Code extension, but can be run manually:

```bash
promptdbg-lsp --stdio
```

### Configuration

The server reads configuration from:

1. LSP initialization parameters
2. Workspace `.promptdbg.toml` or `.promptdbg.json`
3. Environment variables (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, etc.)

```json
{
  "promptdbg": {
    "provider": "anthropic",
    "model": "claude-sonnet-4-20250514",
    "analysis": {
      "temperature": 0.1,
      "timeout_ms": 30000
    },
    "lint": {
      "on_save": true,
      "on_type": false
    }
  }
}
```

## Dependencies

- `prompt_ir` -- Shared types
- `prompt_template` -- Template parsing and annotation extraction
- `prompt_slm` -- AI analysis for diagnostics and code actions
- `prompt_runtime` -- Execution for debug integration
- `prompt_config` -- Configuration resolution
- `tower-lsp` -- LSP protocol implementation
- `tokio` -- Async runtime

## Related Documentation

- [Lifecycle Methods](lifecycle.md) -- Server initialization and document sync
- [Custom Methods](custom-methods.md) -- Prompt-specific LSP extensions
- [VS Code Extension](../../vscode/features/index.md) -- Client-side integration
