# Content-Addressed Cache

PromptDbg's cache uses a content-addressed scheme where the cache key is derived from the content itself -- specifically, a SHA-256 hash of the input. This approach provides automatic deduplication, deterministic lookups, and cross-file cache sharing.

## How Keys Are Computed

### IR Cache Keys

For the IR cache, the key is the SHA-256 hash of the raw template source text:

```rust
use sha2::{Sha256, Digest};

fn ir_cache_key(source: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(source.as_bytes());
    format!("{:x}", hasher.finalize())
}
```

This means:

- Two files with identical content share the same cache entry.
- Whitespace changes (even a trailing newline) produce a different hash.
- File path is **not** part of the key -- only content matters.

### Response Cache Keys

For the response cache, the key incorporates the full request context:

```rust
fn response_cache_key(ir_hash: &str, method: &str, params: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(ir_hash.as_bytes());
    hasher.update(method.as_bytes());
    hasher.update(params.as_bytes());
    format!("{:x}", hasher.finalize())
}
```

The response key includes:

| Component | Purpose |
|-----------|---------|
| `ir_hash` | The SHA-256 of the IR (links response to specific template version) |
| `method` | The analysis method called (e.g., `"lint"`, `"suggest_fixes"`) |
| `params` | Serialized parameters (e.g., diagnostic code, node ID) |

!!! info "Why Include Method and Params?"
    Different analysis methods on the same IR produce different results. Including the method and parameters in the key ensures that `lint` results are not confused with `suggest_fixes` results for the same template.

## Cross-File Deduplication

Because keys are content-based (not path-based), PromptDbg automatically deduplicates identical content across files:

```
prompts/
  greeting-v1.prompt.rtpl    # Content hash: a1b2c3...
  greeting-v2.prompt.rtpl    # Content hash: d4e5f6...
  greeting-copy.prompt.rtpl  # Content hash: a1b2c3... (same as v1!)
```

In this example:

- `greeting-v1.prompt.rtpl` and `greeting-copy.prompt.rtpl` share the same cache entry.
- Analyzing either file benefits from the other's cached result.
- Only two IR generation calls are needed instead of three.

!!! tip "Template Libraries"
    Cross-file deduplication is especially valuable when you have shared template snippets or include files. If multiple templates render to the same effective content, they all benefit from a single cached analysis.

## SHA-256 Properties

SHA-256 provides the properties needed for a content-addressed cache:

| Property | Benefit |
|----------|---------|
| Deterministic | Same input always produces the same hash |
| Collision-resistant | Practically impossible for two different inputs to produce the same hash |
| Fast | Hashing is much faster than the analysis it guards |
| Fixed-size | All keys are exactly 64 hex characters, regardless of input size |

### Hash Examples

```
Input: "Hello, {{ user.name }}!"
Hash:  7d1a54127b222502f5b79b5fb0803061152a44f92b37e23c6527baf665d4da9a

Input: "Hello, {{ user.name }}!\n"  (with trailing newline)
Hash:  3e23e8160039594a33894f6564e1b1348bbd7a0088d42c4acb73eeaed59c009d
```

!!! warning "Whitespace Sensitivity"
    The hash is computed on the raw byte content of the file. This means that trailing whitespace, different line endings (LF vs CRLF), and BOM markers all affect the hash. PromptDbg normalizes line endings to LF before hashing to avoid platform-specific cache misses.

## LRU Eviction

When the cache reaches its maximum entry count, the **Least Recently Used** (LRU) entry is evicted to make room for new entries.

### How LRU Works

```mermaid
graph LR
    A[Most Recently Used] --> B[...] --> C[...] --> D[Least Recently Used]
    style D fill:#f9f,stroke:#333
```

1. Every cache access (hit or store) moves the entry to the "most recently used" position.
2. When a new entry needs to be stored and the cache is full, the entry at the "least recently used" position is removed.
3. Eviction does not wait for TTL expiry -- it happens immediately when capacity is reached.

### Eviction Behavior

| Scenario | Result |
|----------|--------|
| Cache is below max entries | New entry is stored; no eviction |
| Cache is at max entries | LRU entry is evicted; new entry is stored |
| Accessed entry exists | Entry moves to MRU position; no eviction |
| Expired entry is accessed | Entry is treated as a miss and removed; fresh result stored |

### Example Eviction Sequence

With `max_ir_entries = 3`:

```
1. Store hash_A -> IR_A     Cache: [A]
2. Store hash_B -> IR_B     Cache: [B, A]
3. Store hash_C -> IR_C     Cache: [C, B, A]
4. Access hash_A            Cache: [A, C, B]  (A moves to front)
5. Store hash_D -> IR_D     Cache: [D, A, C]  (B evicted, was LRU)
```

## TTL Expiry

Each cache entry has a timestamp recording when it was stored. On access, the entry's age is checked against the configured TTL:

```rust
fn is_expired(&self, entry: &CacheEntry, ttl_secs: u64) -> bool {
    let age = SystemTime::now()
        .duration_since(entry.stored_at)
        .unwrap_or_default();
    age.as_secs() > ttl_secs
}
```

- **Expired entries** are treated as cache misses. The stale value is discarded and a fresh analysis is performed.
- **TTL does not trigger proactive eviction.** Entries are only checked on access (lazy expiry).
- **LRU eviction may remove non-expired entries** if the cache is at capacity.

## Cache Entry Structure

Internally, each cache entry stores:

```rust
struct CacheEntry<T> {
    pub key: String,            // SHA-256 hash
    pub value: T,               // Cached result (PromptIR or response)
    pub stored_at: SystemTime,  // When the entry was cached
    pub access_count: u64,      // Number of times accessed (for metrics)
}
```

## Inspecting the Cache

### Via CLI

```bash
# Show cache statistics
promptdbg cache stats

# Output:
# IR Cache:
#   Entries: 47 / 1000
#   Hit rate: 89.3%
#   Oldest entry: 42m ago
#
# Response Cache:
#   Entries: 12 / 500
#   Hit rate: 76.1%
#   Oldest entry: 3m ago

# List cached entries (keys and metadata)
promptdbg cache list --type ir

# Clear the cache
promptdbg cache clear
promptdbg cache clear --type response  # Clear only response cache
```

### Via Editor

The VS Code status bar shows a cache indicator:

- **Cache: 89%** -- Current hit rate
- Click to open the cache statistics panel

## Next Steps

- [Configuration](configuration.md) -- Tuning max entries, TTLs, and persistence
- [Response Replay](replay.md) -- Using cached responses for deterministic debugging
