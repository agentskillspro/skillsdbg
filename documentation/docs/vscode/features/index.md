# Features Overview

The PromptDbg VS Code extension provides a comprehensive set of editor features for working with `.prompt.rtpl` template files. All features are powered by the PromptDbg Language Server Protocol (LSP) implementation.

---

## Feature Summary

| Feature | Description | Protocol |
|---------|-------------|----------|
| [Syntax Highlighting](syntax-highlighting.md) | TextMate grammar for template syntax | TextMate |
| [Code Lenses](code-lenses.md) | Inline actions above rules and sections | LSP |
| [Diagnostics](diagnostics.md) | Real-time errors, warnings, and hints | LSP |
| [Document Symbols](document-symbols.md) | Outline view and symbol navigation | LSP |
| [Semantic Tokens](semantic-tokens.md) | Context-aware token classification | LSP |

---

## How Features Activate

Features activate automatically when you open a `.prompt.rtpl` file. The extension:

1. Detects the file type by extension
2. Starts the PromptDbg language server (if not already running)
3. Applies TextMate grammar for immediate syntax highlighting
4. Initializes LSP features (symbols, diagnostics, semantic tokens, code lenses)

```mermaid
graph LR
    A[Open .prompt.rtpl] --> B[TextMate Grammar]
    A --> C[Start LSP Server]
    C --> D[Document Symbols]
    C --> E[Diagnostics]
    C --> F[Semantic Tokens]
    C --> G[Code Lenses]
```

---

## TextMate vs. Semantic Highlighting

The extension uses two layers of highlighting:

!!! info "Layer 1: TextMate Grammar"
    Provides instant syntax highlighting based on regex patterns. This activates immediately when a file is opened, even before the language server is ready.

    - Template delimiters: `{{ }}`, `{% %}`
    - Comments and annotations: `// @`
    - String literals and numbers

!!! info "Layer 2: Semantic Tokens"
    Provides context-aware highlighting from the language server. This activates once the server has parsed the file and understands the semantic structure.

    - Variable types and scopes
    - Rule vs. condition identifiers
    - Provider-specific directives

Semantic tokens override TextMate tokens where applicable, providing more accurate highlighting as the language server processes the file.

---

## LSP Capabilities

The PromptDbg language server advertises the following capabilities:

```json
{
  "capabilities": {
    "textDocumentSync": "incremental",
    "documentSymbolProvider": true,
    "semanticTokensProvider": {
      "full": true,
      "range": true
    },
    "codeLensProvider": {
      "resolveProvider": true
    },
    "diagnosticProvider": {
      "interFileDependencies": false,
      "workspaceDiagnostics": false
    }
  }
}
```

---

## Feature Interactions

Features work together to provide a cohesive editing experience:

- **Diagnostics + Code Lenses**: When a diagnostic error is present on a rule, the "Run Tests" code lens updates to show a warning indicator.
- **Document Symbols + Breakpoints**: Symbol boundaries determine valid breakpoint locations.
- **Semantic Tokens + Diagnostics**: Undefined variables highlighted by semantic tokens also produce diagnostic warnings.

---

## Next Steps

Explore each feature in detail:

- [Syntax Highlighting](syntax-highlighting.md) -- TextMate grammar and scopes
- [Code Lenses](code-lenses.md) -- Inline actions and commands
- [Diagnostics](diagnostics.md) -- Errors, warnings, and hints
- [Document Symbols](document-symbols.md) -- Outline and navigation
- [Semantic Tokens](semantic-tokens.md) -- Context-aware tokens
