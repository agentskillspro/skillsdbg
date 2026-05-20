# Provider Configuration

> **Deeper reference:** see the full [Providers section](../documentation/docs/guide/providers/index.md) on the MkDocs site for per-provider setup pages (OpenAI, Anthropic, custom HTTP, local) plus a provider comparison. This file is the quick in-repo snapshot.

PromptDbg supports multiple LLM providers through a unified configuration system. This guide covers setup for each supported provider.

## Zero-config setup

**No configuration file is required.** PromptDbg auto-detects providers from environment variables:

| Environment Variable | Provider | Default Model |
|---------------------|----------|---------------|
| `OPENAI_API_KEY` | OpenAI | `gpt-4` |
| `ANTHROPIC_API_KEY` | Anthropic | `claude-sonnet-4-20250514` |
| `TOGETHER_API_KEY` | Together AI | `meta-llama/Llama-3-70b-chat-hf` |
| `GROQ_API_KEY` | Groq | `llama-3.1-70b-versatile` |

Just set an environment variable and press F5 to debug:
```bash
export OPENAI_API_KEY="sk-..."
```

If multiple keys are set, PromptDbg uses the first one found (in the order above). Use a config file to override.

## Configuration sources

Provider settings are resolved in the following order (highest precedence first):

1. **Debug launch config** – VS Code `launch.json` or inline debug settings
2. **Per-file annotations** – `// @provider openai model=gpt-4` in prompt files
3. **Workspace config** – `promptdbg.toml` in project root
4. **Editor settings** – VS Code `settings.json` under `promptDbg.*`
5. **Auto-detection** – Environment variables (see above)

## Runtime vs Analysis Providers

PromptDbg uses **two provider configurations**:

| Config Section | Purpose | Recommendation |
|----------------|---------|----------------|
| `[provider]` | Executes prompts during debugging | Your target model (GPT-4, Claude, etc.) |
| `[analysis]` | Powers IR generation, linting, tests | Fast/cheap model (GPT-4o-mini, Haiku) |

```toml
# Example: Different models for runtime vs analysis
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"

[analysis]
provider = "OpenAI"
model = "gpt-4o-mini"
api_key_env = "OPENAI_API_KEY"
```

If `[analysis]` is omitted, it defaults to using `[provider]` settings.

See [Analysis Prompts](analysis-prompts.md) for detailed analysis configuration.

## Configuration schema

All providers use the `ProviderConfig` structure:

```toml
[provider]
kind = "OpenAI"           # OpenAI | Anthropic | CustomHttp | Local
model = "gpt-4"           # Model identifier
endpoint = ""             # Optional: override default endpoint
api_key = ""              # Literal key (not recommended)
api_key_env = "KEY_VAR"   # Environment variable containing key
timeout_ms = 30000        # Request timeout in milliseconds
```

## OpenAI

### Basic setup

```toml
[provider]
kind = "OpenAI"
model = "gpt-4"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000
```

Set your API key:
```bash
export OPENAI_API_KEY="sk-..."
```

### Supported models
- `gpt-4`, `gpt-4-turbo`, `gpt-4o`
- `gpt-3.5-turbo`
- `o1-preview`, `o1-mini`

### Azure OpenAI

For Azure-hosted OpenAI, use `CustomHttp` with your deployment endpoint:

```toml
[provider]
kind = "CustomHttp"
model = "your-deployment-name"
endpoint = "https://your-resource.openai.azure.com/openai/deployments/your-deployment/chat/completions?api-version=2024-02-15-preview"
api_key_env = "AZURE_OPENAI_KEY"
timeout_ms = 30000

[provider.headers]
"api-key" = "${AZURE_OPENAI_KEY}"
```

## Anthropic

### Basic setup

```toml
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 60000
```

Set your API key:
```bash
export ANTHROPIC_API_KEY="sk-ant-..."
```

### Supported models
- `claude-sonnet-4-20250514`
- `claude-opus-4-20250514`
- `claude-3-5-sonnet-20241022`
- `claude-3-5-haiku-20241022`

### Configuration notes
- Anthropic models may require longer timeouts due to extended thinking
- The adapter automatically sets required headers (`anthropic-version`, `x-api-key`)

## Custom HTTP (OpenAI-compatible)

Use `CustomHttp` for any endpoint that follows the OpenAI chat completions API format.

### Basic setup

```toml
[provider]
kind = "CustomHttp"
model = "your-model"
endpoint = "https://api.example.com/v1/chat/completions"
api_key_env = "CUSTOM_API_KEY"
timeout_ms = 30000
```

### Custom headers

Add custom headers for authentication or routing:

```toml
[provider]
kind = "CustomHttp"
model = "mixtral-8x7b"
endpoint = "https://api.together.xyz/v1/chat/completions"
api_key_env = "TOGETHER_API_KEY"

[provider.headers]
"X-Custom-Header" = "value"
```

### Examples

**Together AI:**
```toml
[provider]
kind = "CustomHttp"
model = "meta-llama/Llama-3-70b-chat-hf"
endpoint = "https://api.together.xyz/v1/chat/completions"
api_key_env = "TOGETHER_API_KEY"
```

**Groq:**
```toml
[provider]
kind = "CustomHttp"
model = "llama-3.1-70b-versatile"
endpoint = "https://api.groq.com/openai/v1/chat/completions"
api_key_env = "GROQ_API_KEY"
```

**OpenRouter:**
```toml
[provider]
kind = "CustomHttp"
model = "anthropic/claude-3.5-sonnet"
endpoint = "https://openrouter.ai/api/v1/chat/completions"
api_key_env = "OPENROUTER_API_KEY"

[provider.headers]
"HTTP-Referer" = "https://promptdbg.dev"
```

## Local providers

Use `Local` for models running on your machine via Ollama, LM Studio, or similar tools.

### Ollama

Start Ollama with your preferred model:
```bash
ollama serve
ollama pull llama3.1
```

Configure PromptDbg:
```toml
[provider]
kind = "Local"
model = "llama3.1"
endpoint = "http://localhost:11434/v1/chat/completions"
timeout_ms = 120000  # Local models may be slower
```

### LM Studio

1. Start LM Studio and load a model
2. Enable the local server (default: `http://localhost:1234`)

```toml
[provider]
kind = "Local"
model = "local-model"
endpoint = "http://localhost:1234/v1/chat/completions"
timeout_ms = 120000
```

### vLLM

For vLLM deployments:
```toml
[provider]
kind = "Local"
model = "meta-llama/Llama-3-8b-chat-hf"
endpoint = "http://localhost:8000/v1/chat/completions"
timeout_ms = 60000
```

## Per-file annotations

Override provider settings for specific prompt files:

```
// @provider openai model=gpt-4-turbo
// @provider.timeout 60000

You are a helpful assistant...
```

Supported annotations:
- `// @provider <kind> model=<model>`
- `// @provider.endpoint <url>`
- `// @provider.timeout <ms>`

## VS Code launch configuration

Configure providers in `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug with GPT-4",
      "program": "${file}",
      "provider": {
        "kind": "OpenAI",
        "model": "gpt-4",
        "api_key_env": "OPENAI_API_KEY"
      }
    },
    {
      "type": "promptdbg",
      "request": "launch",
      "name": "Debug with Claude",
      "program": "${file}",
      "provider": {
        "kind": "Anthropic",
        "model": "claude-sonnet-4-20250514",
        "api_key_env": "ANTHROPIC_API_KEY"
      }
    }
  ]
}
```

## Troubleshooting

### Authentication errors

```
ProviderAuthError: Invalid API key for OpenAI
```

- Verify your API key is set: `echo $OPENAI_API_KEY`
- Check the key has appropriate permissions
- Ensure `api_key_env` matches your environment variable name

### Timeout errors

```
ProviderTimeoutError: Request timed out after 30000ms
```

- Increase `timeout_ms` in your config
- Check network connectivity to the provider
- For local models, ensure the server is running

### Rate limit errors

```
ProviderRateLimitError: Rate limit exceeded, retry after 60s
```

- Wait for the specified retry period
- Consider using a different model or provider
- Upgrade your API plan for higher limits

### Connection refused (Local)

```
ProviderConnectionError: Connection refused to localhost:11434
```

- Start your local model server (e.g., `ollama serve`)
- Verify the endpoint URL and port
- Check firewall settings

## See also

- [Getting Started](getting-started.md) – First-time setup
- [Data Models](data-models.md) – `ProviderConfig` type definition
- [Architecture](architecture.md) – Provider abstraction internals
