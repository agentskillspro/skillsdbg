# prompt_tests

The `prompt_tests` crate provides test utilities, fixture loading, and regression test suites for the PromptDbg workspace. It is a development-only dependency used for testing other crates.

## Overview

This crate provides:

- **Test Utilities** -- Helper functions for loading test fixtures and expected outputs
- **Stability Suites** -- IR stability tests ensuring consistent parsing
- **Regression Suites** -- Template and runtime trace regression tests

## Test Utilities

### load_fixture()

Load a test fixture file from the `fixtures/` directory.

#### Signature

```rust
pub fn load_fixture(name: &str) -> String
```

#### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `name` | `&str` | Relative path within the `fixtures/` directory |

#### Returns

`String` -- The file contents as a string.

#### Panics

Panics if the fixture file does not exist (test failure).

#### Example

```rust
use prompt_tests::load_fixture;

#[test]
fn test_simple_prompt_parsing() {
    let content = load_fixture("simple.prompt");
    assert!(content.contains("You are a helpful assistant"));
}

#[test]
fn test_complex_template() {
    let content = load_fixture("templates/complex-conditionals.prompt");
    // Test parsing/rendering of the complex template
}
```

#### Fixture Directory Structure

```
fixtures/
  simple.prompt
  annotated.prompt
  multi-rule.prompt
  templates/
    basic-variables.prompt
    conditionals.prompt
    complex-conditionals.prompt
    loops.prompt
    nested-loops.prompt
  contexts/
    admin-context.json
    user-context.json
    empty-context.json
  expected/
    simple-ir.json
    annotated-ir.json
    multi-rule-ir.json
```

---

### load_expected_json()

Load an expected JSON output file for comparison in snapshot tests.

#### Signature

```rust
pub fn load_expected_json<T: DeserializeOwned>(name: &str) -> T
```

#### Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `name` | `&str` | Relative path within the `fixtures/expected/` directory |

#### Returns

`T` -- The deserialized JSON value.

#### Panics

Panics if the file does not exist or cannot be deserialized.

#### Example

```rust
use prompt_tests::load_expected_json;
use prompt_ir::PromptIR;

#[test]
fn test_ir_matches_expected() {
    let expected: PromptIR = load_expected_json("simple-ir.json");
    let actual = generate_ir_from_fixture("simple.prompt");

    assert_eq!(actual.nodes.len(), expected.nodes.len());
    for (a, e) in actual.nodes.iter().zip(expected.nodes.iter()) {
        assert_eq!(a.kind, e.kind);
        assert_eq!(a.id, e.id);
    }
}
```

---

## Test Suites

### ir_stability

Tests that IR generation produces stable, consistent results across runs.

#### Purpose

Ensures that:

- The same prompt content always produces the same IR structure
- Node IDs are deterministic
- Line ranges are accurate
- Annotations are correctly mapped to IR nodes

#### Usage

```rust
use prompt_tests::ir_stability;

#[test]
fn test_ir_stability_simple() {
    ir_stability::assert_stable("simple.prompt");
}

#[test]
fn test_ir_stability_annotated() {
    ir_stability::assert_stable("annotated.prompt");
}

#[test]
fn test_ir_stability_multi_rule() {
    ir_stability::assert_stable("multi-rule.prompt");
}
```

#### What It Tests

```rust
/// Runs IR generation twice and compares results
pub fn assert_stable(fixture_name: &str) {
    let content = load_fixture(fixture_name);

    let ir1 = generate_ir(&content);
    let ir2 = generate_ir(&content);

    assert_eq!(ir1.nodes.len(), ir2.nodes.len(), "Node count mismatch");
    for (n1, n2) in ir1.nodes.iter().zip(ir2.nodes.iter()) {
        assert_eq!(n1.id, n2.id, "Node ID mismatch");
        assert_eq!(n1.kind, n2.kind, "Node kind mismatch");
        assert_eq!(n1.range, n2.range, "Node range mismatch");
    }
}
```

---

### template_regression

Tests that template rendering produces expected output for known inputs.

#### Purpose

Ensures that:

- Variable substitution works correctly
- Conditional branches evaluate correctly
- Loops expand correctly
- Annotations are preserved or stripped appropriately
- Edge cases (empty collections, missing variables) behave correctly

#### Usage

```rust
use prompt_tests::template_regression;

#[test]
fn test_basic_variables() {
    template_regression::assert_render(
        "templates/basic-variables.prompt",
        "contexts/user-context.json",
        "expected/basic-variables-output.txt",
    );
}

#[test]
fn test_conditionals() {
    template_regression::assert_render(
        "templates/conditionals.prompt",
        "contexts/admin-context.json",
        "expected/conditionals-admin-output.txt",
    );
}
```

#### What It Tests

```rust
/// Renders a template with a context and compares to expected output
pub fn assert_render(
    template_fixture: &str,
    context_fixture: &str,
    expected_fixture: &str,
) {
    let template = load_fixture(template_fixture);
    let context: serde_json::Value = load_expected_json(context_fixture);
    let expected = load_fixture(expected_fixture);

    let result = prompt_template::render(&template, &context).unwrap();
    assert_eq!(
        result.output.trim(),
        expected.trim(),
        "Render output mismatch for {} with {}",
        template_fixture,
        context_fixture
    );
}
```

---

### runtime_trace

Tests that runtime execution produces expected trace structures.

#### Purpose

Ensures that:

- Trace steps are produced in the correct order
- Rules are correctly identified as used/considered
- Breakpoints are hit at the right locations
- Template-only mode produces correct traces
- Error conditions produce appropriate trace entries

#### Usage

```rust
use prompt_tests::runtime_trace;

#[test]
fn test_simple_execution_trace() {
    runtime_trace::assert_trace_structure(
        "simple.prompt",
        "contexts/user-context.json",
        &[TraceStepKind::Plan, TraceStepKind::Execution, TraceStepKind::Summary],
    );
}

#[test]
fn test_breakpoint_trace() {
    runtime_trace::assert_breakpoint_hit(
        "annotated.prompt",
        "contexts/admin-context.json",
        10, // expected breakpoint line
    );
}

#[test]
fn test_template_only_trace() {
    runtime_trace::assert_template_only(
        "templates/complex-conditionals.prompt",
        "contexts/admin-context.json",
    );
}
```

#### What It Tests

```rust
/// Verifies trace step sequence matches expected
pub fn assert_trace_structure(
    prompt_fixture: &str,
    context_fixture: &str,
    expected_steps: &[TraceStepKind],
) {
    let content = load_fixture(prompt_fixture);
    let context: serde_json::Value = load_expected_json(context_fixture);
    let ir = generate_ir(&content);

    let debug_config = DebugConfig {
        context,
        breakpoints: vec![],
        template_only: true,
        stop_on_entry: false,
    };

    let trace = execute(&content, &ir, &mock_provider(), &debug_config)
        .block_on()
        .unwrap();

    let actual_steps: Vec<TraceStepKind> = trace.steps.iter()
        .map(|s| s.kind)
        .collect();

    assert_eq!(actual_steps, expected_steps,
        "Trace structure mismatch for {}", prompt_fixture);
}
```

## Writing New Tests

### Adding a Fixture

1. Create the prompt file in `fixtures/`:

```
fixtures/my-new-test.prompt
```

2. Create the expected context (if needed):

```json
// fixtures/contexts/my-test-context.json
{
    "user": "test",
    "mode": "debug"
}
```

3. Create the expected output:

```
// fixtures/expected/my-new-test-output.txt
Expected rendered output here
```

4. Write the test:

```rust
#[test]
fn test_my_new_feature() {
    let content = load_fixture("my-new-test.prompt");
    let context: Value = load_expected_json("contexts/my-test-context.json");

    let result = render(&content, &context).unwrap();
    let expected = load_fixture("expected/my-new-test-output.txt");
    assert_eq!(result.output.trim(), expected.trim());
}
```

### Updating Expected Outputs

When intentional changes alter test outputs, update fixtures:

```bash
# Run with UPDATE_FIXTURES=1 to overwrite expected outputs
UPDATE_FIXTURES=1 cargo test -p prompt_tests
```

!!! warning "Snapshot Updates"
    Always review fixture changes carefully before committing.
    Accidental snapshot updates can mask regressions.

## Running Tests

```bash
# Run all test suites
cargo test -p prompt_tests

# Run only IR stability tests
cargo test -p prompt_tests ir_stability

# Run only template regression tests
cargo test -p prompt_tests template_regression

# Run only runtime trace tests
cargo test -p prompt_tests runtime_trace

# Run with verbose output
cargo test -p prompt_tests -- --nocapture
```

## Dependencies

- `prompt_ir` -- All shared types
- `prompt_template` -- Template rendering under test
- `prompt_slm` -- Analysis under test (with mock provider)
- `prompt_runtime` -- Runtime execution under test
- `prompt_config` -- Configuration under test
- `serde_json` -- Test fixture parsing
- `tokio` -- Async test runtime

## Related Types

- [`PromptIR`](../prompt_ir/prompt-ir.md) -- IR type tested by stability suite
- [`RenderResult`](../prompt_template/render-result.md) -- Rendering output tested by regression suite
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Trace tested by runtime suite
- [`GeneratedTestCase`](../prompt_ir/test-case.md) -- AI-generated tests (distinct from these test utilities)
