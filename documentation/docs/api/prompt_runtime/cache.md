# Cache and CacheConfig

The caching system for PromptDbg, providing both in-memory and persistent caching of IR parse results and LLM responses to improve development iteration speed.

## Cache

The main cache struct managing both IR and response caches.

### Definition

```rust
pub struct Cache {
    pub config: CacheConfig,
    ir_cache: HashMap<ContentHash, CachedIR>,
    response_cache: HashMap<ContentHash, CachedResponse>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `config` | [`CacheConfig`](#cacheconfig) | Cache configuration (sizes, TTL, storage) |

!!! note "Internal State"
    The `ir_cache` and `response_cache` fields are internal implementation details.
    Access cached data through the provided methods.

### Constructor Methods

#### `memory_only`

Create a memory-only cache (no persistence to disk).

```rust
impl Cache {
    pub fn memory_only() -> Self;
}
```

**Example:**

```rust
use prompt_runtime::Cache;

let cache = Cache::memory_only();
// Cache data lives only for the process lifetime
```

---

#### `persistent`

Create a cache that persists to a directory on disk.

```rust
impl Cache {
    pub fn persistent(dir: impl AsRef<Path>) -> Result<Self, std::io::Error>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `dir` | `impl AsRef<Path>` | Directory to store cache files |

**Returns:** `Result<Self, std::io::Error>` -- The cache, or an IO error if the directory cannot be created/accessed.

**Example:**

```rust
use prompt_runtime::Cache;

let cache = Cache::persistent(".promptdbg/cache")?;
// Cache data survives process restarts
```

### Methods

#### `get_ir`

Retrieve a cached IR by content hash.

```rust
impl Cache {
    pub fn get_ir(&self, hash: &ContentHash) -> Option<&PromptIR>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `hash` | `&ContentHash` | Hash of the prompt content |

**Returns:** `Option<&PromptIR>` -- The cached IR, or `None` if not found or expired.

---

#### `cache_ir`

Store an IR in the cache.

```rust
impl Cache {
    pub fn cache_ir(&mut self, hash: ContentHash, ir: PromptIR);
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `hash` | `ContentHash` | Hash of the prompt content |
| `ir` | `PromptIR` | The IR to cache |

---

#### `get_response`

Retrieve a cached LLM response.

```rust
impl Cache {
    pub fn get_response(&self, hash: &ContentHash) -> Option<&str>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `hash` | `&ContentHash` | Hash of the rendered prompt sent to the LLM |

**Returns:** `Option<&str>` -- The cached response text, or `None` if not found or expired.

---

#### `cache_response`

Store an LLM response in the cache.

```rust
impl Cache {
    pub fn cache_response(&mut self, hash: ContentHash, response: String);
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `hash` | `ContentHash` | Hash of the rendered prompt |
| `response` | `String` | The LLM response to cache |

---

#### `clear`

Clear all cached entries (both IR and responses).

```rust
impl Cache {
    pub fn clear(&mut self);
}
```

**Example:**

```rust
cache.clear();
println!("Cache cleared");
```

---

#### `stats`

Get cache statistics.

```rust
impl Cache {
    pub fn stats(&self) -> CacheStats;
}
```

**Returns:** `CacheStats` with `ir_entries`, `response_entries`, `total_size_bytes`.

**Example:**

```rust
let stats = cache.stats();
println!("IR entries: {}", stats.ir_entries);
println!("Response entries: {}", stats.response_entries);
println!("Total size: {} bytes", stats.total_size_bytes);
```

### Full Usage Example

```rust
use prompt_runtime::{Cache, CacheConfig};
use prompt_ir::PromptIR;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

// Create a persistent cache with custom config
let mut cache = Cache::persistent(".promptdbg/cache")?;

// Compute content hash
let content = std::fs::read_to_string("system.prompt")?;
let hash = compute_content_hash(&content);

// Check cache before expensive operation
if let Some(ir) = cache.get_ir(&hash) {
    println!("Cache hit! Using cached IR with {} nodes", ir.nodes.len());
} else {
    // Generate IR (expensive operation)
    let ir = analysis_client.generate_ir("file:///system.prompt", &content).await?;
    println!("Cache miss. Generated IR with {} nodes", ir.nodes.len());
    cache.cache_ir(hash, ir);
}

// Response caching for LLM calls
let rendered_hash = compute_content_hash(&rendered_prompt);
if let Some(response) = cache.get_response(&rendered_hash) {
    println!("Using cached LLM response");
} else {
    let response = provider_client.complete(&rendered_prompt).await?;
    cache.cache_response(rendered_hash, response.clone());
}
```

---

## CacheConfig

Configuration for cache behavior.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub max_ir_entries: usize,
    pub max_response_entries: usize,
    pub ttl_seconds: u64,
    pub cache_dir: Option<String>,
}
```

### Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `max_ir_entries` | `usize` | `100` | Maximum number of cached IR entries |
| `max_response_entries` | `usize` | `50` | Maximum number of cached LLM responses |
| `ttl_seconds` | `u64` | `3600` | Time-to-live for cache entries (seconds) |
| `cache_dir` | `Option<String>` | `None` | Directory for persistent cache (`None` = memory only) |

### Example

```rust
use prompt_runtime::CacheConfig;

let config = CacheConfig {
    max_ir_entries: 200,
    max_response_entries: 100,
    ttl_seconds: 7200, // 2 hours
    cache_dir: Some(".promptdbg/cache".to_string()),
};
```

### Default Configuration

```rust
impl Default for CacheConfig {
    fn default() -> Self {
        CacheConfig {
            max_ir_entries: 100,
            max_response_entries: 50,
            ttl_seconds: 3600,
            cache_dir: None,
        }
    }
}
```

---

## ContentHash

A content-based hash used as cache keys. This is a type alias for efficient content addressing.

```rust
pub type ContentHash = u64;
```

### Computing a Content Hash

```rust
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn compute_content_hash(content: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}
```

## Cache Eviction

When the cache reaches its maximum size, entries are evicted using an LRU (Least Recently Used) strategy:

1. The oldest-accessed entry is removed first
2. Expired entries (past TTL) are removed on access
3. Manual `clear()` removes all entries

!!! tip "Development Workflow"
    Caching is particularly valuable during development:

    - **IR cache** avoids re-analyzing unchanged prompts (saves LLM calls)
    - **Response cache** avoids duplicate LLM calls during debugging iterations
    - Use `cache.clear()` when you want fresh analysis results

!!! warning "Cache Invalidation"
    The cache uses content hashing, so any change to the prompt content
    produces a different hash and bypasses the cache automatically.
    However, changes to the provider configuration (model, temperature)
    are NOT included in the hash -- clear the response cache when changing models.

## Related Types

- [`execute()`](execute.md) -- Execution function that benefits from caching
- [`PromptIR`](../prompt_ir/prompt-ir.md) -- Cached IR type
- [`MetricsCollector`](telemetry.md) -- Tracks cache hit/miss statistics
- [`CacheConfig`](#cacheconfig) -- Cache configuration
