---
hide:
  - navigation
  - toc
---

# PromptDbg

**Debug your LLM prompts like code** -- with breakpoints, traces, and static analysis.

PromptDbg treats LLM prompts as first-class programs. Edit structured `.prompt.rtpl` files with syntax-aware tooling, set breakpoints on rules and conditions, step through prompt execution, and trace exactly which instructions fire during every LLM call.

---

## Key Features

<div class="grid cards" markdown>

-   **Structured Editing**

    ---

    Prompts get outline trees, semantic tokens, code lenses, and diagnostics -- just like Rust or TypeScript files.

-   **Deterministic Debugging**

    ---

    Step through execution, halt on guardrails, inspect evaluated branches, and replay traces when regressions appear.

-   **LLM-Powered Analysis**

    ---

    An LLM analyzer handles IR generation, linting, test generation, and breakpoint suggestions to keep feedback loops fast.

-   **Provider Flexibility**

    ---

    Swap between OpenAI, Anthropic, custom HTTP endpoints, or local models without rewriting prompts or tooling.

</div>

---

## Quick Start

### 1. Install

```bash
git clone https://github.com/skelf-research/lmdbg.git
cd promptdbg && cargo build --release
export PATH="$PATH:$(pwd)/target/release"
```

### 2. Set your API key

```bash
export OPENAI_API_KEY="sk-..."   # or ANTHROPIC_API_KEY
```

### 3. Create a prompt

Create `hello.prompt.rtpl`:

```
// @rule RULE:GREETING
You are a friendly assistant.

{{ user_input }}
```

### 4. Debug

=== "VS Code"

    Open the file and press ++f5++. PromptDbg auto-detects your provider.

=== "CLI"

    ```bash
    promptdbg debug hello.prompt.rtpl --context '{"user_input": "Hello!"}'
    ```

---

## How It Works

```mermaid
graph LR
    A[.prompt.rtpl file] --> B[Template Engine]
    B --> C[SLM Compiler]
    C --> D[Prompt IR]
    D --> E[LSP Features]
    D --> F[Runtime]
    F --> G[LLM Provider]
    G --> H[Execution Trace]
```

1. **Template evaluation** -- Render the prompt with provided context variables
2. **IR generation** -- The SLM compiler extracts rules, conditions, and breakpoints into a stable IR
3. **Runtime execution** -- Send the rendered prompt to your LLM provider with trace instrumentation
4. **Trace collection** -- Structured traces report which rules fired and where breakpoints triggered

---

## Next Steps

- [Getting Started](getting-started/index.md) -- Full installation and first prompt walkthrough
- [User Guide](guide/index.md) -- Deep dives on templates, debugging, and providers
- [CLI Reference](cli/index.md) -- All CLI commands and options
- [VS Code Extension](vscode/index.md) -- Editor integration features
- [API Reference](api/index.md) -- Rust library documentation for developers
