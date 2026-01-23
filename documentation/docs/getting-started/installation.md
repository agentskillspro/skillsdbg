---
icon: material/download-circle
---

# Installation

This guide walks you through installing PromptDbg, configuring your environment, and verifying that everything works correctly.

---

## Prerequisites

Before installing PromptDbg, ensure you have the following:

| Requirement | Minimum Version | How to Check |
|-------------|----------------|--------------|
| Rust toolchain | 1.70+ | `rustc --version` |
| Cargo | (bundled with Rust) | `cargo --version` |
| Git | 2.0+ | `git --version` |
| VS Code | 1.80+ | `code --version` (optional) |
| LLM provider access | -- | API key or local endpoint |

!!! note "Rust Installation"

    If you do not have Rust installed, use [rustup](https://rustup.rs/):

    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source "$HOME/.cargo/env"
    ```

---

## Building from Source

### 1. Clone the Repository

```bash
git clone https://github.com/example/promptdbg.git
cd promptdbg
```

### 2. Build in Release Mode

=== "Release Build (recommended)"

    ```bash
    cargo build --release
    ```

    The compiled binary will be at `./target/release/promptdbg`.

=== "Debug Build (for development)"

    ```bash
    cargo build
    ```

    The compiled binary will be at `./target/debug/promptdbg`. This build includes debug symbols but runs slower.

!!! tip "Build Time"

    The first build downloads and compiles all dependencies, which may take 2-5 minutes depending on your machine. Subsequent builds are incremental and much faster.

### 3. Add to PATH

=== "Bash / Zsh"

    Add the following to your `~/.bashrc` or `~/.zshrc`:

    ```bash
    export PATH="$PATH:/path/to/promptdbg/target/release"
    ```

    Then reload your shell:

    ```bash
    source ~/.bashrc  # or ~/.zshrc
    ```

=== "Fish"

    ```fish
    fish_add_path /path/to/promptdbg/target/release
    ```

=== "System-wide (symlink)"

    ```bash
    sudo ln -sf /path/to/promptdbg/target/release/promptdbg /usr/local/bin/promptdbg
    ```

---

## Installing the VS Code Extension

The PromptDbg VS Code extension provides syntax highlighting, diagnostics, debugging support, and code lenses for `.prompt.rtpl` files.

### From VSIX (local build)

```bash
# Build the extension
cd editors/vscode
npm install && npm run package

# Install the packaged extension
code --install-extension promptdbg-*.vsix
```

### Post-Install Configuration

After installing the extension, VS Code will automatically:

1. Associate `.prompt.rtpl` files with the PromptDbg language
2. Start the LSP server when a prompt file is opened
3. Register the DAP for debugging sessions

!!! note "Extension Dependencies"

    The extension requires the `promptdbg` binary to be on your PATH. The LSP and DAP servers are launched as child processes of the extension host.

---

## Verifying Installation

Run the following commands to verify your installation is working:

```bash title="Check the binary"
promptdbg --version
```

```text title="Expected output"
promptdbg 0.1.0
```

```bash title="Check available commands"
promptdbg --help
```

```bash title="Verify provider detection"
promptdbg config show
```

!!! success "All Set"

    If `promptdbg --version` prints a version number and `promptdbg config show` reports your detected provider, you are ready to create your first prompt.

---

## Next Steps

- [Your First Prompt](first-prompt.md) -- Create and debug a `.prompt.rtpl` file
- [Configuration](configuration.md) -- Set up providers and analysis options
