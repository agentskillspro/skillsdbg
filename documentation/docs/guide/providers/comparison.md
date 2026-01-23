# Provider Comparison

This page provides a side-by-side comparison of all supported provider types to help you choose the right configuration for your workflow.

## Feature Comparison

| Feature | OpenAI | Anthropic | CustomHttp | Local |
|---------|--------|-----------|------------|-------|
| **Streaming** | Yes | Yes | Depends on endpoint | Yes |
| **Auto-Detection** | Yes | Yes | Together/Groq only | No |
| **Typical Latency** | Low-Medium | Medium | Varies | High (CPU) / Low (GPU) |
| **Cost** | Per-token | Per-token | Per-token | Free |
| **Max Context** | 128K tokens | 200K tokens | Varies | Varies |
| **Offline Support** | No | No | No | Yes |
| **Data Privacy** | Cloud-processed | Cloud-processed | Cloud-processed | Fully local |
| **Setup Complexity** | Minimal | Minimal | Low | Medium |
| **Quality (General)** | High | High | Varies by model | Varies by model |
| **Quality (Analysis)** | High | Very High | Medium-High | Medium |

## Latency Comparison

Typical time-to-first-token for common configurations:

| Provider | Model | Typical TTFT | Typical Total (500 tokens) |
|----------|-------|-------------|---------------------------|
| OpenAI | gpt-3.5-turbo | 200-500 ms | 2-4 s |
| OpenAI | gpt-4 | 500-2000 ms | 10-30 s |
| OpenAI | gpt-4o | 200-800 ms | 3-8 s |
| Anthropic | claude-3-5-haiku | 300-600 ms | 3-6 s |
| Anthropic | claude-sonnet-4 | 500-1500 ms | 5-15 s |
| Anthropic | claude-opus-4 | 1000-3000 ms | 15-45 s |
| Groq | llama3-70b | 50-200 ms | 1-3 s |
| Together | Llama 3 70B | 300-800 ms | 5-12 s |
| Local (GPU) | 7B model | 100-500 ms | 3-10 s |
| Local (CPU) | 7B model | 1000-5000 ms | 30-120 s |

!!! info "Latency Variability"

    These are representative ranges. Actual latency depends on prompt length, requested output length, server load, and network conditions. Local model latency depends heavily on hardware.

## Cost Comparison

Approximate costs per 1M tokens (input + output averaged):

| Provider | Model | Input (per 1M) | Output (per 1M) |
|----------|-------|----------------|-----------------|
| OpenAI | gpt-3.5-turbo | $0.50 | $1.50 |
| OpenAI | gpt-4 | $30.00 | $60.00 |
| OpenAI | gpt-4o | $2.50 | $10.00 |
| Anthropic | claude-3-5-haiku | $0.80 | $4.00 |
| Anthropic | claude-sonnet-4 | $3.00 | $15.00 |
| Anthropic | claude-opus-4 | $15.00 | $75.00 |
| Groq | llama3-70b | $0.59 | $0.79 |
| Together | Llama 3 70B | $0.90 | $0.90 |
| Local | Any | Free | Free |

!!! note "Pricing"

    Prices are approximate and subject to change. Check each provider's current pricing page for accurate rates.

## When to Use Each Provider

### OpenAI

**Best for:**

- Teams already using the OpenAI ecosystem
- Projects requiring GPT-4 level quality with moderate latency
- Azure enterprise deployments (via CustomHttp)
- Broad model selection from fast (3.5-turbo) to reasoning (o1)

**Configuration:**

```toml title="promptdbg.toml"
[provider]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000
```

---

### Anthropic

**Best for:**

- Long-context analysis (200K token window)
- High-quality prompt analysis and linting
- Tasks requiring strong instruction following
- Projects where analysis quality is paramount

**Configuration:**

```toml title="promptdbg.toml"
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 60000
```

---

### Custom HTTP (Groq)

**Best for:**

- Lowest possible latency
- Real-time debugging where response speed matters
- Cost-sensitive rapid iteration
- Open-source model evaluation

**Configuration:**

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "llama3-70b-8192"
endpoint = "https://api.groq.com/openai/v1/chat/completions"
api_key_env = "GROQ_API_KEY"
timeout_ms = 10000
```

---

### Custom HTTP (Together/OpenRouter)

**Best for:**

- Access to diverse open-source models
- Testing prompts across multiple model architectures
- Cost-effective access to large models
- Model comparison workflows

**Configuration:**

```toml title="promptdbg.toml"
[provider]
kind = "CustomHttp"
model = "meta-llama/Llama-3-70b-chat-hf"
endpoint = "https://api.together.xyz/v1/chat/completions"
api_key_env = "TOGETHER_API_KEY"
timeout_ms = 30000
```

---

### Local

**Best for:**

- Offline development (air-gapped environments)
- Privacy-sensitive projects (data stays on machine)
- Unlimited free iteration during prompt development
- CI/CD pipelines without API key management

**Configuration:**

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "llama3"
endpoint = "http://localhost:11434/v1/chat/completions"
timeout_ms = 120000
```

## Recommended Configurations

### Development Workflow

For rapid iteration during prompt development, prioritize speed and cost:

=== "Fast + Free (Local)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Local"
    model = "llama3"
    endpoint = "http://localhost:11434/v1/chat/completions"
    timeout_ms = 120000
    ```

=== "Fast + Cheap (Groq)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "CustomHttp"
    model = "llama3-70b-8192"
    endpoint = "https://api.groq.com/openai/v1/chat/completions"
    api_key_env = "GROQ_API_KEY"
    timeout_ms = 10000
    ```

=== "Fast + Good (GPT-4o)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "OpenAI"
    model = "gpt-4o"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 30000
    ```

### Production Validation

For final validation before deploying prompts to production, prioritize quality:

=== "Highest Quality"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Anthropic"
    model = "claude-opus-4-20250514"
    api_key_env = "ANTHROPIC_API_KEY"
    timeout_ms = 120000
    ```

=== "High Quality + Balanced"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "OpenAI"
    model = "gpt-4"
    api_key_env = "OPENAI_API_KEY"
    timeout_ms = 30000
    ```

=== "Enterprise (Azure)"

    ```toml title="promptdbg.toml"
    [provider]
    kind = "CustomHttp"
    model = "gpt4-production"
    endpoint = "https://my-resource.openai.azure.com/openai/deployments/gpt4-production/chat/completions?api-version=2024-02-01"
    api_key_env = "AZURE_OPENAI_API_KEY"
    timeout_ms = 30000

    [provider.headers]
    "api-key" = "${AZURE_OPENAI_API_KEY}"
    ```

### Cross-Model Analysis

Use one provider for execution and another for analysis to catch model-specific prompt issues:

```toml title="promptdbg.toml"
# Runtime: fast iteration with GPT-4o
[provider]
kind = "OpenAI"
model = "gpt-4o"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000

# Analysis: thorough analysis with Claude
[analysis]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"
timeout_ms = 60000
```

!!! tip "Why Cross-Model?"

    Using different models for execution and analysis helps identify prompts that are overfitted to a specific model's behavior. If your prompt works well with GPT-4o but Claude's analysis flags issues, the prompt may not be robust enough for production use.

## Decision Matrix

Use this matrix to quickly identify the right provider for your situation:

| Scenario | Recommended Provider | Model | Why |
|----------|---------------------|-------|-----|
| First-time setup | OpenAI | gpt-4o | Best balance, easy setup |
| Cost-sensitive dev | Local | llama3 | Free, offline |
| Fastest iteration | Groq (CustomHttp) | llama3-70b | Ultra-low latency |
| Best analysis | Anthropic | claude-sonnet-4 | Strong instruction following |
| Enterprise/Azure | CustomHttp | Deployment name | Compliance, private network |
| Air-gapped env | Local | Any | No internet required |
| Multi-model testing | OpenRouter (CustomHttp) | Various | Unified API, many models |
| Production validation | Anthropic or OpenAI | opus-4 or gpt-4 | Highest quality |
