# Installation

This page covers how to install and set up the PromptDbg VS Code extension.

---

## Requirements

Before installing the extension, ensure you have:

| Requirement | Minimum Version | Notes |
|-------------|-----------------|-------|
| VS Code | 1.80+ | Stable or Insiders build |
| `promptdbg` binary | Latest | Must be in your system `PATH` |
| Node.js | 18+ | Required for extension host |

---

## Installation Methods

### From the Marketplace

The recommended way to install the extension:

1. Open VS Code
2. Press ++ctrl+shift+x++ to open the Extensions view
3. Search for **"PromptDbg"**
4. Click **Install**

Alternatively, install directly from the command line:

```bash
code --install-extension promptdbg.promptdbg
```

### From VSIX File

For offline installations or pre-release versions:

=== "Download and Install"

    ```bash
    # Download the latest VSIX from GitHub releases
    curl -L -o promptdbg.vsix \
      https://github.com/promptdbg/promptdbg-vscode/releases/latest/download/promptdbg.vsix

    # Install the VSIX
    code --install-extension promptdbg.vsix
    ```

=== "Via VS Code UI"

    1. Press ++ctrl+shift+p++ to open the Command Palette
    2. Type **"Extensions: Install from VSIX..."**
    3. Navigate to the downloaded `.vsix` file
    4. Click **Install**

### From Source

For development or custom builds:

```bash
# Clone the repository
git clone https://github.com/promptdbg/promptdbg-vscode.git
cd promptdbg-vscode

# Install dependencies
npm install

# Build and package
npm run package

# Install the generated VSIX
code --install-extension promptdbg-*.vsix
```

---

## Installing the PromptDbg Binary

The extension requires the `promptdbg` binary to provide language features and debugging capabilities.

=== "Cargo (Recommended)"

    ```bash
    cargo install promptdbg
    ```

=== "Homebrew (macOS)"

    ```bash
    brew install promptdbg/tap/promptdbg
    ```

=== "Pre-built Binary"

    ```bash
    # Linux (x86_64)
    curl -L https://github.com/promptdbg/promptdbg/releases/latest/download/promptdbg-linux-x86_64.tar.gz \
      | tar xz -C /usr/local/bin

    # macOS (Apple Silicon)
    curl -L https://github.com/promptdbg/promptdbg/releases/latest/download/promptdbg-darwin-aarch64.tar.gz \
      | tar xz -C /usr/local/bin
    ```

### Verify Installation

```bash
promptdbg --version
```

!!! warning "PATH Configuration"
    The `promptdbg` binary must be accessible from your `PATH`. If you install it to a custom location, update the `promptdbg.serverPath` setting in VS Code:

    ```json
    {
      "promptdbg.serverPath": "/custom/path/to/promptdbg"
    }
    ```

---

## Provider Configuration

The extension auto-detects LLM providers from environment variables. Set the appropriate variable for your provider:

| Provider | Environment Variable |
|----------|---------------------|
| OpenAI | `OPENAI_API_KEY` |
| Anthropic | `ANTHROPIC_API_KEY` |
| Azure OpenAI | `AZURE_OPENAI_API_KEY` |
| Google AI | `GOOGLE_AI_API_KEY` |
| Ollama | `OLLAMA_HOST` (defaults to `localhost:11434`) |

!!! tip "Multiple Providers"
    You can configure multiple providers simultaneously. The extension will detect all available providers and let you choose which one to use for debugging and testing.

---

## Verifying the Extension

After installation, verify everything is working:

1. Open a `.prompt.rtpl` file (or create one with basic content)
2. Check for syntax highlighting in the editor
3. Open the Output panel (++ctrl+shift+u++) and select **"PromptDbg"** from the dropdown
4. Verify the language server started successfully

!!! success "Expected Output"
    ```
    [Info] PromptDbg Language Server starting...
    [Info] Server binary: /usr/local/bin/promptdbg
    [Info] Detected providers: openai, anthropic
    [Info] Language server ready.
    ```

---

## Updating the Extension

The extension updates automatically when a new version is published to the Marketplace. To manually check for updates:

1. Press ++ctrl+shift+x++ to open Extensions
2. Click the **...** menu at the top of the Extensions view
3. Select **"Check for Extension Updates"**

!!! note "Binary Updates"
    The extension and the `promptdbg` binary are versioned independently. After updating the extension, check if a binary update is also recommended:

    ```bash
    promptdbg self-update
    ```

---

## Uninstalling

To uninstall the extension:

```bash
code --uninstall-extension promptdbg.promptdbg
```

Or use the Extensions view in VS Code to find and uninstall PromptDbg.
