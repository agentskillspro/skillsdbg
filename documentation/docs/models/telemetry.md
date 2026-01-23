# Telemetry

The telemetry models define runtime metrics collected by PromptDbg across four domains: template rendering, provider interactions, linting, and breakpoint usage. These metrics enable performance monitoring, cost tracking, and debugging workflow optimization.

## Rust Type Definitions

```rust
/// Metrics for template rendering operations.
pub struct TemplateMetrics {
    /// Total number of template render attempts
    render_count: u64,
    /// Number of successful renders
    success_count: u64,
    /// Number of failed renders
    error_count: u64,
    /// Average render time in milliseconds
    avg_render_time_ms: f64,
}

/// Metrics for LLM provider interactions.
pub struct ProviderMetrics {
    /// Total number of API requests made
    request_count: u64,
    /// Number of successful responses
    success_count: u64,
    /// Number of failed requests
    error_count: u64,
    /// Average response latency in milliseconds
    avg_latency_ms: f64,
    /// Error counts grouped by error kind
    errors_by_kind: HashMap<String, u64>,
}

/// Metrics for the linting/diagnostics system.
pub struct LintMetrics {
    /// Total number of diagnostics generated
    total_diagnostics: u64,
    /// Diagnostic counts grouped by severity
    by_severity: HashMap<String, u64>,
    /// Diagnostic counts grouped by code
    by_code: HashMap<String, u64>,
}

/// Metrics for breakpoint operations.
pub struct BreakpointMetrics {
    /// Total number of breakpoint hits across all sessions
    total_hits: u64,
    /// Hit counts per node ID
    hits_per_node: HashMap<String, u64>,
    /// Average number of breakpoints hit per session
    breakpoints_per_session: f64,
}
```

## Field Descriptions

### TemplateMetrics

| Field | Type | Description |
|-------|------|-------------|
| `render_count` | `u64` | Total render attempts |
| `success_count` | `u64` | Successful renders |
| `error_count` | `u64` | Failed renders |
| `avg_render_time_ms` | `f64` | Average render duration (ms) |

### ProviderMetrics

| Field | Type | Description |
|-------|------|-------------|
| `request_count` | `u64` | Total API requests sent |
| `success_count` | `u64` | Successful API responses |
| `error_count` | `u64` | Failed API requests |
| `avg_latency_ms` | `f64` | Average response time (ms) |
| `errors_by_kind` | `HashMap<String, u64>` | Error counts by category |

#### Error Kinds

| Key | Description |
|-----|-------------|
| `timeout` | Request exceeded configured timeout |
| `rate_limit` | Provider rate limit hit (HTTP 429) |
| `auth_error` | Authentication failure (HTTP 401/403) |
| `server_error` | Provider server error (HTTP 5xx) |
| `network_error` | Connection or DNS failure |
| `invalid_response` | Malformed response from provider |
| `context_length` | Input exceeded model context window |

### LintMetrics

| Field | Type | Description |
|-------|------|-------------|
| `total_diagnostics` | `u64` | Total diagnostics generated |
| `by_severity` | `HashMap<String, u64>` | Counts per severity level |
| `by_code` | `HashMap<String, u64>` | Counts per diagnostic code |

### BreakpointMetrics

| Field | Type | Description |
|-------|------|-------------|
| `total_hits` | `u64` | Cumulative breakpoint hits |
| `hits_per_node` | `HashMap<String, u64>` | Hits per breakpoint node ID |
| `breakpoints_per_session` | `f64` | Average hits per trace session |

## JSON Schema

=== "TemplateMetrics"

    ```json
    {
      "$schema": "http://json-schema.org/draft-07/schema#",
      "title": "TemplateMetrics",
      "type": "object",
      "required": ["render_count", "success_count", "error_count", "avg_render_time_ms"],
      "properties": {
        "render_count": { "type": "integer", "minimum": 0 },
        "success_count": { "type": "integer", "minimum": 0 },
        "error_count": { "type": "integer", "minimum": 0 },
        "avg_render_time_ms": { "type": "number", "minimum": 0.0 }
      }
    }
    ```

=== "ProviderMetrics"

    ```json
    {
      "$schema": "http://json-schema.org/draft-07/schema#",
      "title": "ProviderMetrics",
      "type": "object",
      "required": ["request_count", "success_count", "error_count", "avg_latency_ms", "errors_by_kind"],
      "properties": {
        "request_count": { "type": "integer", "minimum": 0 },
        "success_count": { "type": "integer", "minimum": 0 },
        "error_count": { "type": "integer", "minimum": 0 },
        "avg_latency_ms": { "type": "number", "minimum": 0.0 },
        "errors_by_kind": {
          "type": "object",
          "additionalProperties": { "type": "integer", "minimum": 0 }
        }
      }
    }
    ```

=== "LintMetrics"

    ```json
    {
      "$schema": "http://json-schema.org/draft-07/schema#",
      "title": "LintMetrics",
      "type": "object",
      "required": ["total_diagnostics", "by_severity", "by_code"],
      "properties": {
        "total_diagnostics": { "type": "integer", "minimum": 0 },
        "by_severity": {
          "type": "object",
          "additionalProperties": { "type": "integer", "minimum": 0 }
        },
        "by_code": {
          "type": "object",
          "additionalProperties": { "type": "integer", "minimum": 0 }
        }
      }
    }
    ```

=== "BreakpointMetrics"

    ```json
    {
      "$schema": "http://json-schema.org/draft-07/schema#",
      "title": "BreakpointMetrics",
      "type": "object",
      "required": ["total_hits", "hits_per_node", "breakpoints_per_session"],
      "properties": {
        "total_hits": { "type": "integer", "minimum": 0 },
        "hits_per_node": {
          "type": "object",
          "additionalProperties": { "type": "integer", "minimum": 0 }
        },
        "breakpoints_per_session": { "type": "number", "minimum": 0.0 }
      }
    }
    ```

## Example JSON

### TemplateMetrics

```json
{
  "render_count": 1542,
  "success_count": 1530,
  "error_count": 12,
  "avg_render_time_ms": 2.34
}
```

### ProviderMetrics

```json
{
  "request_count": 847,
  "success_count": 812,
  "error_count": 35,
  "avg_latency_ms": 1523.7,
  "errors_by_kind": {
    "timeout": 15,
    "rate_limit": 12,
    "server_error": 5,
    "network_error": 2,
    "context_length": 1
  }
}
```

### LintMetrics

```json
{
  "total_diagnostics": 234,
  "by_severity": {
    "error": 18,
    "warning": 89,
    "info": 127
  },
  "by_code": {
    "PD001": 8,
    "PD002": 10,
    "PD004": 45,
    "PD005": 12,
    "PD006": 22,
    "PD007": 67,
    "PD008": 38,
    "PD009": 22,
    "PD010": 10
  }
}
```

### BreakpointMetrics

```json
{
  "total_hits": 356,
  "hits_per_node": {
    "node_005": 120,
    "bp_001": 89,
    "bp_002": 67,
    "bp_003": 45,
    "node_012": 35
  },
  "breakpoints_per_session": 2.8
}
```

### Combined Telemetry Report

A full telemetry report aggregating all four metric types:

```json
{
  "timestamp": "2024-12-15T23:59:59.000Z",
  "session_count": 127,
  "uptime_secs": 28800,
  "template_metrics": {
    "render_count": 1542,
    "success_count": 1530,
    "error_count": 12,
    "avg_render_time_ms": 2.34
  },
  "provider_metrics": {
    "request_count": 847,
    "success_count": 812,
    "error_count": 35,
    "avg_latency_ms": 1523.7,
    "errors_by_kind": {
      "timeout": 15,
      "rate_limit": 12,
      "server_error": 5,
      "network_error": 2,
      "context_length": 1
    }
  },
  "lint_metrics": {
    "total_diagnostics": 234,
    "by_severity": {
      "error": 18,
      "warning": 89,
      "info": 127
    },
    "by_code": {
      "PD001": 8,
      "PD002": 10,
      "PD004": 45,
      "PD005": 12,
      "PD006": 22,
      "PD007": 67,
      "PD008": 38,
      "PD009": 22,
      "PD010": 10
    }
  },
  "breakpoint_metrics": {
    "total_hits": 356,
    "hits_per_node": {
      "node_005": 120,
      "bp_001": 89,
      "bp_002": 67,
      "bp_003": 45,
      "node_012": 35
    },
    "breakpoints_per_session": 2.8
  }
}
```

## Usage Notes

!!! tip "Metric Collection"
    Telemetry is collected in-process and does not leave the local machine unless explicitly exported. All metrics are aggregated in memory and optionally persisted to the cache path.

!!! info "Counter Reset"
    All counters reset when the PromptDbg process restarts. For persistent metrics across sessions, enable cache persistence in [`CacheConfig`](cache-config.md).

!!! warning "Performance Impact"
    Telemetry collection has minimal overhead (< 0.1ms per operation). However, the `hits_per_node` map in `BreakpointMetrics` grows linearly with unique breakpoint nodes. In very large projects, consider pruning old entries.

### Derived Metrics

These values can be computed from the raw metrics:

| Derived Metric | Formula | Description |
|---------------|---------|-------------|
| Template success rate | `success_count / render_count * 100` | Percentage of successful renders |
| Provider error rate | `error_count / request_count * 100` | API failure percentage |
| Avg diagnostics per lint | `total_diagnostics / lint_runs` | Issues found per analysis |
| Error/Warning ratio | `by_severity["error"] / by_severity["warning"]` | Severity distribution |

### CLI Commands

```bash
# View current telemetry metrics
promptdbg telemetry show

# Export telemetry as JSON
promptdbg telemetry export --format json > metrics.json

# Reset all counters
promptdbg telemetry reset

# Show provider-specific metrics
promptdbg telemetry show --section provider
```

### Relationship to Other Models

- `ProviderMetrics` tracks requests made using [`ProviderConfig`](provider-config.md) and [`AnalysisConfig`](analysis-config.md) settings
- `LintMetrics.by_code` keys correspond to diagnostic codes in [`PromptDiagnostic`](diagnostics.md)
- `BreakpointMetrics.hits_per_node` keys reference node IDs from [`PromptIR`](prompt-ir.md)
- `BreakpointMetrics` data correlates with `breakpoints_hit` in [`TraceStep`](prompt-trace.md)
