# LSP Protocol

PromptDbg implements the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) to provide IDE features for prompt files. This page documents the lifecycle, standard capabilities, and custom extensions.

## Server Lifecycle

```mermaid
sequenceDiagram
    participant Client as Editor (LSP Client)
    participant Server as prompt_lsp

    Client->>Server: initialize (capabilities, root URI)
    Server-->>Client: InitializeResult (server capabilities)
    Client->>Server: initialized
    Note over Server: Server is now ready

    loop Document Session
        Client->>Server: textDocument/didOpen
        Server-->>Client: textDocument/publishDiagnostics
        Client->>Server: textDocument/didChange
        Server-->>Client: textDocument/publishDiagnostics
        Client->>Server: textDocument/didClose
    end

    Client->>Server: shutdown
    Server-->>Client: null
    Client->>Server: exit
    Note over Server: Process exits
```

## Server Capabilities

The `initialize` response declares the following capabilities:

```json
{
  "capabilities": {
    "textDocumentSync": {
      "openClose": true,
      "change": 2,
      "save": { "includeText": true }
    },
    "completionProvider": {
      "triggerCharacters": ["{", "$", "."],
      "resolveProvider": true
    },
    "hoverProvider": true,
    "documentSymbolProvider": true,
    "semanticTokensProvider": {
      "legend": {
        "tokenTypes": [
          "variable", "keyword", "string", "comment",
          "operator", "function", "type", "parameter"
        ],
        "tokenModifiers": [
          "declaration", "definition", "readonly",
          "deprecated", "documentation"
        ]
      },
      "full": true,
      "range": true
    },
    "codeLensProvider": { "resolveProvider": true },
    "diagnosticProvider": {
      "interFileDependencies": false,
      "workspaceDiagnostics": false
    },
    "codeActionProvider": {
      "codeActionKinds": ["quickfix", "source"]
    }
  }
}
```

## Document Synchronization

### Open and Change

When a document is opened or modified, PromptDbg triggers the full analysis pipeline:

| Step | Action | Timing |
|------|--------|--------|
| 1 | Receive document content | Immediate |
| 2 | Compute SHA-256 hash | <1ms |
| 3 | Check IR cache | <1ms |
| 4 | SLM parse (on cache miss) | 50-200ms |
| 5 | Regex fallback (if SLM unavailable) | <5ms |
| 6 | Template validation | <5ms |
| 7 | Publish diagnostics | Immediate |

!!! info "Incremental Sync"
    PromptDbg uses `TextDocumentSyncKind.Incremental` (value `2`) for change notifications. The server maintains the full document state internally and applies incremental edits efficiently.

### Debouncing

To avoid excessive SLM calls during rapid typing, the server debounces `didChange` notifications:

- **Debounce window**: 300ms after the last keystroke.
- **Immediate mode**: Syntax-only validation runs immediately; SLM parsing is debounced.
- **Cancel-on-new**: A new edit cancels any in-flight SLM request for the same document.

## Document Symbols

PromptDbg provides document symbols for prompt structure navigation:

| Symbol Kind | Maps To |
|------------|---------|
| `Module` | Top-level prompt sections |
| `Variable` | Template variable declarations |
| `Function` | Provider call blocks |
| `String` | Static text segments |
| `Boolean` | Conditional branches |
| `Array` | Loop constructs |
| `Key` | Metadata fields |

Example response for a prompt file:

```json
[
  {
    "name": "system",
    "kind": 2,
    "range": { "start": {"line": 0, "character": 0}, "end": {"line": 5, "character": 0} },
    "children": [
      {
        "name": "${persona}",
        "kind": 13,
        "range": { "start": {"line": 2, "character": 4}, "end": {"line": 2, "character": 18} }
      }
    ]
  },
  {
    "name": "call: gpt-4",
    "kind": 12,
    "range": { "start": {"line": 7, "character": 0}, "end": {"line": 15, "character": 0} }
  }
]
```

## Semantic Tokens

Semantic tokens provide rich syntax highlighting beyond what TextMate grammars can achieve:

### Token Types

| Token Type | Usage in Prompts |
|-----------|-----------------|
| `variable` | Template variables (`${name}`) |
| `keyword` | Template directives (`@if`, `@for`, `@include`) |
| `string` | Literal prompt text |
| `comment` | Comment blocks (`{# ... #}`) |
| `operator` | Template operators (`|`, `==`, `!=`) |
| `function` | Provider call identifiers |
| `type` | Model names and provider types |
| `parameter` | Configuration parameters in metadata |

### Token Modifiers

| Modifier | Meaning |
|----------|---------|
| `declaration` | First occurrence of a variable |
| `definition` | Variable with a default value |
| `readonly` | System-provided variables (e.g., `${__file__}`) |
| `deprecated` | Variables marked for removal |
| `documentation` | Documentation comment content |

### Encoding

Tokens are encoded as delta-encoded integers per the LSP specification:

```
[deltaLine, deltaStartChar, length, tokenType, tokenModifiers]
```

## Code Lenses

Code lenses provide inline actions above prompt sections:

| Lens | Location | Action |
|------|----------|--------|
| **Run** | Above provider call blocks | Executes the prompt and shows the result |
| **Debug** | Above provider call blocks | Launches a DAP session at that call |
| **Analyze** | Above the document header | Runs token count and cost analysis |
| **Expand** | Above template blocks | Shows the fully expanded text |
| **Cache Status** | Above provider call blocks | Shows cache hit/miss status |

Example lens response:

```json
[
  {
    "range": { "start": {"line": 7, "character": 0}, "end": {"line": 7, "character": 0} },
    "command": {
      "title": "Run Prompt",
      "command": "promptdbg.runPrompt",
      "arguments": [{"uri": "file:///workspace/prompt.md", "nodeId": "call_0"}]
    }
  },
  {
    "range": { "start": {"line": 7, "character": 0}, "end": {"line": 7, "character": 0} },
    "command": {
      "title": "Debug",
      "command": "promptdbg.debugPrompt",
      "arguments": [{"uri": "file:///workspace/prompt.md", "nodeId": "call_0"}]
    }
  }
]
```

## Diagnostics

PromptDbg publishes diagnostics for various error conditions:

### Severity Levels

| Severity | Used For |
|----------|----------|
| **Error** | Template parse errors, undefined variables, type mismatches |
| **Warning** | Deprecated variables, unused variables, large token counts |
| **Information** | SLM unavailability, cache misses, provider hints |
| **Hint** | Style suggestions, optimization opportunities |

### Diagnostic Sources

| Source Tag | Origin |
|-----------|--------|
| `promptdbg(template)` | Template validation errors |
| `promptdbg(slm)` | SLM parsing issues |
| `promptdbg(config)` | Configuration problems |
| `promptdbg(provider)` | Provider connectivity issues |
| `promptdbg(analysis)` | Token count warnings |

### Example Diagnostics

```json
[
  {
    "range": { "start": {"line": 3, "character": 4}, "end": {"line": 3, "character": 16} },
    "severity": 1,
    "source": "promptdbg(template)",
    "message": "Undefined variable: 'user_name'. Did you mean 'username'?",
    "code": "undefined-variable",
    "codeDescription": { "href": "https://promptdbg.dev/docs/errors/undefined-variable" },
    "data": {
      "quickfix": {
        "title": "Replace with 'username'",
        "edit": { "newText": "${username}" }
      }
    }
  }
]
```

## Code Actions

PromptDbg provides quickfix and source code actions:

| Action Kind | Trigger | Effect |
|-------------|---------|--------|
| `quickfix` | Undefined variable | Suggests closest match |
| `quickfix` | Missing config field | Adds field to `promptdbg.toml` |
| `quickfix` | Invalid config value | Offers valid alternatives |
| `source` | Unused variable | Removes the variable declaration |
| `source` | Template optimization | Restructures for fewer tokens |

## Custom Methods

Beyond standard LSP methods, PromptDbg exposes custom request types under the `prompt/` namespace:

### `prompt/execute`

Executes a prompt and returns the result inline.

**Request:**
```json
{
  "method": "prompt/execute",
  "params": {
    "textDocument": { "uri": "file:///workspace/prompt.md" },
    "nodeId": "call_0",
    "variables": { "name": "Alice" }
  }
}
```

**Response:**
```json
{
  "result": {
    "output": "Hello Alice, how can I help you today?",
    "tokens": { "prompt": 42, "completion": 12, "total": 54 },
    "latency_ms": 1250,
    "model": "gpt-4",
    "cached": false
  }
}
```

### `prompt/analyze`

Runs analysis on a prompt without executing it against a provider.

**Request:**
```json
{
  "method": "prompt/analyze",
  "params": {
    "textDocument": { "uri": "file:///workspace/prompt.md" },
    "includeTokenCount": true,
    "includeCostEstimate": true
  }
}
```

**Response:**
```json
{
  "result": {
    "tokenCount": { "estimated": 156, "model": "gpt-4" },
    "costEstimate": { "input": 0.0047, "currency": "USD" },
    "variables": ["persona", "context", "query"],
    "sections": 3,
    "providerCalls": 1
  }
}
```

### `prompt/cacheStatus`

Returns the current state of the IR cache.

**Request:**
```json
{
  "method": "prompt/cacheStatus",
  "params": {}
}
```

**Response:**
```json
{
  "result": {
    "entries": 12,
    "maxEntries": 100,
    "hitRate": 0.87,
    "diskEnabled": true,
    "diskSize": 245760
  }
}
```

!!! warning "Custom Method Stability"
    Methods under the `prompt/` namespace are not part of the LSP specification and may change between PromptDbg versions. Client extensions should check the server capabilities for supported custom methods.
