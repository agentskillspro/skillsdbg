# Cache Configuration

PromptDbg's caching behavior is controlled through the `CacheConfig` structure, which can be set in your `promptdbg.toml` configuration file. This page covers all available options and guidance for tuning them to your workflow.

## CacheConfig Fields

The complete configuration structure:

```rust
pub struct CacheConfig {
    pub max_ir_entries: usize,       // Maximum IR cache entries (default: 1000)
    pub max_response_entries: usize, // Maximum response cache entries (default: 500)
    pub ir_ttl_secs: u64,            // IR cache TTL in seconds (default: 3600)
    pub response_ttl_secs: u64,      // Response cache TTL in seconds (default: 300)
    pub persist_path: Option<String>, // Disk persistence path (default: None)
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `max_ir_entries` | `usize` | 1000 | Maximum number of IR entries before LRU eviction begins |
| `max_response_entries` | `usize` | 500 | Maximum number of response entries before LRU eviction begins |
| `ir_ttl_secs` | `u64` | 3600 (1 hour) | How long IR cache entries remain valid |
| `response_ttl_secs` | `u64` | 300 (5 minutes) | How long response cache entries remain valid |
| `persist_path` | `Option<String>` | `None` | Path to store cache on disk; `None` means in-memory only |

## TOML Configuration

Add a `[cache]` section to your `promptdbg.toml`:

```toml
[cache]
max_ir_entries = 1000
max_response_entries = 500
ir_ttl_secs = 3600
response_ttl_secs = 300
persist_path = "~/.promptdbg/cache"
```

### Minimal Configuration

If you are happy with the defaults, you can omit the entire section or specify only the fields you want to override:

```toml
[cache]
persist_path = "~/.promptdbg/cache"
```

All unspecified fields use their default values.

### Per-Project Configuration

Place a `promptdbg.toml` in your project root to set project-specific cache settings:

```
my-project/
  promptdbg.toml       # Project-specific configuration
  prompts/
    greeting.prompt.rtpl
```

Project configuration overrides user-level configuration (`~/.config/promptdbg/config.toml`).

## Tuning TTLs

### When to Increase IR TTL

Increase `ir_ttl_secs` when:

- Your templates change infrequently.
- You want maximum cache hit rates.
- You are working on a stable codebase.

```toml
[cache]
ir_ttl_secs = 86400  # 24 hours
```

### When to Decrease IR TTL

Decrease `ir_ttl_secs` when:

- You are actively iterating on templates.
- You want to ensure the latest analysis model improvements are reflected quickly.
- You are debugging a specific issue and want fresh analysis.

```toml
[cache]
ir_ttl_secs = 600  # 10 minutes
```

### When to Increase Response TTL

Increase `response_ttl_secs` when:

- Your analysis provider is slow or rate-limited.
- You want consistent results across multiple quick edits.
- Network connectivity is unreliable.

```toml
[cache]
response_ttl_secs = 1800  # 30 minutes
```

### When to Decrease Response TTL

Decrease `response_ttl_secs` when:

- You want the freshest possible lint results.
- Your analysis model is being frequently updated.
- You are validating fix suggestions and want to confirm they are current.

```toml
[cache]
response_ttl_secs = 60  # 1 minute
```

!!! warning "Very Short TTLs"
    Setting TTLs below 60 seconds effectively disables caching for most workflows, as entries will expire before they can be reused. This increases provider load and may trigger rate limits.

## Tuning Max Entries

### Memory Considerations

Each cache entry consumes memory. Typical sizes:

| Entry Type | Average Size | 1000 Entries |
|-----------|--------------|--------------|
| IR entry | 5-50 KB | 5-50 MB |
| Response entry | 1-10 KB | 0.5-5 MB |

For most workflows, the default limits (1000 IR + 500 response) consume under 100 MB of memory.

### Large Codebases

If you work with hundreds of template files, increase the IR cache:

```toml
[cache]
max_ir_entries = 5000
```

### Memory-Constrained Environments

If memory is limited, reduce both caches:

```toml
[cache]
max_ir_entries = 100
max_response_entries = 50
```

!!! tip "Monitor Eviction Rate"
    Use `promptdbg cache stats` to check if evictions are happening frequently. A high eviction rate means your cache is too small for your working set, and you would benefit from increasing max entries.

## Disk Persistence

### Enabling Persistence

Set `persist_path` to a directory where cache files will be stored:

```toml
[cache]
persist_path = "~/.promptdbg/cache"
```

The directory is created automatically if it does not exist. Cache files are stored as:

```
~/.promptdbg/cache/
  ir/
    a1b2c3d4...json       # IR entries (keyed by SHA-256)
    e5f6a7b8...json
  response/
    c9d0e1f2...json       # Response entries (keyed by SHA-256)
```

### Persistence Behavior

| Event | Behavior |
|-------|----------|
| Entry created | Written to disk immediately |
| Entry accessed | Access timestamp updated in memory (not on disk) |
| Entry evicted (LRU) | Deleted from disk |
| Entry expired (TTL) | Deleted from disk on next access |
| Process startup | Disk entries loaded into memory (within TTL) |
| Process shutdown | No special action (entries already on disk) |

### Disabling Persistence

To use memory-only caching, either omit `persist_path` or set it explicitly:

```toml
[cache]
# persist_path not set -- memory only
```

### Shared Cache Across Projects

You can point multiple projects at the same cache directory. Because keys are content-addressed, there is no risk of collision:

```toml
# In project A's promptdbg.toml
[cache]
persist_path = "~/.promptdbg/shared-cache"

# In project B's promptdbg.toml
[cache]
persist_path = "~/.promptdbg/shared-cache"
```

!!! info "Cross-Project Deduplication"
    If projects A and B share template content, they will reuse each other's cached IR entries automatically. This is a natural benefit of content-addressed caching.

## Environment Variable Overrides

Cache settings can be overridden via environment variables (useful for CI):

```bash
export PROMPTDBG_CACHE_MAX_IR_ENTRIES=100
export PROMPTDBG_CACHE_MAX_RESPONSE_ENTRIES=50
export PROMPTDBG_CACHE_IR_TTL_SECS=300
export PROMPTDBG_CACHE_RESPONSE_TTL_SECS=60
export PROMPTDBG_CACHE_PERSIST_PATH="/tmp/promptdbg-cache"
```

Environment variables take precedence over TOML configuration.

## Disabling Caching Entirely

To disable all caching (useful for debugging the analysis pipeline itself):

```toml
[cache]
max_ir_entries = 0
max_response_entries = 0
```

Or via environment:

```bash
export PROMPTDBG_CACHE_MAX_IR_ENTRIES=0
export PROMPTDBG_CACHE_MAX_RESPONSE_ENTRIES=0
```

Or via CLI flag:

```bash
promptdbg lint my-prompt.prompt.rtpl --no-cache
```

!!! warning "Performance Impact"
    Disabling caching means every operation triggers a fresh SLM call. This significantly increases latency and provider usage. Only disable caching for debugging purposes.

## Recommended Configurations

=== "Development (active editing)"

    ```toml
    [cache]
    max_ir_entries = 1000
    max_response_entries = 500
    ir_ttl_secs = 3600
    response_ttl_secs = 300
    persist_path = "~/.promptdbg/cache"
    ```

=== "CI/CD (fresh analysis)"

    ```toml
    [cache]
    max_ir_entries = 100
    max_response_entries = 50
    ir_ttl_secs = 300
    response_ttl_secs = 60
    ```

=== "Large codebase (many templates)"

    ```toml
    [cache]
    max_ir_entries = 5000
    max_response_entries = 2000
    ir_ttl_secs = 7200
    response_ttl_secs = 600
    persist_path = "~/.promptdbg/cache"
    ```

=== "Memory-constrained"

    ```toml
    [cache]
    max_ir_entries = 100
    max_response_entries = 50
    ir_ttl_secs = 1800
    response_ttl_secs = 300
    ```

## Next Steps

- [Content-Addressed Cache](content-addressed.md) -- How keys are computed and deduplication works
- [Response Replay](replay.md) -- Using cached responses for deterministic debugging
