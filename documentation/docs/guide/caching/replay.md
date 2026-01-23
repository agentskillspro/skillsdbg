# Response Replay

PromptDbg's response cache enables **deterministic debugging** by replaying cached LLM responses instead of making live calls. This allows you to reproduce exact debugging sessions, share reproducible bug reports, and iterate on template logic without consuming provider tokens.

## What Is Response Replay?

When PromptDbg caches an LLM response, it stores the complete response payload alongside the request hash. On subsequent requests with the same content, the cached response is returned instead of making a new provider call.

This means:

- **Same template + same context = same response**, every time.
- **No network calls** are made for cached requests.
- **No tokens are consumed** for repeated analysis.
- **Execution traces are reproducible** across sessions.

```mermaid
graph TD
    A[Debug Request] --> B{Response Cache Hit?}
    B -->|Yes| C[Return Cached Response]
    B -->|No| D[Call LLM Provider]
    D --> E[Store Response in Cache]
    E --> C
    C --> F[Continue Debug Session]
```

## When Replay Is Used

Response replay activates automatically in these scenarios:

| Scenario | Replay Behavior |
|----------|----------------|
| Re-running a debug session on unchanged template | Full replay (all responses cached) |
| Stepping through the same breakpoints | Each step returns the same cached response |
| Re-linting an unchanged file | Lint results returned from cache |
| Re-generating tests for the same node | Same test cases returned |
| Reopening a file after editor restart | Replay if disk persistence is enabled and entries are within TTL |

### Replay vs. Fresh Execution

| Aspect | Replay | Fresh Execution |
|--------|--------|-----------------|
| Latency | < 1ms | 200-2000ms |
| Token cost | 0 | Varies by provider |
| Determinism | Guaranteed identical | May vary (model temperature, updates) |
| Network required | No | Yes |
| Reflects model updates | No | Yes |

!!! info "Non-Deterministic Models"
    Even with temperature=0, LLM responses can vary slightly across calls due to infrastructure changes. Response replay eliminates this variability entirely, providing true determinism for debugging.

## Deterministic Debugging Workflow

### Step 1: Initial Debug Session

Run your first debug session normally. PromptDbg caches all responses:

```bash
promptdbg debug my-prompt.prompt.rtpl --context vars.json
```

```
[cache miss] Generating IR...
[cache miss] Running lint...
[cache miss] Evaluating breakpoint at cond_is_admin_7...
Debug session complete. 3 responses cached.
```

### Step 2: Replay Session

Run the same session again. All responses come from cache:

```bash
promptdbg debug my-prompt.prompt.rtpl --context vars.json
```

```
[cache hit] IR loaded from cache
[cache hit] Lint results loaded from cache
[cache hit] Breakpoint evaluation loaded from cache
Debug session complete. 3 cache hits, 0 misses.
```

### Step 3: Modify and Compare

Edit your template and re-run. Only changed parts trigger fresh calls:

```bash
# After editing the condition at line 7
promptdbg debug my-prompt.prompt.rtpl --context vars.json
```

```
[cache miss] Generating IR... (source changed)
[cache miss] Running lint... (IR changed)
[cache hit] Breakpoint evaluation loaded from cache (node unchanged)
Debug session complete. 1 cache hit, 2 misses.
```

## Forcing Fresh Execution

Sometimes you want to bypass the cache and get fresh responses:

=== "Single command"

    ```bash
    # Skip cache for this run
    promptdbg debug my-prompt.prompt.rtpl --no-cache
    ```

=== "Force refresh"

    ```bash
    # Clear cache first, then run
    promptdbg cache clear && promptdbg debug my-prompt.prompt.rtpl
    ```

=== "Specific cache type"

    ```bash
    # Clear only response cache (keep IR cache)
    promptdbg cache clear --type response
    ```

## Clearing the Cache

### Via CLI

```bash
# Clear all caches
promptdbg cache clear

# Clear only the response cache
promptdbg cache clear --type response

# Clear only the IR cache
promptdbg cache clear --type ir

# Clear entries older than a specific age
promptdbg cache clear --older-than 30m

# Clear entries for a specific file (by content hash)
promptdbg cache clear --file my-prompt.prompt.rtpl
```

### Via Editor

Use the Command Palette in VS Code:

- **"PromptDbg: Clear All Caches"** -- Removes all cached entries
- **"PromptDbg: Clear Response Cache"** -- Removes only response entries
- **"PromptDbg: Clear IR Cache"** -- Removes only IR entries
- **"PromptDbg: Clear Cache for Current File"** -- Removes entries related to the active file

### Programmatic Cache Control

```rust
use promptdbg::cache::CacheManager;

let cache = CacheManager::new(config);

// Clear everything
cache.clear_all();

// Clear by type
cache.clear_ir();
cache.clear_responses();

// Clear specific entry
cache.invalidate("a1b2c3d4...");
```

## Sharing Replay Data

You can export and share cached responses for collaborative debugging:

### Exporting a Session

```bash
# Export all cache entries used in a debug session
promptdbg cache export --session last --output session-cache.json
```

The exported file contains:

```json
{
  "version": 1,
  "entries": [
    {
      "key": "a1b2c3d4...",
      "method": "generate_ir",
      "response": { "...": "..." },
      "stored_at": "2025-01-15T10:30:00Z"
    }
  ]
}
```

### Importing a Session

```bash
# Import shared cache entries
promptdbg cache import session-cache.json
```

!!! tip "Reproducible Bug Reports"
    When filing a bug report, export your session cache and attach it. The recipient can import it and replay your exact debug session without needing the same provider configuration or network access.

## Replay Indicators

PromptDbg clearly indicates when responses are being replayed:

### CLI Output

```
[replay] IR loaded from cache (hash: a1b2c3d4, age: 12m)
[replay] Lint results from cache (hash: e5f6a7b8, age: 12m)
[fresh]  Breakpoint eval (hash: c9d0e1f2, new request)
```

### Editor Status Bar

- **Replay: 3/4** -- Three of four responses in the current session came from cache
- **Fresh: 4/4** -- All responses were freshly generated (cache was empty or disabled)

### Verbose Mode

```bash
promptdbg debug my-prompt.prompt.rtpl --verbose
```

Shows detailed cache information for each operation:

```
[10:30:01.001] generate_ir
  Key: a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2
  Status: HIT (stored 12m ago, TTL remaining: 48m)
  Size: 23.4 KB

[10:30:01.002] lint
  Key: e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6
  Status: HIT (stored 12m ago, TTL remaining: 48m)
  Size: 4.1 KB
```

## Cache Warming

For CI or team environments, you can pre-warm the cache:

```bash
# Analyze all templates and populate the cache
promptdbg cache warm ./prompts/ --recursive

# Warm only IR cache (faster, no response generation)
promptdbg cache warm ./prompts/ --ir-only
```

This is useful for:

- **CI pipelines** -- Warm the cache at the start of a job to speed up subsequent steps.
- **Team onboarding** -- Pre-generate cache entries so new team members get instant analysis.
- **Pre-deployment checks** -- Ensure all templates are analyzed before deployment.

## Next Steps

- [Content-Addressed Cache](content-addressed.md) -- How cache keys ensure correct replay
- [Configuration](configuration.md) -- Tuning TTLs for replay duration
- [Telemetry](../telemetry/index.md) -- Monitoring cache hit rates
