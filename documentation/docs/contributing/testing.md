---
icon: material/test-tube
---

# Testing

PromptDbg maintains comprehensive test coverage across all crates. This guide covers how to run tests, write new tests, and measure coverage.

---

## Running Tests

### All tests

```bash
cargo test
```

### Specific crate

```bash
cargo test -p prompt_template
cargo test -p prompt_lsp
cargo test -p prompt_runtime
cargo test -p prompt_dap
cargo test -p prompt_ir
cargo test -p prompt_slm
cargo test -p prompt_config
```

### With output (for debugging)

```bash
cargo test -- --nocapture
```

### Single test by name

```bash
cargo test test_template_renders_variable
```

---

## Unit Tests

Each crate contains its own unit tests within the source files using Rust's built-in `#[cfg(test)]` module pattern.

### Test organization

| Crate | Key test areas |
|-------|----------------|
| `prompt_ir` | Data model serialization, IR node construction |
| `prompt_template` | Rendering, branch evaluation, variable resolution |
| `prompt_slm` | IR generation, lint rules, test generation |
| `prompt_runtime` | Provider execution, trace collection, error surfaces |
| `prompt_lsp` | Document symbols, semantic tokens, diagnostics |
| `prompt_dap` | Breakpoints, stepping, variable inspection |
| `prompt_config` | Resolution precedence, validation, defaults |

### Example: Unit test pattern

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_renders_variable() {
        let template = "Hello {{ name }}";
        let ctx = json!({ "name": "World" });
        let result = render(template, &ctx).unwrap();
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_template_error_on_missing_variable() {
        let template = "Hello {{ name }}";
        let ctx = json!({});
        let result = render(template, &ctx);
        assert!(matches!(result, Err(TemplateError::MissingVariable(_))));
    }

    #[test]
    fn test_template_preserves_whitespace() {
        let template = "Line 1\n  Line 2\nLine 3";
        let ctx = json!({});
        let result = render(template, &ctx).unwrap();
        assert_eq!(result, "Line 1\n  Line 2\nLine 3");
    }
}
```

---

## Integration Tests

Integration tests live in the top-level `tests/` directory and verify cross-crate behavior.

### Running integration tests

```bash
cargo test --test integration
```

### What integration tests cover

- Template rendering through the full pipeline (parse, evaluate, render)
- LSP request/response flows (initialize, diagnostics, symbols)
- DAP session lifecycle (launch, breakpoints, stepping, terminate)
- Runtime trace mapping back to IR nodes
- Provider adapter contract compliance
- Configuration resolution across multiple sources

### Example: Integration test

```rust
// tests/integration.rs

#[test]
fn test_full_render_pipeline() {
    let template = include_str!("fixtures/greeting.prompt.rtpl");
    let context = json!({ "user_name": "Alice", "tone": "formal" });

    let rendered = prompt_template::render(template, &context).unwrap();
    let ir = prompt_slm::generate_ir(&rendered).unwrap();

    assert!(!ir.nodes.is_empty());
    assert!(ir.nodes.iter().any(|n| n.rule_id.contains("GREETING")));
}

#[test]
fn test_dap_breakpoint_hit() {
    let session = DapSession::new_test();
    session.launch("fixtures/debug.prompt.rtpl", json!({})).unwrap();
    session.set_breakpoint(5).unwrap();
    session.continue_execution().unwrap();

    let stopped = session.wait_for_stop();
    assert_eq!(stopped.line, 5);
    assert_eq!(stopped.reason, StopReason::Breakpoint);
}
```

---

## Test Coverage

### Coverage target

!!! info "Coverage goal"

    We target **80%+ code coverage** on core logic. Coverage reports are generated on every CI run and reviewed during pull requests.

### Running coverage locally

Install and run `cargo-tarpaulin`:

```bash
# Install tarpaulin (one-time)
cargo install cargo-tarpaulin

# Generate HTML coverage report
cargo tarpaulin --out Html

# Generate and open the report
cargo tarpaulin --out Html && open tarpaulin-report.html
```

### Coverage output formats

| Format | Command | Use case |
|--------|---------|----------|
| HTML | `--out Html` | Local review with line-by-line highlighting |
| Lcov | `--out Lcov` | CI integration, coverage services |
| JSON | `--out Json` | Programmatic analysis |
| XML | `--out Xml` | IDE integration |

### Excluding from coverage

Use `#[cfg(not(tarpaulin_include))]` for code that should not count toward coverage (e.g., generated code, CLI entry points):

```rust
#[cfg(not(tarpaulin_include))]
fn main() {
    // Entry point -- tested via integration tests
}
```

---

## Writing Tests

### Assertion style

Prefer specific assertions over generic ones:

```rust
// Good: specific assertion with clear failure message
assert_eq!(result.nodes.len(), 3, "expected 3 IR nodes for greeting template");

// Good: pattern matching for error variants
assert!(matches!(result, Err(TemplateError::MissingVariable(ref v)) if v == "name"));

// Avoid: generic assertions without context
assert!(result.is_ok());  // What was the error?
assert!(result.is_some()); // What was expected?
```

### Test naming conventions

Use descriptive names that document the behavior being tested:

```rust
// Pattern: test_<unit>_<scenario>_<expected_outcome>

#[test]
fn test_render_with_nested_variables_expands_all() { ... }

#[test]
fn test_render_with_missing_variable_returns_error() { ... }

#[test]
fn test_breakpoint_on_rule_line_triggers_stop() { ... }

#[test]
fn test_config_resolution_prefers_workspace_over_default() { ... }
```

### Async tests

For async code, use `#[tokio::test]`:

```rust
#[tokio::test]
async fn test_provider_timeout_returns_error() {
    let provider = MockProvider::with_delay(Duration::from_secs(30));
    let config = ProviderConfig::with_timeout(Duration::from_secs(1));

    let result = execute_prompt(&provider, &config, "test prompt").await;

    assert!(matches!(result, Err(RuntimeError::Timeout(_))));
}
```

---

## Test Fixtures and Helpers

### Fixture files

Test fixture files live in `tests/fixtures/` and contain sample templates, configurations, and expected outputs:

```
tests/
├── fixtures/
│   ├── greeting.prompt.rtpl      # Simple template with variables
│   ├── conditional.prompt.rtpl   # Template with conditionals
│   ├── complex.prompt.rtpl       # Multi-rule template
│   ├── contexts/
│   │   ├── basic.json            # Simple context values
│   │   └── nested.json           # Nested object context
│   └── expected/
│       ├── greeting_output.txt   # Expected render output
│       └── complex_ir.json       # Expected IR structure
└── integration.rs
```

### Test helpers

Common test utilities are available in the `prompt_tests` crate:

```rust
use prompt_tests::{fixture_path, load_fixture, assert_ir_matches};

#[test]
fn test_complex_template_produces_expected_ir() {
    let template = load_fixture("complex.prompt.rtpl");
    let expected_ir = load_fixture("expected/complex_ir.json");

    let ir = generate_ir(&template).unwrap();

    assert_ir_matches(&ir, &expected_ir);
}
```

### Mock providers

For tests that need provider responses without network calls:

```rust
use prompt_tests::mocks::MockProvider;

#[tokio::test]
async fn test_runtime_collects_trace() {
    let provider = MockProvider::new()
        .with_response("Hello! How can I help?")
        .with_latency(Duration::from_millis(50));

    let trace = execute_with_trace(&provider, "Say hello").await.unwrap();

    assert_eq!(trace.events.len(), 3); // request, response, complete
    assert!(trace.duration >= Duration::from_millis(50));
}
```

!!! tip "Deterministic tests"

    Always use mock providers in unit tests to ensure deterministic results. Reserve real provider calls for manual integration testing only.
