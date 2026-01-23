# CLI Metrics

The `promptdbg metrics` command provides full access to your telemetry data from the command line. You can view, filter, sort, and export metrics in various formats for analysis, reporting, and CI integration.

## Command Overview

```bash
promptdbg metrics <subcommand> [options]
```

| Subcommand | Description |
|-----------|-------------|
| `show` | Display metrics in the terminal |
| `export` | Export metrics to a file |
| `clear` | Reset metric counters |
| `summary` | Show a high-level summary of all metrics |

## Viewing Metrics

### Show All Metrics

```bash
promptdbg metrics show
```

Displays a formatted summary of all four metric types:

```
Template Metrics (2 templates)
  prompts/greeting.prompt.rtpl
    Renders: 147 (142 success, 5 errors)
    Avg render time: 2.3ms
  prompts/complex-query.prompt.rtpl
    Renders: 89 (89 success, 0 errors)
    Avg render time: 8.7ms

Provider Metrics (2 providers)
  openai
    Requests: 234 (228 success, 6 errors)
    Avg latency: 450.2ms
    Errors: timeout(3), rate_limit(2), server_error(1)
  anthropic
    Requests: 156 (155 success, 1 error)
    Avg latency: 380.5ms
    Errors: timeout(1)

Lint Metrics
  Total diagnostics: 342
  By severity: error(12), warning(87), info(143), hint(100)
  Top codes: prompt/style-redundant(89), prompt/style-whitespace(72), prompt/style-naming(67)

Breakpoint Metrics
  Total hits: 89
  Top nodes: cond_is_admin_7(34), section_user_input_15(28), rule_response_format_22(15)
  Avg breakpoints/session: 3.3
```

### Show Specific Type

```bash
# Show only template metrics
promptdbg metrics show --type template

# Show only provider metrics
promptdbg metrics show --type provider

# Show only lint metrics
promptdbg metrics show --type lint

# Show only breakpoint metrics
promptdbg metrics show --type breakpoint
```

## Filtering Metrics

### Filter by Value

```bash
# Templates with errors
promptdbg metrics show --type template --filter "error_count > 0"

# Providers with high latency
promptdbg metrics show --type provider --filter "avg_latency_ms > 500"

# Lint codes with many occurrences
promptdbg metrics show --type lint --filter "count > 50"
```

### Filter by Name

```bash
# Specific template
promptdbg metrics show --type template --name "greeting.prompt.rtpl"

# Specific provider
promptdbg metrics show --type provider --name "openai"

# Specific lint code
promptdbg metrics show --type lint --code "prompt/safety-*"
```

### Filter by Severity (Lint)

```bash
# Only errors and warnings
promptdbg metrics show --type lint --severity error,warning

# Only safety-related codes
promptdbg metrics show --type lint --code "prompt/safety-*"
```

## Sorting Metrics

```bash
# Sort templates by error count (descending)
promptdbg metrics show --type template --sort error_count --desc

# Sort templates by render time
promptdbg metrics show --type template --sort avg_render_time_ms --desc

# Sort providers by latency
promptdbg metrics show --type provider --sort avg_latency_ms --desc

# Sort lint codes by occurrence count
promptdbg metrics show --type lint --sort count --desc

# Sort breakpoint nodes by hit count
promptdbg metrics show --type breakpoint --sort hits --desc
```

## Output Formats

### Table (Default)

```bash
promptdbg metrics show --type provider --format table
```

```
Provider    Requests  Success  Errors  Avg Latency  Error Rate
openai      234       228      6       450.2ms      2.6%
anthropic   156       155      1       380.5ms      0.6%
```

### JSON

```bash
promptdbg metrics show --type provider --format json
```

```json
{
  "openai": {
    "request_count": 234,
    "success_count": 228,
    "error_count": 6,
    "avg_latency_ms": 450.2,
    "errors_by_kind": {
      "timeout": 3,
      "rate_limit": 2,
      "server_error": 1
    }
  },
  "anthropic": {
    "request_count": 156,
    "success_count": 155,
    "error_count": 1,
    "avg_latency_ms": 380.5,
    "errors_by_kind": {
      "timeout": 1
    }
  }
}
```

### CSV

```bash
promptdbg metrics show --type provider --format csv
```

```csv
provider,request_count,success_count,error_count,avg_latency_ms,error_rate
openai,234,228,6,450.2,2.56
anthropic,156,155,1,380.5,0.64
```

### Compact

```bash
promptdbg metrics show --type provider --format compact
```

```
openai: 234 req, 450.2ms avg, 2.6% err | anthropic: 156 req, 380.5ms avg, 0.6% err
```

## Exporting Metrics

Export metrics to a file for archival, reporting, or external analysis:

```bash
# Export all metrics as JSON
promptdbg metrics export --output metrics.json

# Export specific type
promptdbg metrics export --type template --output template-metrics.json

# Export as CSV
promptdbg metrics export --type provider --format csv --output provider-metrics.csv

# Export to stdout (for piping)
promptdbg metrics export --format json
```

### Export with Time Range

```bash
# Export metrics from the last 7 days
promptdbg metrics export --since 7d --output weekly-metrics.json

# Export metrics from a specific date range
promptdbg metrics export --from 2025-01-01 --to 2025-01-15 --output jan-metrics.json
```

## Summary View

The `summary` subcommand provides a quick overview:

```bash
promptdbg metrics summary
```

```
PromptDbg Metrics Summary
==========================
Templates tracked:     12
Total renders:         1,247
Overall success rate:  97.8%
Avg render time:       4.2ms

Providers tracked:     2
Total requests:        890
Overall error rate:    1.9%
Avg latency:           425.3ms

Total diagnostics:     342
  Errors:              12 (3.5%)
  Warnings:            87 (25.4%)
  Safety issues:       79 (23.1%)

Debug sessions:        23
Total breakpoint hits: 89
Avg hits/session:      3.9
```

## CI Integration

### GitHub Actions Example

```yaml
- name: Check prompt metrics
  run: |
    # Fail if any template has > 5% error rate
    ERROR_TEMPLATES=$(promptdbg metrics show --type template \
      --filter "error_count / render_count > 0.05" \
      --format json | jq length)
    if [ "$ERROR_TEMPLATES" -gt "0" ]; then
      echo "Templates with high error rate detected!"
      promptdbg metrics show --type template --filter "error_count > 0"
      exit 1
    fi

- name: Check lint status
  run: |
    # Fail if there are any lint errors
    ERROR_COUNT=$(promptdbg metrics show --type lint \
      --format json | jq '.by_severity.error // 0')
    if [ "$ERROR_COUNT" -gt "0" ]; then
      echo "$ERROR_COUNT lint errors detected!"
      promptdbg metrics show --type lint --severity error
      exit 1
    fi
```

### JUnit Output

For CI systems that consume JUnit XML:

```bash
promptdbg metrics export --format junit --output metrics-report.xml
```

## Clearing Metrics

```bash
# Clear all metrics
promptdbg metrics clear

# Clear specific type
promptdbg metrics clear --type template
promptdbg metrics clear --type provider
promptdbg metrics clear --type lint
promptdbg metrics clear --type breakpoint

# Clear metrics older than a specific age
promptdbg metrics clear --older-than 30d

# Dry run (show what would be cleared)
promptdbg metrics clear --dry-run
```

!!! warning "Irreversible Operation"
    Clearing metrics permanently deletes the data. Use `--dry-run` first to verify what will be removed, or export a backup before clearing:
    ```bash
    promptdbg metrics export --output backup.json && promptdbg metrics clear
    ```

## Watch Mode

Monitor metrics in real-time during a debug session:

```bash
# Update every 2 seconds
promptdbg metrics watch

# Watch specific type
promptdbg metrics watch --type provider

# Custom refresh interval
promptdbg metrics watch --interval 5s
```

```
Provider Metrics (refreshing every 2s, press Ctrl+C to stop)

Provider    Requests  Success  Errors  Avg Latency  Error Rate
openai      237       231      6       448.1ms      2.5%      (+3 req)
anthropic   158       157      1       379.2ms      0.6%      (+2 req)
```

## Complete Options Reference

```bash
promptdbg metrics show [OPTIONS]

Options:
  --type <TYPE>        Metric type: template, provider, lint, breakpoint
  --format <FORMAT>    Output format: table, json, csv, compact (default: table)
  --filter <EXPR>      Filter expression (e.g., "error_count > 0")
  --sort <FIELD>       Sort by field name
  --desc               Sort in descending order (default: ascending)
  --name <NAME>        Filter by template/provider name
  --code <CODE>        Filter by lint code (supports wildcards)
  --severity <LEVELS>  Filter by severity (comma-separated)
  --limit <N>          Show only top N results
  --since <DURATION>   Only include metrics from the last N days/hours
  --from <DATE>        Start date for range filter (YYYY-MM-DD)
  --to <DATE>          End date for range filter (YYYY-MM-DD)

promptdbg metrics export [OPTIONS]

Options:
  --output <PATH>      Output file path (stdout if omitted)
  --type <TYPE>        Metric type to export (all if omitted)
  --format <FORMAT>    Export format: json, csv, junit (default: json)
  --since <DURATION>   Only export metrics from the last N days/hours
  --from <DATE>        Start date for range filter
  --to <DATE>          End date for range filter

promptdbg metrics clear [OPTIONS]

Options:
  --type <TYPE>        Clear only this metric type (all if omitted)
  --older-than <AGE>   Clear entries older than this duration
  --dry-run            Show what would be cleared without clearing

promptdbg metrics watch [OPTIONS]

Options:
  --type <TYPE>        Metric type to watch (all if omitted)
  --interval <DUR>     Refresh interval (default: 2s)
  --format <FORMAT>    Display format: table, compact (default: table)
```

## Next Steps

- [Available Metrics](metrics.md) -- Detailed reference for all metric fields
- [Telemetry Overview](index.md) -- Privacy and storage configuration
- [Caching](../caching/index.md) -- How caching affects provider request counts
