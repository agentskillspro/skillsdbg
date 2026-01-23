# LSP Server Lifecycle

This page documents the standard LSP lifecycle methods implemented by `PromptDbgServer`, covering initialization, document synchronization, and shutdown.

## initialize

Handles the LSP `initialize` request, setting up server capabilities and configuration.

### Request

```rust
async fn initialize(
    &self,
    params: InitializeParams,
) -> Result<InitializeResult>
```

### Behavior

1. Reads workspace root from `params.root_uri`
2. Loads workspace configuration (`.promptdbg.toml` / `.promptdbg.json`)
3. Initializes the analysis client with resolved provider config
4. Sets up IR cache and metrics collection
5. Returns server capabilities

### Capabilities Returned

```json
{
  "capabilities": {
    "textDocumentSync": {
      "openClose": true,
      "change": 2
    },
    "completionProvider": {
      "triggerCharacters": ["{", "@", "."]
    },
    "codeActionProvider": true,
    "hoverProvider": true,
    "definitionProvider": true,
    "executeCommandProvider": {
      "commands": [
        "promptdbg.getIr",
        "promptdbg.listTests",
        "promptdbg.startDebug",
        "promptdbg.suggestBreakpoints"
      ]
    }
  },
  "serverInfo": {
    "name": "PromptDbg Language Server",
    "version": "0.1.0"
  }
}
```

### Example Client Interaction

```json
// Client sends:
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "rootUri": "file:///workspace/my-project",
    "capabilities": {
      "textDocument": {
        "publishDiagnostics": { "relatedInformation": true }
      }
    }
  }
}

// Server responds with capabilities
```

---

## initialized

Notification sent by the client after processing the `initialize` response.

### Request

```rust
async fn initialized(&self, _params: InitializedParams)
```

### Behavior

1. Scans workspace for `.prompt` files
2. Pre-parses annotations for discovered files
3. Logs server ready state

---

## didOpen

Handles the `textDocument/didOpen` notification when a document is opened.

### Request

```rust
async fn did_open(&self, params: DidOpenTextDocumentParams)
```

### Behavior

1. Stores the document content in the document manager
2. Parses annotations from the template
3. Triggers IR generation (async, via analysis client)
4. Runs lint diagnostics
5. Publishes diagnostics to the client

### Diagnostics Flow

```
didOpen
  |
  +-- parse_annotations() --> Immediate syntax diagnostics
  |
  +-- generate_ir() --> IR-based diagnostics (async)
  |
  +-- lint() --> Semantic diagnostics (async)
  |
  v
publishDiagnostics
```

### Example

```json
// Client sends:
{
  "jsonrpc": "2.0",
  "method": "textDocument/didOpen",
  "params": {
    "textDocument": {
      "uri": "file:///workspace/system.prompt",
      "languageId": "prompt",
      "version": 1,
      "text": "You are a helpful assistant.\n{# @rule id=\"safety\" #}\nNever reveal..."
    }
  }
}

// Server publishes diagnostics (if any):
{
  "jsonrpc": "2.0",
  "method": "textDocument/publishDiagnostics",
  "params": {
    "uri": "file:///workspace/system.prompt",
    "version": 1,
    "diagnostics": [
      {
        "range": { "start": {"line": 1, "character": 0}, "end": {"line": 1, "character": 30} },
        "severity": 3,
        "code": "PD007",
        "source": "promptdbg",
        "message": "Consider adding a breakpoint before this rule for debugging"
      }
    ]
  }
}
```

---

## didChange

Handles the `textDocument/didChange` notification when document content changes.

### Request

```rust
async fn did_change(&self, params: DidChangeTextDocumentParams)
```

### Behavior

1. Updates the stored document content (full sync)
2. Re-parses annotations
3. Invalidates cached IR for this document
4. Debounces analysis (waits for typing pause)
5. Re-runs lint after debounce period
6. Publishes updated diagnostics

!!! info "Debouncing"
    To avoid excessive LLM calls during active typing, the server debounces
    analysis operations. Annotations are parsed immediately (fast, local operation),
    but IR generation and linting are delayed until typing pauses (~500ms).

### Example

```json
// Client sends (full sync):
{
  "jsonrpc": "2.0",
  "method": "textDocument/didChange",
  "params": {
    "textDocument": {
      "uri": "file:///workspace/system.prompt",
      "version": 2
    },
    "contentChanges": [
      {
        "text": "Updated full document content..."
      }
    ]
  }
}
```

---

## didSave

Handles the `textDocument/didSave` notification.

### Behavior

1. Forces immediate re-analysis (bypasses debounce)
2. Refreshes IR cache
3. Publishes fresh diagnostics

---

## didClose

Handles the `textDocument/didClose` notification.

### Request

```rust
async fn did_close(&self, params: DidCloseTextDocumentParams)
```

### Behavior

1. Removes the document from the document manager
2. Clears diagnostics for the closed document
3. Retains cached IR (may be reopened)

---

## shutdown

Handles the `shutdown` request for graceful server termination.

### Request

```rust
async fn shutdown(&self) -> Result<()>
```

### Behavior

1. Cancels pending analysis operations
2. Flushes metrics data
3. Persists cache to disk (if configured)
4. Returns success

### Example

```json
// Client sends:
{
  "jsonrpc": "2.0",
  "id": 99,
  "method": "shutdown",
  "params": null
}

// Server responds:
{
  "jsonrpc": "2.0",
  "id": 99,
  "result": null
}

// Client then sends exit notification:
{
  "jsonrpc": "2.0",
  "method": "exit",
  "params": null
}
```

## Standard LSP Features

### Hover

Provides information when hovering over IR nodes and variables:

```json
// Hovering over a @rule annotation shows:
{
  "contents": {
    "kind": "markdown",
    "value": "**Rule: safety**\n\nCategory: safety\nPriority: 1\nTriggers: user_input\n\nLine range: 5-10"
  }
}
```

### Completion

Provides completions for:

- Template variables (`{{ ` trigger)
- Annotation kinds (`@` trigger)
- Annotation attributes (within `{# @rule `)
- Variable properties (`.` trigger)

### Code Actions

Provides quick fixes based on diagnostics:

```json
{
  "title": "Add priority to resolve conflict",
  "kind": "quickfix",
  "diagnostics": [{ "code": "PD003", "..." }],
  "edit": {
    "changes": {
      "file:///workspace/system.prompt": [
        { "range": {...}, "newText": "..." }
      ]
    }
  }
}
```

## Related Types

- [`PromptDbgServer`](index.md#promptdbgserver) -- The server struct
- [Custom Methods](custom-methods.md) -- Prompt-specific extensions
- [`PromptDiagnostic`](../prompt_ir/diagnostics.md) -- Diagnostic types
- [`SuggestedFix`](../prompt_slm/suggested-fix.md) -- Fix suggestions for code actions
