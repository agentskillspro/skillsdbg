# Available Metrics

PromptDbg's `MetricsCollector` tracks four distinct metric types, each providing insight into a different aspect of the prompt development workflow. This page documents every field, its type, and how to interpret it.

## Template Metrics

Template metrics track the performance and reliability of template rendering operations. Metrics are collected per-template (keyed by template file path).

```rust
pub struct TemplateMetrics {
    pub render_count: u64,         // Total number of render attempts
    pub success_count: u64,        // Renders that completed without error
    pub error_count: u64,          // Renders that failed
    pub avg_render_time_ms: f64,   // Average render duration in milliseconds
}
```

| Field | Type | Description |
|-------|------|-------------|
| `render_count` | `u64` | Total number of times this template was rendered (success + error) |
| `success_count` | `u64` | Number of renders that produced output without errors |
| `error_count` | `u64` | Number of renders that failed (missing variables, syntax errors, etc.) |
| `avg_render_time_ms` | `f64` | Rolling average of render duration in milliseconds |

### Example Output

```json
{
  "prompts/greeting.prompt.rtpl": {
    "render_count": 147,
    "success_count": 142,
    "error_count": 5,
    "avg_render_time_ms": 2.3
  },
  "prompts/complex-query.prompt.rtpl": {
    "render_count": 89,
    "success_count": 89,
    "error_count": 0,
    "avg_render_time_ms": 8.7
  }
}
```

### Interpreting Template Metrics

| Pattern | Meaning | Action |
|---------|---------|--------|
| High `error_count` | Template frequently fails to render | Check for missing context variables or syntax issues |
| High `avg_render_time_ms` (> 50ms) | Template is complex or has many loops | Consider simplifying or splitting the template |
| `render_count` much higher than expected | File may be triggering excessive re-renders | Check editor save/watch configuration |
| `success_count` = 0 | Template has never rendered successfully | Likely a fundamental syntax or configuration error |

!!! tip "Success Rate"
    Calculate the success rate as `success_count / render_count * 100`. A rate below 95% indicates a template that needs attention.

---

## Provider Metrics

Provider metrics track the performance and reliability of LLM provider calls. Metrics are collected per-provider (keyed by provider name, e.g., `"openai"`, `"anthropic"`).

```rust
pub struct ProviderMetrics {
    pub request_count: u64,                    // Total requests made
    pub success_count: u64,                    // Requests that returned successfully
    pub error_count: u64,                      // Requests that failed
    pub avg_latency_ms: f64,                   // Average round-trip latency
    pub errors_by_kind: HashMap<String, u64>,  // Error counts grouped by error type
}
```

| Field | Type | Description |
|-------|------|-------------|
| `request_count` | `u64` | Total number of requests sent to this provider |
| `success_count` | `u64` | Requests that received a valid response |
| `error_count` | `u64` | Requests that failed (timeout, rate limit, server error, etc.) |
| `avg_latency_ms` | `f64` | Rolling average of request round-trip time in milliseconds |
| `errors_by_kind` | `HashMap<String, u64>` | Breakdown of errors by type (e.g., `"timeout"`, `"rate_limit"`, `"server_error"`) |

### Example Output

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

### Error Kinds

The `errors_by_kind` map uses these standard keys:

| Error Kind | Description |
|-----------|-------------|
| `timeout` | Request exceeded the configured timeout duration |
| `rate_limit` | Provider returned HTTP 429 (too many requests) |
| `server_error` | Provider returned HTTP 5xx |
| `auth_error` | Authentication failed (invalid API key, expired token) |
| `network_error` | Connection could not be established |
| `parse_error` | Response could not be deserialized |
| `invalid_request` | Provider rejected the request (HTTP 400) |

### Interpreting Provider Metrics

| Pattern | Meaning | Action |
|---------|---------|--------|
| High `avg_latency_ms` (> 2000ms) | Provider is slow or overloaded | Consider switching to a faster model or provider |
| Frequent `rate_limit` errors | Hitting provider rate limits | Enable caching, reduce request frequency, or upgrade plan |
| `timeout` errors | Network issues or provider slowness | Increase timeout configuration or check network |
| `auth_error` count > 0 | API key issues | Verify provider credentials in configuration |

!!! warning "Provider Costs"
    While PromptDbg does not track token usage or costs directly, the `request_count` metric helps you estimate provider spending. Each request consumes tokens proportional to your template size and provider pricing.

---

## Lint Metrics

Lint metrics track the diagnostics produced across all templates. Unlike template and provider metrics, lint metrics are aggregated globally (not per-file).

```rust
pub struct LintMetrics {
    pub total_diagnostics: u64,                // Total diagnostics ever produced
    pub by_severity: HashMap<String, u64>,     // Counts grouped by severity level
    pub by_code: HashMap<String, u64>,         // Counts grouped by diagnostic code
}
```

| Field | Type | Description |
|-------|------|-------------|
| `total_diagnostics` | `u64` | Total number of diagnostics produced across all lint runs |
| `by_severity` | `HashMap<String, u64>` | Diagnostic count per severity (`"error"`, `"warning"`, `"info"`, `"hint"`) |
| `by_code` | `HashMap<String, u64>` | Diagnostic count per diagnostic code (e.g., `"prompt/conflict-rule"`) |

### Example Output

```json
{
  "total_diagnostics": 342,
  "by_severity": {
    "error": 12,
    "warning": 87,
    "info": 143,
    "hint": 100
  },
  "by_code": {
    "prompt/safety-unguarded": 45,
    "prompt/style-redundant": 89,
    "prompt/conflict-rule": 8,
    "prompt/unreachable-branch": 23,
    "prompt/malformed-annotation": 4,
    "prompt/style-naming": 67,
    "prompt/safety-boundary": 34,
    "prompt/style-whitespace": 72
  }
}
```

### Interpreting Lint Metrics

| Pattern | Meaning | Action |
|---------|---------|--------|
| High `error` count | Critical issues in templates | Address conflict and malformed diagnostics immediately |
| High `prompt/safety-*` count | Security concerns in templates | Review and fix safety issues as a priority |
| Dominant `prompt/style-*` | Many style suggestions | Consider running `promptdbg fix --apply` for style fixes |
| Single code dominating `by_code` | Systematic pattern | May indicate a team convention issue; consider disabling the rule or fixing globally |

!!! tip "Tracking Progress"
    Run `promptdbg metrics show --type lint` periodically to track your team's progress in reducing diagnostics. A declining `total_diagnostics` over time indicates improving template quality.

---

## Breakpoint Metrics

Breakpoint metrics track debugging activity -- how often breakpoints are hit and how debugging sessions are structured.

```rust
pub struct BreakpointMetrics {
    pub total_hits: u64,                       // Total breakpoint hits across all sessions
    pub hits_per_node: HashMap<String, u64>,   // Hit count per IR node ID
    pub breakpoints_per_session: Vec<u64>,     // Number of breakpoints active in each session
}
```

| Field | Type | Description |
|-------|------|-------------|
| `total_hits` | `u64` | Total number of times any breakpoint was hit across all debug sessions |
| `hits_per_node` | `HashMap<String, u64>` | How many times each specific node's breakpoint was hit |
| `breakpoints_per_session` | `Vec<u64>` | A history of how many breakpoints were active in each debug session |

### Example Output

```json
{
  "total_hits": 89,
  "hits_per_node": {
    "cond_is_admin_7": 34,
    "section_user_input_15": 28,
    "rule_response_format_22": 15,
    "cond_is_premium_5": 12
  },
  "breakpoints_per_session": [3, 5, 2, 4, 3, 1, 6, 2, 3, 4]
}
```

### Interpreting Breakpoint Metrics

| Pattern | Meaning | Action |
|---------|---------|--------|
| One node dominates `hits_per_node` | A specific node is frequently debugged | Consider adding a permanent annotation breakpoint or fixing the underlying issue |
| High `total_hits` with low session count | Intensive debugging sessions | Template may need refactoring to simplify logic |
| `breakpoints_per_session` trending up | Increasing debugging complexity | Templates may be growing too complex |
| Nodes with 0 hits | Breakpoints set but never triggered | Review breakpoint conditions or remove unused breakpoints |

!!! info "Session Boundaries"
    A new "session" starts each time you run `promptdbg debug` or launch a debug session from the editor. The `breakpoints_per_session` array records how many breakpoints were active at the start of each session.

---

## Metrics Reset

All metric counters can be reset:

```bash
# Reset all metrics
promptdbg metrics clear

# Reset a specific type
promptdbg metrics clear --type template
promptdbg metrics clear --type provider
promptdbg metrics clear --type lint
promptdbg metrics clear --type breakpoint
```

!!! warning "Irreversible"
    Clearing metrics permanently deletes the stored data. Consider exporting first if you want to preserve historical data:
    ```bash
    promptdbg metrics export --output metrics-backup.json
    ```

## Next Steps

- [CLI Metrics](cli.md) -- Commands for viewing, filtering, and exporting metrics
- [Caching](../caching/index.md) -- How caching affects provider metrics
