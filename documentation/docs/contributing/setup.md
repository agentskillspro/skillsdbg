---
icon: material/wrench
---

# Development Setup

This guide walks you through setting up a local development environment for PromptDbg.

---

## Prerequisites

| Tool | Version | Purpose |
|------|---------|---------|
| **Rust** | 1.70+ | Core daemon and all crates |
| **Node.js** | 18+ | VS Code extension development |
| **VS Code** | Latest | Extension testing and debugging |

!!! note "Installing Rust"

    Install Rust via [rustup](https://rustup.rs/):

    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    rustup update stable
    ```

!!! note "Installing Node.js"

    Use [nvm](https://github.com/nvm-sh/nvm) or download from [nodejs.org](https://nodejs.org/):

    ```bash
    nvm install 18
    nvm use 18
    ```

---

## Clone and Build

### Clone the repository

```bash
git clone https://github.com/example/promptdbg.git
cd promptdbg
```

### Build all crates

```bash
cargo build
```

### Run the test suite

```bash
cargo test
```

### Build the VS Code extension

```bash
cd vscode-promptdbg
npm install
npm run compile
```

!!! success "Verify your setup"

    If all commands above complete without errors, your development environment is ready.

---

## Project Structure

```
promptdbg/
├── crates/
│   ├── prompt_ir/           # Shared data types (IR, diagnostics, traces)
│   ├── prompt_template/     # Template parser and evaluator
│   ├── prompt_slm/          # SLM client for IR generation and analysis
│   ├── prompt_runtime/      # LLM execution and tracing
│   ├── prompt_lsp/          # Language Server Protocol implementation
│   ├── prompt_dap/          # Debug Adapter Protocol implementation
│   ├── prompt_config/       # Configuration resolution and validation
│   └── prompt_tests/        # CLI and test utilities
├── vscode-promptdbg/        # VS Code extension (TypeScript)
├── docs/                    # Source documentation
├── tests/                   # Integration tests
├── Cargo.toml               # Workspace manifest
└── README.md
```

!!! info "Crate dependencies"

    The crate graph flows from foundational types (`prompt_ir`) up through the template engine, runtime, and protocol layers. See the [Architecture Overview](../architecture/overview.md) for detailed dependency information.

---

## Running the Daemon

### Development mode with debug logging

```bash
RUST_LOG=debug cargo run --bin promptdbg
```

### Release mode (optimized)

```bash
cargo run --release --bin promptdbg
```

### Common environment variables

| Variable | Description | Example |
|----------|-------------|---------|
| `RUST_LOG` | Log level filter | `debug`, `info`, `prompt_lsp=trace` |
| `OPENAI_API_KEY` | OpenAI provider key | `sk-...` |
| `ANTHROPIC_API_KEY` | Anthropic provider key | `sk-ant-...` |

!!! tip "Filtering log output"

    Use module-level filters to focus on specific crates:

    ```bash
    RUST_LOG=prompt_lsp=debug,prompt_runtime=info cargo run --bin promptdbg
    ```

---

## Testing the VS Code Extension

### Launch the Extension Development Host

1. Open the `vscode-promptdbg/` directory in VS Code
2. Press ++f5++ to launch the Extension Development Host
3. In the new VS Code window, open a `.prompt.rtpl` file
4. Verify LSP features are active (syntax highlighting, diagnostics, outline)

### Development workflow

=== "Watch mode"

    Automatically recompile on changes:

    ```bash
    cd vscode-promptdbg
    npm run watch
    ```

=== "Manual compile"

    Build once:

    ```bash
    cd vscode-promptdbg
    npm run compile
    ```

=== "Run extension tests"

    Execute the extension test suite:

    ```bash
    cd vscode-promptdbg
    npm test
    ```

!!! warning "Extension Host connection"

    The extension connects to the `promptdbg` daemon via stdio. Make sure the daemon binary is built and accessible in your `PATH`, or configure the `promptdbg.serverPath` setting in the extension development host.

---

## Next Steps

- Review the [Code Style](code-style.md) guidelines before making changes
- Read the [Testing](testing.md) guide to understand test expectations
- Check the [PR Process](pr-process.md) when you are ready to submit
