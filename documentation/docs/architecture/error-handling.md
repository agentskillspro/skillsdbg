# Error Handling

PromptDbg uses a structured error taxonomy with defined recovery strategies for each error type. Errors are surfaced to the user through appropriate channels -- diagnostics, debug console messages, or quickfix actions -- depending on the context in which they occur.

## Error Taxonomy

All errors in PromptDbg are variants of the `PromptDbgError` enum:

```rust
pub enum PromptDbgError {
    // Template errors
    TemplateParseError {
        message: String,
        span: Span,
        source_file: PathBuf,
    },

    // SLM errors
    SlmConnectionError {
        url: Url,
        cause: String,
        last_successful: Option<Instant>,
    },

    // Provider errors
    ProviderAuthError {
        provider: String,
        hint: String,
    },
    ProviderTimeoutError {
        provider: String,
        elapsed: Duration,
        configured_timeout: Duration,
    },
    ProviderRateLimitError {
        provider: String,
        retry_after: Option<Duration>,
        requests_remaining: Option<u32>,
    },

    // Configuration errors
    ConfigMissingField {
        field: String,
        path: PathBuf,
        suggested_value: Option<String>,
    },
    ConfigInvalidValue {
        field: String,
        value: String,
        expected: String,
        path: PathBuf,
    },
}
```

## Error Categories

```mermaid
graph TD
    subgraph PromptDbgError
        subgraph Template["Template Errors"]
            TPE["TemplateParseError"]
        end

        subgraph SLM["SLM Errors"]
            SCE["SlmConnectionError"]
        end

        subgraph Provider["Provider Errors"]
            PAE["ProviderAuthError"]
            PTE["ProviderTimeoutError"]
            PRLE["ProviderRateLimitError"]
        end

        subgraph Config["Config Errors"]
            CMF["ConfigMissingField"]
            CIV["ConfigInvalidValue"]
        end
    end

    TPE -->|surface| DIAG["Diagnostics"]
    SCE -->|surface| INFO["Info Diagnostic"]
    PAE -->|surface| CONSOLE["Debug Console"]
    PTE -->|surface| CONSOLE
    PRLE -->|surface| CONSOLE
    CMF -->|surface| QUICK["Quickfix Action"]
    CIV -->|surface| QUICK

    style Template fill:#e74c3c,color:#fff
    style SLM fill:#f39c12,color:#fff
    style Provider fill:#9b59b6,color:#fff
    style Config fill:#3498db,color:#fff
```

## Detailed Error Descriptions

### TemplateParseError

Raised when the template engine encounters invalid syntax in a prompt file.

| Field | Description |
|-------|-------------|
| `message` | Human-readable description of the parse error |
| `span` | Source location (start line/column to end line/column) |
| `source_file` | Path to the file containing the error |

**Common causes:**

- Unclosed variable delimiters (`${name` without `}`)
- Invalid directive syntax (`@if` without condition)
- Malformed loop constructs (`@for` without `in`)
- Type errors in expressions (comparing string to number)

**Example:**
```
TemplateParseError {
    message: "Unclosed variable delimiter. Expected '}' after variable name.",
    span: Span { start: Position(3, 4), end: Position(3, 12) },
    source_file: "/workspace/prompt.md",
}
```

### SlmConnectionError

Raised when the SLM service cannot be reached.

| Field | Description |
|-------|-------------|
| `url` | The SLM endpoint URL that failed |
| `cause` | Low-level error description (connection refused, DNS failure, etc.) |
| `last_successful` | Timestamp of the last successful SLM call, if any |

!!! note "Non-Fatal Error"
    `SlmConnectionError` is the only error type that does not halt the current operation. The system falls back to regex-based parsing and continues with reduced functionality.

### ProviderAuthError

Raised when an LLM provider rejects the authentication credentials.

| Field | Description |
|-------|-------------|
| `provider` | Name of the provider (e.g., "openai", "anthropic") |
| `hint` | Actionable suggestion for resolving the issue |

**Common causes:**

- Missing API key environment variable
- Expired API key
- API key lacks required permissions
- Wrong API key for the selected provider

### ProviderTimeoutError

Raised when a provider call exceeds the configured timeout.

| Field | Description |
|-------|-------------|
| `provider` | Name of the provider |
| `elapsed` | How long the request ran before being cancelled |
| `configured_timeout` | The timeout value from configuration |

### ProviderRateLimitError

Raised when a provider returns HTTP 429 (Too Many Requests).

| Field | Description |
|-------|-------------|
| `provider` | Name of the provider |
| `retry_after` | Suggested wait duration before retrying (from response headers) |
| `requests_remaining` | Remaining requests in the current window, if reported |

### ConfigMissingField

Raised when a required configuration field is absent.

| Field | Description |
|-------|-------------|
| `field` | The dot-separated field path (e.g., "provider.openai.api_key_env") |
| `path` | Path to the configuration file |
| `suggested_value` | A default value that could be used, if applicable |

### ConfigInvalidValue

Raised when a configuration field contains an invalid value.

| Field | Description |
|-------|-------------|
| `field` | The dot-separated field path |
| `value` | The invalid value that was provided |
| `expected` | Description of what was expected |
| `path` | Path to the configuration file |

## Recovery Strategies

Each error type has a defined recovery strategy:

```mermaid
graph LR
    subgraph Errors
        TPE["TemplateParseError"]
        SCE["SlmConnectionError"]
        PAE["ProviderAuthError"]
        PTE["ProviderTimeoutError"]
        PRLE["ProviderRateLimitError"]
        CMF["ConfigMissingField"]
        CIV["ConfigInvalidValue"]
    end

    subgraph Strategies
        DIAG["Publish diagnostic<br/>with span"]
        FALLBACK["Regex fallback<br/>parsing"]
        HINT_CONSOLE["Debug console<br/>hint message"]
        RETRY["Retry with<br/>backoff"]
        QUICKFIX["Offer quickfix<br/>code action"]
    end

    TPE --> DIAG
    SCE --> FALLBACK
    PAE --> HINT_CONSOLE
    PTE --> HINT_CONSOLE
    PRLE --> RETRY
    CMF --> QUICKFIX
    CIV --> QUICKFIX
```

### Template Errors -> Diagnostics

Template errors are published as LSP diagnostics with precise source locations:

```json
{
  "range": {
    "start": {"line": 3, "character": 4},
    "end": {"line": 3, "character": 12}
  },
  "severity": 1,
  "source": "promptdbg(template)",
  "message": "Unclosed variable delimiter. Expected '}' after variable name.",
  "code": "unclosed-delimiter"
}
```

The diagnostic includes enough context for the user to understand and fix the issue without leaving the editor.

### SLM Errors -> Regex Fallback

When the SLM is unavailable, PromptDbg degrades gracefully:

| Feature | With SLM | With Regex Fallback |
|---------|----------|-------------------|
| Variable detection | Semantic understanding of prompt structure | Pattern matching on `${...}` syntax |
| Section detection | AI-identified logical sections | Heading-based splitting (`#`, `##`) |
| Provider call detection | Understands natural language provider references | Matches explicit `@call` directives only |
| Diagnostics | Rich semantic warnings | Syntax-only errors |
| Semantic tokens | Full token classification | Basic keyword/variable highlighting |

An informational diagnostic is published to notify the user:

```json
{
  "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
  "severity": 3,
  "source": "promptdbg(slm)",
  "message": "SLM service unavailable. Using regex fallback -- some features may be reduced.",
  "code": "slm-unavailable"
}
```

### Provider Errors -> Debug Console Hints

Provider errors during execution are reported through the debug console with actionable hints:

| Error | Console Output |
|-------|---------------|
| `ProviderAuthError` | `[ERROR] Authentication failed for 'openai'. Ensure OPENAI_API_KEY is set in your environment. Run 'echo $OPENAI_API_KEY' to verify.` |
| `ProviderTimeoutError` | `[ERROR] Provider 'openai' timed out after 30.0s. Consider increasing timeout in promptdbg.toml: [provider.openai] timeout = 60000` |
| `ProviderRateLimitError` | `[WARN] Rate limited by 'openai'. Retry after 30s. Consider reducing request frequency or upgrading your API plan.` |

### Config Errors -> Quickfix Actions

Configuration errors offer quickfix code actions that can automatically resolve the issue:

**Missing field quickfix:**
```json
{
  "title": "Add 'api_key_env' to [provider.openai]",
  "kind": "quickfix",
  "edit": {
    "changes": {
      "file:///workspace/promptdbg.toml": [
        {
          "range": {"start": {"line": 5, "character": 0}, "end": {"line": 5, "character": 0}},
          "newText": "api_key_env = \"OPENAI_API_KEY\"\n"
        }
      ]
    }
  }
}
```

**Invalid value quickfix:**
```json
{
  "title": "Change 'temperature' to a value between 0.0 and 2.0",
  "kind": "quickfix",
  "edit": {
    "changes": {
      "file:///workspace/promptdbg.toml": [
        {
          "range": {"start": {"line": 8, "character": 14}, "end": {"line": 8, "character": 17}},
          "newText": "1.0"
        }
      ]
    }
  }
}
```

## Error Propagation

Errors propagate through the system following Rust's `Result` type:

```rust
// In prompt_runtime
pub async fn execute(&self, prompt: &ExpandedPrompt) -> Result<Trace, RuntimeError> {
    let response = self.client
        .post(&self.config.api_base)
        .json(&request)
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                RuntimeError::ProviderTimeoutError { /* ... */ }
            } else if e.status() == Some(StatusCode::UNAUTHORIZED) {
                RuntimeError::ProviderAuthError { /* ... */ }
            } else if e.status() == Some(StatusCode::TOO_MANY_REQUESTS) {
                RuntimeError::ProviderRateLimitError { /* ... */ }
            } else {
                RuntimeError::NetworkError { /* ... */ }
            }
        })?;

    Ok(trace)
}
```

!!! tip "Error Context"
    All errors carry enough context (provider name, elapsed time, configuration path) to produce actionable user-facing messages without requiring the caller to add context. This follows the "errors should be self-describing" principle.

## Logging and Tracing

All errors are logged via the `tracing` crate at appropriate severity levels:

| Error Category | Log Level | Retention |
|---------------|-----------|-----------|
| Template errors | `WARN` | Session only |
| SLM errors | `INFO` | Session only |
| Provider errors | `ERROR` | Session only |
| Config errors | `WARN` | Session only |

```rust
use tracing::{error, warn, info};

match result {
    Err(PromptDbgError::ProviderTimeoutError { provider, elapsed, .. }) => {
        error!(
            provider = %provider,
            elapsed_ms = elapsed.as_millis(),
            "Provider call timed out"
        );
    }
    Err(PromptDbgError::SlmConnectionError { url, .. }) => {
        info!(url = %url, "SLM unavailable, falling back to regex");
    }
    // ...
}
```

!!! warning "No Remote Logging"
    Error logs are written only to the local tracing subscriber (stderr or file). No error data, stack traces, or diagnostic information is ever transmitted to remote services. See the [Security Model](security.md) for details.
