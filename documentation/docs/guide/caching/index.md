# Caching Overview

PromptDbg uses an aggressive caching strategy to ensure that analysis, linting, and debugging operations feel instantaneous. By caching both intermediate representations (IR) and LLM responses, PromptDbg avoids redundant computation and network calls, providing a responsive editor experience even with large templates.

## Why Caching Matters

Without caching, every keystroke or file save would trigger:

1. A full IR generation pass (SLM call)
2. A complete lint analysis (SLM call)
3. Fresh breakpoint suggestions (SLM call)
4. New test generation (SLM call)

Each of these operations involves a round-trip to the analysis provider, introducing latency that would make the editor feel sluggish. Caching eliminates redundant work by storing results and returning them instantly when the input has not changed.

!!! info "Measured Impact"
    With caching enabled, repeated analysis of an unchanged file returns in under 1ms (cache hit) compared to 200-2000ms for a fresh analysis pass (cache miss, depending on provider latency).

## Caching Strategy

PromptDbg employs a **content-addressed** caching strategy:

- **Keys** are SHA-256 hashes of the input content (template source for IR cache, request payload for response cache).
- **Values** are the serialized analysis results.
- **Eviction** uses Least Recently Used (LRU) ordering when the cache reaches its maximum entry count.
- **Expiry** uses Time-To-Live (TTL) to ensure stale results are eventually refreshed.

```mermaid
graph TD
    A[Template Source] --> B[SHA-256 Hash]
    B --> C{Cache Hit?}
    C -->|Yes| D[Return Cached Result]
    C -->|No| E[Call Analysis Provider]
    E --> F[Store Result in Cache]
    F --> D
```

## Two Cache Layers

PromptDbg maintains two separate caches, each optimized for its purpose:

| Cache | Contents | Default Max Entries | Default TTL |
|-------|----------|-------------------|-------------|
| **IR Cache** | Generated `PromptIR` structures | 1,000 | 1 hour |
| **Response Cache** | Raw LLM provider responses | 500 | 5 minutes |

### IR Cache

The IR cache stores the compiled intermediate representation for each template. Since IR generation is deterministic (same source always produces the same IR), this cache has a long TTL and high entry limit.

- **Key**: SHA-256 of template source text
- **Value**: Serialized `PromptIR`
- **TTL**: 1 hour (default)
- **Eviction**: LRU when exceeding 1,000 entries

### Response Cache

The response cache stores raw responses from the LLM provider (lint results, fix suggestions, etc.). These have a shorter TTL because they may depend on model updates or provider-side changes.

- **Key**: SHA-256 of the full request payload (IR + method + parameters)
- **Value**: Serialized response
- **TTL**: 5 minutes (default)
- **Eviction**: LRU when exceeding 500 entries

!!! tip "Different TTLs for Different Needs"
    The IR cache uses a longer TTL because template-to-IR mapping is deterministic. The response cache uses a shorter TTL because lint rules and fix suggestions may evolve as the analysis model improves.

## Cache Invalidation

The cache is invalidated automatically when:

- **Content changes** -- Any edit to the template source produces a new SHA-256 hash, bypassing the old cache entry.
- **TTL expires** -- Entries older than their TTL are treated as misses and regenerated.
- **Manual clear** -- You can explicitly clear the cache via CLI or editor command.

Cache entries are **not** invalidated by:

- Restarting the editor (if disk persistence is enabled)
- Opening a different file
- Changing unrelated configuration

## Optional Disk Persistence

By default, caches live in memory and are lost when the process exits. You can enable disk persistence to survive restarts:

```toml
[cache]
persist_path = "~/.promptdbg/cache"
```

When disk persistence is enabled:

- Cache entries are written to disk as they are created.
- On startup, the cache is populated from disk (entries within TTL).
- Expired entries are cleaned up lazily on access.

See [Cache Configuration](configuration.md) for all options.

## Observability

PromptDbg tracks cache performance through the telemetry system:

- Hit rate (percentage of requests served from cache)
- Miss rate and reasons (content change vs. TTL expiry)
- Eviction count
- Average cache entry size

See [Telemetry](../telemetry/index.md) for details on accessing these metrics.

## Next Steps

<div class="grid cards" markdown>

-   :material-fingerprint: [**Content-Addressed Cache**](content-addressed.md)

    How SHA-256 hashing and LRU eviction work

-   :material-cog: [**Configuration**](configuration.md)

    Tuning cache size, TTLs, and persistence

-   :material-replay: [**Response Replay**](replay.md)

    Using cached responses for deterministic debugging

</div>
