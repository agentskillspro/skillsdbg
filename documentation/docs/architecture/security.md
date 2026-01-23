# Security Model

PromptDbg is designed with a privacy-first security model. This page documents how API keys are handled, how content privacy is maintained, telemetry boundaries, and network security enforcement.

## Security Principles

| Principle | Implementation |
|-----------|---------------|
| **Credentials never stored** | API keys are read from environment variables at runtime and never written to disk |
| **Content never cached as plaintext** | The IR cache stores content hashes, not raw prompt text |
| **Telemetry is local-only** | All metrics and traces stay on the user's machine |
| **No prompt storage** | Expanded prompts exist only in memory during execution |
| **HTTPS enforced** | All external communication uses TLS; HTTP endpoints are rejected |
| **Minimal permissions** | The server process requires no elevated privileges |

## API Key Handling

### Key Retrieval

API keys are retrieved exclusively from environment variables. PromptDbg never reads keys from configuration files, command-line arguments, or interactive prompts.

```mermaid
graph TD
    A["Provider call requested"] --> B["Read api_key_env from config"]
    B --> C{"Env var set?"}
    C -->|Yes| D["Read key from environment"]
    C -->|No| E["Raise ProviderAuthError"]
    D --> F["Attach to HTTPS request<br/>(Authorization header)"]
    F --> G["Provider call completes"]
    G --> H["Key reference dropped<br/>(not stored in trace)"]
    E --> I["Surface hint to user:<br/>'Set OPENAI_API_KEY in env'"]
```

### Configuration Pattern

The configuration file stores only the **name** of the environment variable, never the key itself:

```toml
# promptdbg.toml -- SAFE: contains only env var name
[provider.openai]
api_key_env = "OPENAI_API_KEY"   # Name of the env var
api_base = "https://api.openai.com/v1"
model = "gpt-4"

[provider.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
api_base = "https://api.anthropic.com/v1"
model = "claude-sonnet-4-20250514"
```

!!! danger "Never Store Keys in Config"
    PromptDbg will refuse to start if it detects a field named `api_key` (as opposed to `api_key_env`) in the configuration file. This prevents accidental key exposure through version control.

### Key Lifecycle

```mermaid
sequenceDiagram
    participant Config as prompt_config
    participant RT as prompt_runtime
    participant Provider as LLM Provider
    participant Trace as Trace Store

    Config->>RT: provider.api_key_env = "OPENAI_API_KEY"
    RT->>RT: std::env::var("OPENAI_API_KEY")
    Note over RT: Key held in memory (String)
    RT->>Provider: Authorization: Bearer sk-...
    Provider-->>RT: Response
    RT->>Trace: Store trace (NO key included)
    Note over RT: Key dropped (scope ends)
    Note over Trace: Trace contains: provider name,<br/>model, latency, tokens.<br/>Never contains the key.
```

### Key Security Guarantees

| Guarantee | Mechanism |
|-----------|-----------|
| Keys never in config files | Validated at config load time |
| Keys never in traces | Trace serialization excludes auth headers |
| Keys never in logs | `tracing` fields are filtered; auth headers are redacted |
| Keys never in cache | Cache stores content hashes only |
| Keys never in error messages | `ProviderAuthError.hint` says "check your env var", never echoes the key |

## Content Hash Privacy

The IR cache uses content-addressed hashing to avoid storing raw prompt content on disk.

### How It Works

```mermaid
graph LR
    A["Prompt source text"] --> B["SHA-256 hash"]
    B --> C["Cache key<br/>(32 bytes)"]
    A --> D["IR tree<br/>(in-memory only)"]
    C --> E["Disk cache index<br/>(hash -> metadata)"]

    style A fill:#e74c3c,color:#fff
    style D fill:#f39c12,color:#fff
    style E fill:#2ecc71,color:#fff
```

| Storage Location | Contains | Does NOT Contain |
|-----------------|----------|-----------------|
| Memory (runtime) | Full IR tree, expanded prompt text | N/A (ephemeral) |
| Disk cache index | Content hashes, timestamps, sizes | Raw prompt text |
| Disk cache entries | Serialized IR nodes (structural) | Original source text, variable values |

### Hash Properties

- **One-way**: The SHA-256 hash cannot be reversed to recover the original prompt.
- **Deterministic**: Same input always produces the same hash.
- **Collision-resistant**: No practical risk of two different prompts sharing a hash.
- **Fixed-size**: Always 32 bytes, regardless of prompt length.

!!! info "Why Hash?"
    Content hashing serves two purposes: (1) efficient cache lookup without string comparison, and (2) privacy -- the disk cache never contains human-readable prompt content that could be exposed if the cache directory is accessed.

### Disk Cache Contents

When disk persistence is enabled, the cache directory contains:

```
.promptdbg/cache/
  index.json          # hash -> { timestamp, ttl, size }
  entries/
    a3f2b1c4...json   # Serialized IR structure (no source text)
    7e9d0f8a...json
```

An entry file contains structural information only:

```json
{
  "node_kind": "ProviderCall",
  "children": [
    { "node_kind": "Text", "token_estimate": 42 },
    { "node_kind": "Variable", "name": "persona" }
  ],
  "span": { "start": [7, 0], "end": [15, 0] }
}
```

Note: Variable **names** are stored (for symbol navigation), but variable **values** are never persisted.

## Local-Only Telemetry

PromptDbg collects operational metrics for performance monitoring, but all telemetry data stays on the user's machine.

### What Is Collected

| Metric | Purpose | Storage |
|--------|---------|---------|
| SLM parse latency | Performance monitoring | In-memory ring buffer |
| Cache hit/miss ratio | Cache tuning | In-memory counter |
| Provider call latency | Debugging slow calls | Trace entries (local) |
| Token counts | Cost awareness | Trace entries (local) |
| Error counts by type | Health monitoring | In-memory counter |

### What Is NOT Collected

| Data | Reason |
|------|--------|
| Prompt content | Privacy -- prompts may contain sensitive instructions |
| Variable values | Privacy -- variables may contain PII or secrets |
| Provider responses | Privacy -- responses may contain generated sensitive content |
| API keys | Security -- keys must never leave the runtime context |
| File paths (absolute) | Privacy -- paths may reveal system structure |
| User identity | Unnecessary -- PromptDbg has no user accounts |

### Telemetry Architecture

```mermaid
graph TD
    subgraph Process["PromptDbg Process"]
        METRICS["Metrics Collector<br/>(in-memory)"]
        RING["Ring Buffer<br/>(last 1000 events)"]
        TRACE["Trace Store<br/>(session-scoped)"]
    end

    subgraph Local["Local Machine Only"]
        STDERR["stderr<br/>(if --verbose)"]
        FILE["Log file<br/>(if configured)"]
    end

    METRICS --> RING
    METRICS --> STDERR
    METRICS --> FILE
    TRACE --> FILE

    subgraph Forbidden["NEVER"]
        REMOTE["Remote server"]
        CLOUD["Cloud analytics"]
        THIRD["Third-party service"]
    end

    METRICS -.->|"BLOCKED"| REMOTE
    METRICS -.->|"BLOCKED"| CLOUD
    METRICS -.->|"BLOCKED"| THIRD

    style Forbidden fill:#e74c3c,color:#fff
    style Process fill:#2ecc71,color:#fff
    style Local fill:#3498db,color:#fff
```

!!! note "No Phone Home"
    PromptDbg never contacts any Anthropic, Microsoft, or third-party analytics service. There is no update checker, no crash reporter, and no usage beacon. The only network traffic is to the user-configured LLM providers and SLM service.

## No Prompt Storage

Expanded prompt text (the final text sent to providers) exists only transiently in memory:

| Lifecycle Phase | Prompt Text State |
|----------------|-------------------|
| Template expansion | In memory (String) |
| Provider call | In HTTP request body (TLS-encrypted in transit) |
| After call completes | Dropped (memory freed) |
| In trace | NOT stored -- only token counts and latency |
| On disk | NEVER written |

### Memory Safety

Rust's ownership model ensures prompt text is dropped when it goes out of scope:

```rust
async fn execute_node(&self, node: &IrNode, ctx: &mut ExecContext) -> Result<NodeResult> {
    // Prompt text is allocated here
    let expanded = self.template.expand(node, &ctx.variables)?;

    // Sent to provider (encrypted in transit)
    let response = self.client.call(&expanded).await?;

    // Only metrics are preserved
    let result = NodeResult {
        tokens: response.usage.total_tokens,
        latency: elapsed,
        // expanded text is NOT stored in the result
    };

    Ok(result)
    // `expanded` is dropped here -- memory freed
}
```

## HTTPS Enforcement

All external network communication is restricted to HTTPS:

### Enforcement Rules

| Rule | Implementation |
|------|---------------|
| Provider URLs must use `https://` | Validated at config load time |
| SLM URLs must use `https://` (or `localhost`) | Validated at config load time |
| HTTP URLs are rejected | Config validation error with quickfix |
| TLS certificate verification | Default `reqwest` behavior (system CA store) |
| Minimum TLS version | TLS 1.2 (enforced by `reqwest`) |

### Localhost Exception

For local development with a self-hosted SLM, `http://localhost` and `http://127.0.0.1` are allowed:

```toml
[slm]
# Allowed: localhost exception for local SLM
url = "http://localhost:8080/parse"

[provider.openai]
# Required: HTTPS for remote providers
api_base = "https://api.openai.com/v1"

# REJECTED: HTTP for remote providers
# api_base = "http://api.openai.com/v1"  # ERROR: ConfigInvalidValue
```

!!! warning "Self-Signed Certificates"
    If you need to use a self-signed certificate (e.g., for an internal SLM service), set the `PROMPTDBG_CA_CERT` environment variable to the path of your CA certificate file. PromptDbg will add it to the trust store for that session.

### Network Diagram

```mermaid
graph LR
    subgraph Local["Local Machine"]
        PD["PromptDbg"]
        SLM_LOCAL["Local SLM<br/>(optional)"]
    end

    subgraph Remote["Remote Services"]
        OPENAI["OpenAI API<br/>(HTTPS)"]
        ANTHROPIC["Anthropic API<br/>(HTTPS)"]
        AZURE["Azure OpenAI<br/>(HTTPS)"]
        SLM_REMOTE["Remote SLM<br/>(HTTPS)"]
    end

    PD -->|"HTTP (localhost only)"| SLM_LOCAL
    PD -->|"HTTPS (TLS 1.2+)"| OPENAI
    PD -->|"HTTPS (TLS 1.2+)"| ANTHROPIC
    PD -->|"HTTPS (TLS 1.2+)"| AZURE
    PD -->|"HTTPS (TLS 1.2+)"| SLM_REMOTE
```

## Security Checklist

For users deploying PromptDbg in a team environment:

- [ ] API keys are stored in environment variables, not in config files
- [ ] The `promptdbg.toml` file is safe to commit to version control (contains no secrets)
- [ ] Disk cache directory (`.promptdbg/cache/`) is added to `.gitignore`
- [ ] Log files (if configured) are excluded from version control
- [ ] Provider URLs use HTTPS (except localhost SLM)
- [ ] The `PROMPTDBG_CA_CERT` variable is set only when necessary
- [ ] No prompt content is included in CI/CD logs or artifacts

!!! tip "Audit Command"
    Run `promptdbg config audit` to verify your workspace meets all security requirements. The command checks for exposed keys, HTTP URLs, and cache directory permissions.
