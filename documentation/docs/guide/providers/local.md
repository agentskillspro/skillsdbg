# Local Models

The `Local` provider connects PromptDbg to locally-running model servers, enabling offline development, private data handling, and zero-cost iteration. PromptDbg supports any local server that exposes an OpenAI-compatible chat completions endpoint.

## Overview

Local models are ideal for:

- **Offline development** -- No internet connection required
- **Privacy-sensitive work** -- Data never leaves your machine
- **Cost-free iteration** -- No API charges during prompt development
- **Rapid prototyping** -- Instant responses with smaller models

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "llama3"
endpoint = "http://localhost:11434/v1/chat/completions"
timeout_ms = 120000
```

!!! warning "No Auto-Detection"

    Local providers cannot be auto-detected from environment variables. You must always use explicit configuration or CLI flags.

## Ollama

[Ollama](https://ollama.ai) is the simplest way to run models locally. It handles model downloading, quantization, and serving with a single command.

### Setup

1. **Install Ollama:**

    === "macOS"

        ```bash
        brew install ollama
        ```

    === "Linux"

        ```bash
        curl -fsSL https://ollama.ai/install.sh | sh
        ```

    === "Windows"

        Download from [ollama.ai/download](https://ollama.ai/download)

2. **Start the server:**

    ```bash
    ollama serve
    ```

    !!! info "Default Port"

        Ollama serves on `localhost:11434` by default. The OpenAI-compatible endpoint is available at `http://localhost:11434/v1/chat/completions`.

3. **Pull a model:**

    ```bash
    ollama pull llama3
    ```

4. **Configure PromptDbg:**

    ```toml title="promptdbg.toml"
    [provider]
    kind = "Local"
    model = "llama3"
    endpoint = "http://localhost:11434/v1/chat/completions"
    timeout_ms = 120000
    ```

### Recommended Ollama Models

| Model | Size | Command | Best For |
|-------|------|---------|----------|
| Llama 3 8B | ~4.7 GB | `ollama pull llama3` | General use, fast responses |
| Llama 3 70B | ~40 GB | `ollama pull llama3:70b` | High quality, requires lots of RAM |
| Mistral 7B | ~4.1 GB | `ollama pull mistral` | Efficient, good instruction following |
| CodeLlama 13B | ~7.4 GB | `ollama pull codellama:13b` | Code-focused tasks |
| Phi-3 Mini | ~2.2 GB | `ollama pull phi3:mini` | Lightweight, fast iteration |

### CLI Usage

You can also configure the local provider entirely via CLI flags:

```bash
ollama serve &
ollama pull llama3
promptdbg run my_prompt.toml --provider local --model llama3
```

## LM Studio

[LM Studio](https://lmstudio.ai) provides a desktop application for running local models with a visual interface and built-in model browser.

### Setup

1. Download and install LM Studio from [lmstudio.ai](https://lmstudio.ai)
2. Open LM Studio and download a model from the built-in browser
3. Navigate to the **Local Server** tab
4. Click **Start Server** (defaults to port 1234)

### Configuration

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "loaded-model-name"
endpoint = "http://localhost:1234/v1/chat/completions"
timeout_ms = 120000
```

!!! note "Model Name"

    The `model` field for LM Studio can be any string -- LM Studio uses whichever model is currently loaded in the application, regardless of the model name sent in the request.

### LM Studio Tips

- Use the **GPU Offloading** slider to balance between speed and RAM usage
- Enable **Context Length** extension for long prompts
- The **Prompt Format** setting should match your model's expected format (ChatML, Llama, etc.)

## vLLM

[vLLM](https://vllm.ai) is a high-performance inference engine designed for production-grade local deployments. It supports tensor parallelism across multiple GPUs and continuous batching.

### Setup

```bash
pip install vllm

# Start the server with a model
python -m vllm.entrypoints.openai.api_server \
    --model meta-llama/Llama-3-8b-chat-hf \
    --port 8000
```

### Configuration

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "meta-llama/Llama-3-8b-chat-hf"
endpoint = "http://localhost:8000/v1/chat/completions"
timeout_ms = 60000
```

### Multi-GPU Setup

For larger models that require multiple GPUs:

```bash
python -m vllm.entrypoints.openai.api_server \
    --model meta-llama/Llama-3-70b-chat-hf \
    --tensor-parallel-size 4 \
    --port 8000
```

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "meta-llama/Llama-3-70b-chat-hf"
endpoint = "http://localhost:8000/v1/chat/completions"
timeout_ms = 60000
```

!!! tip "vLLM Performance"

    vLLM with tensor parallelism provides significantly faster inference than Ollama for large models. If you have multiple GPUs available, vLLM is the recommended choice for 70B+ parameter models.

## Timeout Recommendations

Local models have highly variable response times depending on hardware, model size, and quantization level. Use generous timeouts:

| Setup | Model Size | Recommended Timeout |
|-------|-----------|-------------------|
| CPU-only | 7B quantized | 120,000 ms |
| CPU-only | 13B quantized | 180,000 ms |
| Single GPU | 7B | 30,000 ms |
| Single GPU | 13B | 60,000 ms |
| Single GPU | 70B quantized | 120,000 ms |
| Multi-GPU | 70B | 60,000 ms |
| Apple Silicon | 7B | 45,000 ms |
| Apple Silicon | 13B | 90,000 ms |

!!! warning "CPU Inference"

    Running models on CPU is significantly slower than GPU inference. For 13B+ models on CPU, timeouts of 3+ minutes may be necessary. Consider using smaller quantized models (Q4_K_M or lower) for CPU-only setups.

## Hardware Requirements

| Model Size | Minimum RAM/VRAM | Recommended |
|-----------|-----------------|-------------|
| 3B (Phi-3 Mini) | 4 GB | 8 GB |
| 7B (Llama 3, Mistral) | 8 GB | 16 GB |
| 13B (CodeLlama) | 16 GB | 24 GB |
| 70B (Llama 3 70B) | 48 GB | 80 GB |

!!! info "Quantization"

    Quantized models (Q4, Q5, Q8) significantly reduce memory requirements at a modest quality cost. Ollama uses Q4 quantization by default, making 7B models runnable on machines with 8 GB RAM.

## Using Local Models for Analysis

Local models can serve as the analysis provider for offline IR generation and linting, though quality may be lower than cloud providers:

```toml title="promptdbg.toml"
[provider]
kind = "Local"
model = "llama3"
endpoint = "http://localhost:11434/v1/chat/completions"
timeout_ms = 120000

[analysis]
kind = "Local"
model = "llama3:70b"
endpoint = "http://localhost:11434/v1/chat/completions"
timeout_ms = 180000
```

!!! tip "Analysis Quality"

    For best analysis results with local models, use the largest model your hardware can support. The 70B parameter class models provide substantially better analysis quality than 7B models.

## Troubleshooting

### Connection Refused

If PromptDbg reports a connection error:

1. Verify the server is running: `curl http://localhost:11434/v1/models`
2. Check the port matches your configuration
3. Ensure no firewall is blocking localhost connections

### Out of Memory

If the model fails to load:

1. Try a smaller model or more aggressive quantization
2. Close other GPU-intensive applications
3. For Ollama, check available memory: `ollama ps`

### Slow Responses

If responses are timing out:

1. Increase `timeout_ms` in your configuration
2. Use a smaller model for faster iteration
3. Ensure GPU acceleration is active (not falling back to CPU)
4. For Ollama, verify GPU usage: `ollama ps` shows VRAM allocation
