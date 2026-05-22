---
description: The PromptDbg VS Code extension — gutter breakpoints, step-debug, outline tree, semantic tokens, code lenses, and inline diagnostics for LLM prompts.
---

# VS Code Extension

The **PromptDbg VS Code Extension** brings the full power of PromptDbg directly into your editor. Debug prompt templates, set breakpoints, run tests, and analyze LLM interactions without leaving VS Code.

---

## Feature Highlights

<div class="grid cards" markdown>

-   :material-palette-swatch:{ .lg .middle } **Syntax Highlighting**

    ---

    Rich TextMate grammar support for `.prompt.rtpl` files with highlighting for template delimiters, annotations, and variables.

    [:octicons-arrow-right-24: Learn more](features/syntax-highlighting.md)

-   :material-bug:{ .lg .middle } **Integrated Debugging**

    ---

    Full DAP-based debugging with breakpoints, step/continue, variable inspection, and a dedicated trace panel.

    [:octicons-arrow-right-24: Learn more](debugging/index.md)

-   :material-code-tags:{ .lg .middle } **Code Lenses**

    ---

    Inline actions to run tests, toggle breakpoints, generate tests, and debug prompts directly from your template files.

    [:octicons-arrow-right-24: Learn more](features/code-lenses.md)

-   :material-language-typescript:{ .lg .middle } **LSP Integration**

    ---

    Document symbols, semantic tokens, and real-time diagnostics powered by the PromptDbg language server.

    [:octicons-arrow-right-24: Learn more](features/index.md)

</div>

---

## Quick Start

1. Install the extension from the [VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=promptdbg.promptdbg)
2. Ensure the `promptdbg` binary is available in your `PATH`
3. Open any `.prompt.rtpl` file to activate the extension

!!! tip "Provider Auto-Detection"
    The extension automatically detects configured LLM providers from your environment variables (e.g., `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`). No additional configuration is needed if your provider keys are already set.

---

## Architecture

The extension consists of two main components:

| Component | Protocol | Purpose |
|-----------|----------|---------|
| Language Server | LSP | Symbols, diagnostics, semantic tokens, code lenses |
| Debug Adapter | DAP | Breakpoints, stepping, variable inspection, trace |

Both components communicate with the `promptdbg` binary, which handles template parsing, provider communication, and execution tracing.

```
VS Code Extension
    |
    |-- LSP Client -----> promptdbg server (language features)
    |
    |-- DAP Client -----> promptdbg server (debugging)
```

---

## Supported File Types

| Extension | Language ID | Description |
|-----------|-------------|-------------|
| `.prompt.rtpl` | `promptdbg-template` | PromptDbg template files |

---

## Requirements

- VS Code 1.80 or later
- `promptdbg` binary installed and available in `PATH`
- At least one LLM provider configured via environment variables

---

## Next Steps

- [Installation Guide](installation.md) -- Detailed installation instructions
- [Features Overview](features/index.md) -- Explore all editor features
- [Debugging Guide](debugging/index.md) -- Set up and use the debugger
- [Commands Reference](commands.md) -- All available commands
- [Settings Reference](settings.md) -- Configure the extension
