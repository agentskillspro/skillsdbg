# Launch Configurations

Launch configurations define how the PromptDbg debugger starts and connects to your template files. They are stored in `.vscode/launch.json` in your workspace.

---

## Basic Configuration

A minimal launch configuration for PromptDbg:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug Current Template",
      "program": "${file}"
    }
  ]
}
```

---

## All Configuration Attributes

| Attribute | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `type` | `string` | Yes | -- | Must be `"promptdbg"` |
| `request` | `string` | Yes | -- | Must be `"launch"` |
| `name` | `string` | Yes | -- | Display name for the configuration |
| `program` | `string` | Yes | -- | Path to the `.prompt.rtpl` file |
| `provider` | `string` | No | Auto-detect | LLM provider to use |
| `model` | `string` | No | Provider default | Model name for the provider |
| `envApiKey` | `string` | No | Auto-detect | Environment variable name for API key |
| `input` | `object` | No | `{}` | Input variables for the template |
| `templateContext` | `object` | No | `{}` | Additional template context data |
| `templateOnly` | `boolean` | No | `false` | Debug template rendering without calling LLM |
| `stopOnEntry` | `boolean` | No | `false` | Break immediately on first line |

---

## Attribute Details

### `type`

Must always be `"promptdbg"`. This tells VS Code to use the PromptDbg debug adapter.

```json
"type": "promptdbg"
```

### `program`

Path to the template file to debug. Supports VS Code variables:

```json
"program": "${file}"                          // Current open file
"program": "${workspaceFolder}/prompts/main.prompt.rtpl"  // Specific file
"program": "${input:templateFile}"            // Prompt user for file
```

### `provider`

The LLM provider to use. If not specified, the extension auto-detects from environment variables.

```json
"provider": "openai"       // OpenAI
"provider": "anthropic"    // Anthropic
"provider": "azure"        // Azure OpenAI
"provider": "google"       // Google AI
"provider": "ollama"       // Ollama (local)
```

### `model`

The specific model to use with the chosen provider.

```json
"model": "gpt-4"                    // OpenAI
"model": "claude-3-opus-20240229"   // Anthropic
"model": "gpt-4"                    // Azure OpenAI (deployment name)
"model": "gemini-pro"               // Google AI
"model": "llama2"                   // Ollama
```

### `envApiKey`

Override the environment variable used for the API key:

```json
"envApiKey": "MY_CUSTOM_OPENAI_KEY"   // Use a custom env var
"envApiKey": "OPENAI_API_KEY"         // Explicit default for OpenAI
```

!!! warning "Security"
    Never put API keys directly in `launch.json`. Always use environment variable references.

### `input`

Provide input variables that the template expects:

```json
"input": {
  "user_name": "Alice",
  "query": "What is the weather today?",
  "context": {
    "location": "San Francisco",
    "preferences": ["concise", "friendly"]
  }
}
```

### `templateContext`

Additional context data available to the template engine but not part of the user input:

```json
"templateContext": {
  "system_version": "2.0",
  "feature_flags": {
    "new_format": true,
    "verbose_mode": false
  },
  "examples": [
    {"input": "Hello", "output": "Hi there!"}
  ]
}
```

!!! info "Input vs. TemplateContext"
    - `input`: Represents user-provided data (what the end-user sends)
    - `templateContext`: Represents system configuration (what the developer sets)

    Both are available as variables in the template, but they are displayed in separate scopes in the Variables view during debugging.

### `templateOnly`

When set to `true`, the debugger evaluates the template without making any LLM provider calls. This is useful for:

- Debugging template logic without incurring API costs
- Testing template rendering with mock data
- Validating variable substitution and control flow

```json
"templateOnly": true
```

!!! tip "Cost-Free Debugging"
    Use `templateOnly: true` during template development to iterate quickly without spending on API calls. Switch to `false` when you're ready to test the full pipeline.

### `stopOnEntry`

When set to `true`, the debugger breaks at the very first line of the template before any evaluation:

```json
"stopOnEntry": true
```

---

## Complete Examples

### OpenAI with Input

```json
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug with OpenAI",
  "program": "${file}",
  "provider": "openai",
  "model": "gpt-4",
  "input": {
    "user_message": "Explain quantum computing"
  },
  "stopOnEntry": true
}
```

### Anthropic with Context

```json
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug with Anthropic",
  "program": "${workspaceFolder}/prompts/assistant.prompt.rtpl",
  "provider": "anthropic",
  "model": "claude-3-opus-20240229",
  "input": {
    "query": "How does photosynthesis work?"
  },
  "templateContext": {
    "persona": "science_teacher",
    "detail_level": "intermediate"
  }
}
```

### Template-Only Debugging

```json
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug Template Only",
  "program": "${file}",
  "templateOnly": true,
  "input": {
    "user_name": "Test User",
    "items": ["apple", "banana", "cherry"]
  }
}
```

### Multiple Configurations

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Quick Debug (Template Only)",
      "program": "${file}",
      "templateOnly": true
    },
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Full Debug (OpenAI)",
      "program": "${file}",
      "provider": "openai",
      "model": "gpt-4",
      "stopOnEntry": true
    },
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Full Debug (Anthropic)",
      "program": "${file}",
      "provider": "anthropic",
      "model": "claude-3-opus-20240229"
    }
  ]
}
```

---

## VS Code Variables

The following VS Code variables are supported in configuration values:

| Variable | Description |
|----------|-------------|
| `${file}` | Current open file path |
| `${fileBasename}` | Current file name without path |
| `${fileDirname}` | Directory of the current file |
| `${workspaceFolder}` | Root workspace folder path |
| `${env:VAR_NAME}` | Environment variable value |
| `${input:id}` | Prompt user for input |

---

## Configuration Snippets

The extension provides IntelliSense snippets when editing `launch.json`. Type `"promptdbg"` in the configurations array to see available templates:

| Snippet | Description |
|---------|-------------|
| `PromptDbg: Debug Current File` | Basic config for current file |
| `PromptDbg: Debug with Provider` | Config with provider and model |
| `PromptDbg: Template Only` | Template-only debug config |
| `PromptDbg: Full Config` | All attributes with defaults |

!!! tip "Quick Setup"
    Press ++ctrl+shift+p++, type "Debug: Add Configuration", and select one of the PromptDbg snippets to quickly add a configuration.
