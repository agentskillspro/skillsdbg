# CacheConfig

The `CacheConfig` controls the behavior of PromptDbg's caching layer, which stores parsed IR results and LLM responses to reduce latency and API costs. The cache supports both in-memory and optional on-disk persistence.

## Rust Type Definitions

```rust
/// Configuration for the caching layer.
pub struct CacheConfig {
    /// Maximum number of PromptIR entries to cache
    max_ir_entries: usize,
    /// Maximum number of LLM response entries to cache
    max_response_entries: usize,
    /// Time-to-live for IR cache entries in seconds
    ir_ttl_secs: u64,
    /// Time-to-live for response cache entries in seconds
    response_ttl_secs: u64,
    /// Optional path for on-disk cache persistence
    persist_path: Option<String>,
}
```

## Field Descriptions

| Field | Type | Required | Default | Description |
|-------|------|----------|---------|-------------|
| `max_ir_entries` | `usize` | Yes | `128` | Maximum cached IR entries |
| `max_response_entries` | `usize` | Yes | `64` | Maximum cached LLM responses |
| `ir_ttl_secs` | `u64` | Yes | `3600` | IR entry TTL (seconds) |
| `response_ttl_secs` | `u64` | Yes | `1800` | Response entry TTL (seconds) |
| `persist_path` | `Option<String>` | No | `None` | On-disk persistence path |

## Default Values

```rust
impl Default for CacheConfig {
    fn default() -> Self {
        CacheConfig {
            max_ir_entries: 128,
            max_response_entries: 64,
            ir_ttl_secs: 3600,       // 1 hour
            response_ttl_secs: 1800,  // 30 minutes
            persist_path: None,
        }
    }
}
```

| Field | Default | Human-Readable |
|-------|---------|----------------|
| `max_ir_entries` | `128` | 128 entries |
| `max_response_entries` | `64` | 64 entries |
| `ir_ttl_secs` | `3600` | 1 hour |
| `response_ttl_secs` | `1800` | 30 minutes |
| `persist_path` | `None` | In-memory only |

## Cache Architecture

```
+------------------+       +-----------------+
|  Prompt File     | ----> |  IR Cache       |
|  (hash key)      |       |  (LRU + TTL)    |
+------------------+       +-----------------+
                                   |
                                   v
+------------------+       +-----------------+
|  IR + Input      | ----> |  Response Cache |
|  (hash key)      |       |  (LRU + TTL)    |
+------------------+       +-----------------+
                                   |
                           +-----------------+
                           |  Disk Persist   |
                           |  (optional)     |
                           +-----------------+
```

### Eviction Strategy

The cache uses a combined **LRU + TTL** eviction strategy:

1. **TTL expiration** -- Entries older than their respective TTL are automatically removed
2. **LRU eviction** -- When the cache is full, the least recently used entry is evicted
3. **Manual invalidation** -- File changes trigger immediate invalidation of the affected IR entry

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "CacheConfig",
  "type": "object",
  "required": ["max_ir_entries", "max_response_entries", "ir_ttl_secs", "response_ttl_secs"],
  "properties": {
    "max_ir_entries": {
      "type": "integer",
      "minimum": 1,
      "default": 128
    },
    "max_response_entries": {
      "type": "integer",
      "minimum": 1,
      "default": 64
    },
    "ir_ttl_secs": {
      "type": "integer",
      "minimum": 60,
      "default": 3600
    },
    "response_ttl_secs": {
      "type": "integer",
      "minimum": 60,
      "default": 1800
    },
    "persist_path": {
      "type": "string"
    }
  }
}
```

## Configuration Examples

=== "TOML (Default)"

    ```toml
    [cache]
    max_ir_entries = 128
    max_response_entries = 64
    ir_ttl_secs = 3600
    response_ttl_secs = 1800
    ```

=== "TOML (With Persistence)"

    ```toml
    [cache]
    max_ir_entries = 256
    max_response_entries = 128
    ir_ttl_secs = 7200
    response_ttl_secs = 3600
    persist_path = "/home/user/.cache/promptdbg/cache.db"
    ```

=== "TOML (Minimal / Fast Expiry)"

    ```toml
    [cache]
    max_ir_entries = 32
    max_response_entries = 16
    ir_ttl_secs = 300
    response_ttl_secs = 120
    ```

=== "TOML (Large / CI Pipeline)"

    ```toml
    [cache]
    max_ir_entries = 1024
    max_response_entries = 512
    ir_ttl_secs = 86400
    response_ttl_secs = 43200
    persist_path = "/tmp/promptdbg-ci-cache.db"
    ```

=== "JSON"

    ```json
    {
      "max_ir_entries": 128,
      "max_response_entries": 64,
      "ir_ttl_secs": 3600,
      "response_ttl_secs": 1800,
      "persist_path": null
    }
    ```

=== "JSON (With Persistence)"

    ```json
    {
      "max_ir_entries": 256,
      "max_response_entries": 128,
      "ir_ttl_secs": 7200,
      "response_ttl_secs": 3600,
      "persist_path": "/home/user/.cache/promptdbg/cache.db"
    }
    ```

## Complete Project Configuration

A `.promptdbg.toml` file with cache settings alongside other configuration:

```toml
[provider]
provider = "openai"
model = "gpt-4-turbo"
api_key_env = "OPENAI_API_KEY"
timeout_ms = 30000

[analysis]
provider = "anthropic"
model = "claude-3-opus-20240229"
api_key_env = "ANTHROPIC_API_KEY"
temperature = 0.1
timeout_ms = 60000

[cache]
max_ir_entries = 256
max_response_entries = 128
ir_ttl_secs = 7200
response_ttl_secs = 3600
persist_path = ".promptdbg/cache.db"
```

## Tuning Guidelines

| Scenario | `max_ir_entries` | `max_response_entries` | `ir_ttl_secs` | `response_ttl_secs` |
|----------|-----------------|----------------------|---------------|---------------------|
| Small project (< 20 files) | 32 | 16 | 3600 | 1800 |
| Medium project (20-100 files) | 128 | 64 | 3600 | 1800 |
| Large project (100+ files) | 512 | 256 | 7200 | 3600 |
| CI/CD pipeline | 1024 | 512 | 86400 | 43200 |
| Development (fast iteration) | 64 | 32 | 300 | 120 |

## Usage Notes

!!! tip "Persistence Path"
    When `persist_path` is set, the cache is written to disk on shutdown and loaded on startup. Use relative paths for project-local caches or absolute paths for shared caches.

    Common locations:

    - Project-local: `.promptdbg/cache.db`
    - User-level: `~/.cache/promptdbg/cache.db`
    - CI temporary: `/tmp/promptdbg-ci-cache.db`

!!! warning "Cache Invalidation"
    IR cache entries are automatically invalidated when the source file changes (detected via file watcher or mtime check). Response cache entries are NOT automatically invalidated when the IR changes -- they rely on TTL expiration.

!!! info "Memory Usage"
    Each cached IR entry consumes approximately 2-10 KB depending on prompt complexity. Response entries are typically 1-5 KB. With default settings, peak memory usage for the cache layer is approximately 1-3 MB.

### Cache Keys

- **IR Cache Key**: SHA-256 hash of the prompt file content
- **Response Cache Key**: SHA-256 hash of (IR content + input context + analysis config)

### Relationship to Other Models

- Caches [`PromptIR`](prompt-ir.md) instances keyed by prompt file hash
- Caches [`PromptTrace`](prompt-trace.md) instances as response entries
- Cache behavior is reported via [`TemplateMetrics`](telemetry.md) and [`ProviderMetrics`](telemetry.md)

### CLI Commands

```bash
# View cache statistics
promptdbg cache stats

# Clear all cache entries
promptdbg cache clear

# Clear only expired entries
promptdbg cache prune

# Set cache path via CLI flag
promptdbg analyze --cache-path ./my-cache.db prompt.prompt
```
