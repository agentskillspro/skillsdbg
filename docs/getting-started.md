# Getting Started with PromptDbg

> **Deeper reference:** see the full [Getting Started section](../documentation/docs/getting-started/index.md) on the MkDocs site for installation, first-prompt walkthrough, configuration, and troubleshooting pages. This file is the quick in-repo snapshot.

This guide walks you through setting up PromptDbg and debugging your first prompt file.

## Prerequisites

Before installing PromptDbg, ensure you have:

- **Rust toolchain** (1.70+) – Install via [rustup](https://rustup.rs/)
- **VS Code** (1.80+) – Download from [code.visualstudio.com](https://code.visualstudio.com/)
- **LLM provider access** – API key for OpenAI, Anthropic, or a local model endpoint

Verify your Rust installation:
```bash
rustc --version
cargo --version
```

## Installation

### 1. Install the PromptDbg daemon

Clone and build the daemon:
```bash
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg
cargo build --release
```

Add the binary to your PATH:
```bash
export PATH="$PATH:$(pwd)/target/release"
```

### 2. Install the VS Code extension

1. Open VS Code
2. Go to Extensions (Ctrl+Shift+X / Cmd+Shift+X)
3. Search for "PromptDbg"
4. Click **Install**

Alternatively, install from VSIX:
```bash
code --install-extension promptdbg-0.1.0.vsix
```

### 3. Set your API key

PromptDbg auto-detects providers from environment variables. Just set one:

```bash
# OpenAI
export OPENAI_API_KEY="sk-..."

# Or Anthropic
export ANTHROPIC_API_KEY="sk-ant-..."

# Or both (you can switch between them)
```

**That's it!** No config file needed. PromptDbg will:
- Auto-detect available providers from environment variables
- Use sensible default models (GPT-4 for OpenAI, Claude Sonnet for Anthropic)
- Use the same provider for both runtime and analysis

### Optional: Custom configuration

Create `promptdbg.toml` only if you want to customize:

```toml
# Override default model
[provider]
kind = "OpenAI"
model = "gpt-4-turbo"      # Instead of default gpt-4

# Use a faster/cheaper model for analysis (optional)
[analysis]
model = "gpt-4o-mini"
```

See [Provider Configuration](providers.md) for all options.

## Your first prompt file

Create a file named `hello.prompt.rtpl`:

```
// @rule RULE:GREETING category=style
You are a friendly assistant. Always greet the user warmly.

// @condition CONDITION:FORMAL_REQUEST
{% if context.formal %}
Use formal language and address the user professionally.
{% else %}
Use casual, conversational language.
{% endif %}

// @breakpoint BREAKPOINT:BEFORE_RESPONSE conditionRef=CONDITION:FORMAL_REQUEST
Now respond to: {{ user_input }}
```

This prompt file demonstrates:
- **Rules** – Instructions that guide LLM behavior
- **Conditions** – Template logic that adapts based on context
- **Breakpoints** – Points where the debugger can pause execution

## Start debugging

1. Open `hello.prompt.rtpl` in VS Code
2. Press **F5** (or click **Debug Prompt** code lens)
3. That's it — debugging starts automatically

The debugger will:
- Auto-detect your provider from environment variables
- Render the template (prompting for variables if needed)
- Generate IR for structure analysis
- Execute against your LLM provider
- Pause at breakpoints and show trace data

### Quick input

When your prompt has variables like `{{ user_input }}`, you'll see an input prompt:

```
Enter value for 'user_input': What's the weather like?
```

Or provide context via a `.prompt.ctx.json` file alongside your prompt:
```json
{
  "user_input": "What's the weather like?",
  "context": { "formal": false }
}
```

### Debug modes

Use the dropdown next to the Debug button to switch modes:

| Mode | What it does | When to use |
|------|--------------|-------------|
| **Full Debug** (default) | Runs template + LLM with tracing | Normal debugging |
| **Template Only** | Renders template without LLM calls | Test template logic quickly |
| **Dry Run** | Shows what would be sent to LLM | Verify prompt before API call |

### Inspecting traces

After execution, the **Trace Timeline** panel shows:
- Each step of LLM reasoning
- Rules used vs. rules considered
- Breakpoint hits with source locations
- Partial and final answers

Click any trace step to jump to the corresponding source location.

## Setting breakpoints

You can set breakpoints in three ways:

1. **Annotation breakpoints** – Add `// @breakpoint BREAKPOINT:NAME` in your prompt file
2. **Gutter breakpoints** – Click the gutter next to any rule or condition line
3. **Suggested breakpoints** – Accept recommendations from the SLM via code lenses

When a breakpoint hits:
- Execution pauses
- The **Variables** panel shows current state
- Use **Continue** (F5) or **Step** (F10) to proceed

## CLI commands

PromptDbg includes a full CLI for running prompts without VS Code:

```bash
# Run a prompt with LLM
promptdbg run hello.prompt.rtpl

# Debug with breakpoints
promptdbg debug hello.prompt.rtpl

# Analyze and lint
promptdbg analyze hello.prompt.rtpl

# Render template only (no LLM)
promptdbg render hello.prompt.rtpl

# Generate test cases
promptdbg test hello.prompt.rtpl --node RULE:GREETING

# Suggest breakpoint locations
promptdbg breakpoints hello.prompt.rtpl

# Preview lint fixes
promptdbg fix hello.prompt.rtpl

# Apply lint fixes automatically
promptdbg fix hello.prompt.rtpl --apply

# Show detected provider config
promptdbg config

# Start Language Server
promptdbg lsp

# Start Debug Adapter
promptdbg dap
```

All commands support `--format json` for machine-readable output.

## Next steps

- Read the [Architecture Guide](architecture.md) for system internals
- See [Data Models](data-models.md) for type definitions
- Configure additional providers in [Provider Configuration](providers.md)
- Check the [Roadmap](roadmap.md) for upcoming features

## Troubleshooting

### Daemon not starting
Ensure the `promptdbg` binary is in your PATH and executable:
```bash
which promptdbg
promptdbg --version
```

### Provider authentication errors
Verify your API key is set correctly:
```bash
echo $OPENAI_API_KEY
```

### Template parse errors
Check for unmatched `{% %}` or `{{ }}` blocks. The LSP will highlight syntax errors inline.

### No IR generated
Ensure the SLM service is reachable. Check VS Code Output panel for connection errors.
