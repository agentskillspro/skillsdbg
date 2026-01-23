# MetricsCollector and Telemetry

The telemetry subsystem for PromptDbg, collecting metrics about template operations, provider interactions, linting, and breakpoint usage.

## MetricsCollector

The central metrics collection struct that aggregates telemetry data from all runtime operations.

### Definition

```rust
pub struct MetricsCollector {
    pub template_metrics: TemplateMetrics,
    pub provider_metrics: ProviderMetrics,
    pub lint_metrics: LintMetrics,
    pub breakpoint_metrics: BreakpointMetrics,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `template_metrics` | [`TemplateMetrics`](#templatemetrics) | Template rendering statistics |
| `provider_metrics` | [`ProviderMetrics`](#providermetrics) | LLM provider interaction statistics |
| `lint_metrics` | [`LintMetrics`](#lintmetrics) | Linting operation statistics |
| `breakpoint_metrics` | [`BreakpointMetrics`](#breakpointmetrics) | Breakpoint usage statistics |

### Example

```rust
use prompt_runtime::{MetricsCollector, global_metrics};

// Access the global metrics collector
let metrics = global_metrics();

println!("Templates rendered: {}", metrics.template_metrics.render_count);
println!("Provider calls: {}", metrics.provider_metrics.call_count);
println!("Lint runs: {}", metrics.lint_metrics.run_count);
println!("Breakpoints hit: {}", metrics.breakpoint_metrics.total_hits);
```

---

## Global Metrics Functions

### `global_metrics`

Access the global metrics collector singleton.

```rust
pub fn global_metrics() -> &'static MetricsCollector;
```

**Returns:** A reference to the global `MetricsCollector`.

**Example:**

```rust
use prompt_runtime::global_metrics;

let metrics = global_metrics();
println!("Total render time: {}ms", metrics.template_metrics.total_render_time_ms);
```

---

### `init_global_metrics`

Initialize the global metrics collector with a custom configuration.

```rust
pub fn init_global_metrics(config: MetricsConfig);
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `config` | `MetricsConfig` | Configuration for metrics collection |

!!! warning "Call Order"
    `init_global_metrics()` must be called before any other runtime operations.
    Calling it after metrics have been collected will reset all counters.

**Example:**

```rust
use prompt_runtime::{init_global_metrics, MetricsConfig};

init_global_metrics(MetricsConfig {
    enabled: true,
    detailed_timing: true,
    export_format: Some("json".to_string()),
});
```

---

## TemplateMetrics

Statistics about template rendering operations.

### Definition

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateMetrics {
    pub render_count: u64,
    pub total_render_time_ms: u64,
    pub avg_render_time_ms: f64,
    pub variables_resolved: u64,
    pub branches_evaluated: u64,
    pub loops_expanded: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub errors: u64,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `render_count` | `u64` | Total number of template renders |
| `total_render_time_ms` | `u64` | Cumulative render time in milliseconds |
| `avg_render_time_ms` | `f64` | Average render time per operation |
| `variables_resolved` | `u64` | Total variable substitutions performed |
| `branches_evaluated` | `u64` | Total conditional branches evaluated |
| `loops_expanded` | `u64` | Total loop expansions performed |
| `cache_hits` | `u64` | Number of times cached results were used |
| `cache_misses` | `u64` | Number of times fresh rendering was required |
| `errors` | `u64` | Number of render errors encountered |

### Example

```rust
let tm = &metrics.template_metrics;
println!("Template Metrics:");
println!("  Renders: {} (avg: {:.1}ms)", tm.render_count, tm.avg_render_time_ms);
println!("  Cache hit rate: {:.1}%",
    if tm.cache_hits + tm.cache_misses > 0 {
        tm.cache_hits as f64 / (tm.cache_hits + tm.cache_misses) as f64 * 100.0
    } else { 0.0 }
);
println!("  Errors: {}", tm.errors);
```

---

## ProviderMetrics

Statistics about LLM provider interactions.

### Definition

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderMetrics {
    pub call_count: u64,
    pub total_latency_ms: u64,
    pub avg_latency_ms: f64,
    pub tokens_sent: u64,
    pub tokens_received: u64,
    pub cache_hits: u64,
    pub errors: u64,
    pub timeouts: u64,
    pub retries: u64,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `call_count` | `u64` | Total LLM API calls made |
| `total_latency_ms` | `u64` | Cumulative API call latency in milliseconds |
| `avg_latency_ms` | `f64` | Average latency per call |
| `tokens_sent` | `u64` | Total tokens sent to the provider |
| `tokens_received` | `u64` | Total tokens received from the provider |
| `cache_hits` | `u64` | Number of times cached responses were used |
| `errors` | `u64` | Number of provider errors encountered |
| `timeouts` | `u64` | Number of timeout errors |
| `retries` | `u64` | Number of retry attempts made |

### Example

```rust
let pm = &metrics.provider_metrics;
println!("Provider Metrics:");
println!("  Calls: {} (avg latency: {:.0}ms)", pm.call_count, pm.avg_latency_ms);
println!("  Tokens: {} sent, {} received", pm.tokens_sent, pm.tokens_received);
println!("  Errors: {} (timeouts: {})", pm.errors, pm.timeouts);
println!("  Cache hits: {}", pm.cache_hits);
```

---

## LintMetrics

Statistics about linting operations.

### Definition

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LintMetrics {
    pub run_count: u64,
    pub total_diagnostics: u64,
    pub errors_found: u64,
    pub warnings_found: u64,
    pub infos_found: u64,
    pub fixes_suggested: u64,
    pub fixes_applied: u64,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `run_count` | `u64` | Total lint operations performed |
| `total_diagnostics` | `u64` | Total diagnostics produced across all runs |
| `errors_found` | `u64` | Total error-level diagnostics |
| `warnings_found` | `u64` | Total warning-level diagnostics |
| `infos_found` | `u64` | Total info-level diagnostics |
| `fixes_suggested` | `u64` | Total fix suggestions generated |
| `fixes_applied` | `u64` | Total fixes that were applied by the user |

### Example

```rust
let lm = &metrics.lint_metrics;
println!("Lint Metrics:");
println!("  Runs: {}", lm.run_count);
println!("  Diagnostics: {} total ({} errors, {} warnings, {} info)",
    lm.total_diagnostics, lm.errors_found, lm.warnings_found, lm.infos_found);
println!("  Fixes: {} suggested, {} applied", lm.fixes_suggested, lm.fixes_applied);
```

---

## BreakpointMetrics

Statistics about breakpoint usage during debugging sessions.

### Definition

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BreakpointMetrics {
    pub total_set: u64,
    pub total_hits: u64,
    pub conditional_hits: u64,
    pub conditional_skips: u64,
    pub suggested_accepted: u64,
    pub suggested_rejected: u64,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `total_set` | `u64` | Total breakpoints configured across all sessions |
| `total_hits` | `u64` | Total times any breakpoint was triggered |
| `conditional_hits` | `u64` | Times a conditional breakpoint's condition was true |
| `conditional_skips` | `u64` | Times a conditional breakpoint's condition was false (skipped) |
| `suggested_accepted` | `u64` | AI-suggested breakpoints accepted by the user |
| `suggested_rejected` | `u64` | AI-suggested breakpoints rejected by the user |

### Example

```rust
let bm = &metrics.breakpoint_metrics;
println!("Breakpoint Metrics:");
println!("  Set: {}, Hit: {}", bm.total_set, bm.total_hits);
println!("  Conditional: {} hit, {} skipped", bm.conditional_hits, bm.conditional_skips);
println!("  Suggestions: {} accepted, {} rejected",
    bm.suggested_accepted, bm.suggested_rejected);
```

---

## MetricsConfig

Configuration for the metrics collection system.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub detailed_timing: bool,
    pub export_format: Option<String>,
}
```

### Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | `bool` | `true` | Whether metrics collection is active |
| `detailed_timing` | `bool` | `false` | Collect per-operation timing (higher overhead) |
| `export_format` | `Option<String>` | `None` | Export format (`"json"`, `"prometheus"`, or `None`) |

---

## Exporting Metrics

```rust
use prompt_runtime::global_metrics;

// Export as JSON
let metrics = global_metrics();
let json = serde_json::to_string_pretty(metrics)?;
println!("{}", json);

// Example output:
// {
//   "template_metrics": {
//     "render_count": 42,
//     "total_render_time_ms": 156,
//     "avg_render_time_ms": 3.7,
//     ...
//   },
//   "provider_metrics": { ... },
//   "lint_metrics": { ... },
//   "breakpoint_metrics": { ... }
// }
```

## Related Types

- [`Cache`](cache.md) -- Cache system whose hit/miss rates are tracked
- [`execute()`](execute.md) -- Execution function that records metrics
- [`AnalysisClient`](../prompt_slm/analysis-client.md) -- Analysis operations tracked by lint metrics
- [`BreakpointLocation`](debug-config.md#breakpointlocation) -- Breakpoints tracked by metrics
