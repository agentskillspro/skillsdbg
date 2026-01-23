# Telemetry Overview

PromptDbg collects usage metrics to help you understand how your templates, providers, and debugging sessions perform over time. All telemetry data is stored **locally** and is never transmitted to external services.

## What Metrics Are Collected

The `MetricsCollector` tracks four categories of metrics:

| Category | What It Measures |
|----------|-----------------|
| **Template Metrics** | Render performance: count, success rate, average render time |
| **Provider Metrics** | LLM provider calls: request count, latency, error rate, error kinds |
| **Lint Metrics** | Diagnostics produced: total count, breakdown by severity and code |
| **Breakpoint Metrics** | Debugging activity: breakpoint hits, per-node hit counts, session patterns |

```rust
pub struct MetricsCollector {
    pub template_metrics: HashMap<String, TemplateMetrics>,
    pub provider_metrics: HashMap<String, ProviderMetrics>,
    pub lint_metrics: LintMetrics,
    pub breakpoint_metrics: BreakpointMetrics,
}
```

!!! info "Keyed by Template/Provider"
    Template and provider metrics are stored per-template and per-provider respectively, allowing you to compare performance across different templates or providers.

## Privacy

PromptDbg's telemetry is designed with privacy as a first principle:

- **Local-only storage** -- Metrics are stored on your machine and never leave it.
- **No prompt content** -- No template source, rendered output, or LLM responses are included in metrics.
- **No PII** -- No personally identifiable information is collected.
- **No phone-home** -- There is no telemetry endpoint, upload mechanism, or opt-in/opt-out toggle because data simply never leaves your machine.
- **You own your data** -- Metrics files are plain JSON, readable and deletable at any time.

```mermaid
graph LR
    A[PromptDbg Usage] --> B[MetricsCollector]
    B --> C[Local Storage Only]
    C --> D[~/.promptdbg/metrics/]
    style C fill:#90EE90
```

!!! tip "No Network Traffic"
    Unlike many developer tools, PromptDbg does not send any analytics, crash reports, or usage data to any remote server. The metrics system exists solely for your benefit.

## Local Storage

Metrics are persisted to a local directory:

```
~/.promptdbg/metrics/
  template_metrics.json
  provider_metrics.json
  lint_metrics.json
  breakpoint_metrics.json
```

### Storage Configuration

```toml
[telemetry]
# Where metrics are stored (default: ~/.promptdbg/metrics/)
storage_path = "~/.promptdbg/metrics"

# Whether to collect metrics at all (default: true)
enabled = true

# Maximum age of metric entries before cleanup (default: 30 days)
retention_days = 30
```

### Data Lifecycle

| Event | Behavior |
|-------|----------|
| Template rendered | `template_metrics` updated with render time and result |
| Provider called | `provider_metrics` updated with latency and status |
| Lint run | `lint_metrics` updated with diagnostic counts |
| Breakpoint hit | `breakpoint_metrics` updated with hit counts |
| Retention period exceeded | Old entries cleaned up on next startup |
| User runs `promptdbg metrics clear` | All metrics deleted |

## Use Cases

### Performance Monitoring

Track which templates are slowest to render and which providers have the highest latency:

```bash
promptdbg metrics show --type provider --sort avg_latency_ms
```

### Error Pattern Detection

Identify which templates fail most frequently and what kinds of errors occur:

```bash
promptdbg metrics show --type template --filter "error_count > 0"
```

### Lint Trend Analysis

See which lint rules fire most often across your codebase:

```bash
promptdbg metrics show --type lint --sort total_diagnostics
```

### Debugging Session Review

Understand which breakpoints are most useful and how debugging sessions are structured:

```bash
promptdbg metrics show --type breakpoint
```

## Disabling Telemetry

If you prefer not to collect any metrics:

```toml
[telemetry]
enabled = false
```

Or via environment variable:

```bash
export PROMPTDBG_TELEMETRY_ENABLED=false
```

When disabled:

- No metrics are recorded.
- No metrics files are created.
- The `promptdbg metrics` command reports that telemetry is disabled.
- There is no performance penalty (the metrics collection code is skipped entirely).

## Next Steps

<div class="grid cards" markdown>

-   :material-chart-bar: [**Available Metrics**](metrics.md)

    Detailed reference for all four metric types

-   :material-console: [**CLI Metrics**](cli.md)

    Using the `promptdbg metrics` command to view and export data

</div>
