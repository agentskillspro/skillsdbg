# Test Generation

PromptDbg can automatically generate test cases for individual IR nodes in your prompt templates. Generated tests help you verify that specific sections, rules, and conditions behave as expected across different inputs and edge cases.

## How Test Generation Works

The `generate_tests` method analyzes a specific IR node and produces test cases that exercise its behavior:

```rust
let ir = client.generate_ir(&source).await?;
let tests = client.generate_tests(&ir, "rule_greeting_3").await?;
```

The SLM examines the node's type, content, conditions, and relationships to other nodes, then generates tests that cover:

- **Expected behavior** (positive cases)
- **Boundary conditions** (edge cases)
- **Failure modes** (negative cases)

## GeneratedTestCase Structure

Each generated test case contains:

```rust
pub struct GeneratedTestCase {
    pub id: String,                 // Unique test identifier
    pub target_node_id: String,     // The IR node being tested
    pub kind: TestKind,             // Positive, Negative, or Edge
    pub input: serde_json::Value,   // Context variables for the test
    pub expected_behavior: String,  // What the test verifies
    pub comment: String,            // Explanation of why this test matters
}
```

| Field | Description |
|-------|-------------|
| `id` | A unique identifier for the test (e.g., `"test_rule_greeting_3_pos_1"`) |
| `target_node_id` | The IR node ID this test targets |
| `kind` | The category of test: `Positive`, `Negative`, or `Edge` |
| `input` | A JSON object representing the context variables to render with |
| `expected_behavior` | A description of what should happen (rendered output, branch taken, etc.) |
| `comment` | Why this test case is important for coverage |

## Test Kinds

### Positive Tests

Positive tests verify that a node behaves correctly under normal, expected conditions.

```json
{
  "id": "test_cond_is_premium_5_pos_1",
  "target_node_id": "cond_is_premium_5",
  "kind": "Positive",
  "input": {
    "user": { "is_premium": true, "name": "Alice" }
  },
  "expected_behavior": "Branch body is rendered; output contains 'advanced features'",
  "comment": "Verifies premium content is shown for premium users"
}
```

### Negative Tests

Negative tests verify that a node correctly handles invalid, missing, or explicitly-excluded inputs.

```json
{
  "id": "test_cond_is_premium_5_neg_1",
  "target_node_id": "cond_is_premium_5",
  "kind": "Negative",
  "input": {
    "user": { "is_premium": false, "name": "Bob" }
  },
  "expected_behavior": "Branch body is NOT rendered; output does not contain 'advanced features'",
  "comment": "Verifies premium content is hidden for non-premium users"
}
```

### Edge Case Tests

Edge tests exercise boundary conditions, unusual inputs, and corner cases.

```json
{
  "id": "test_cond_is_premium_5_edge_1",
  "target_node_id": "cond_is_premium_5",
  "kind": "Edge",
  "input": {
    "user": { "name": "Charlie" }
  },
  "expected_behavior": "Branch body is NOT rendered; missing 'is_premium' field treated as false",
  "comment": "Verifies behavior when the condition variable is missing entirely"
}
```

!!! info "Edge Case Coverage"
    The SLM generates edge cases based on the variable types and conditions in your template. Common edge cases include: missing variables, empty strings, null values, extremely long inputs, and special characters.

## Generating Tests for Specific Nodes

### Via CLI

```bash
# Generate tests for a specific node by ID
promptdbg test generate my-prompt.prompt.rtpl --node rule_greeting_3

# Generate tests for all nodes in a file
promptdbg test generate my-prompt.prompt.rtpl --all

# Generate only edge case tests
promptdbg test generate my-prompt.prompt.rtpl --node cond_is_premium_5 --kind edge

# Output tests as JSON
promptdbg test generate my-prompt.prompt.rtpl --node rule_greeting_3 --format json

# Save generated tests to a file
promptdbg test generate my-prompt.prompt.rtpl --all --output tests/my-prompt.tests.json
```

### Via Editor

In VS Code, you can generate tests from the IR Explorer:

1. Open the **IR Explorer** panel.
2. Right-click on a node.
3. Select **"Generate Tests for Node"**.
4. Tests appear in the **Test Explorer** sidebar.

## Running Generated Tests

Once tests are generated, run them against your template:

=== "Run all tests"

    ```bash
    promptdbg test run tests/my-prompt.tests.json
    ```

    Output:

    ```
    Running 6 tests for my-prompt.prompt.rtpl...

      PASS  test_cond_is_premium_5_pos_1 - Branch rendered for premium user
      PASS  test_cond_is_premium_5_neg_1 - Branch hidden for non-premium user
      PASS  test_cond_is_premium_5_edge_1 - Missing variable handled correctly
      PASS  test_rule_greeting_3_pos_1 - Greeting rule produces expected output
      FAIL  test_rule_greeting_3_neg_1 - Empty name not handled gracefully
      PASS  test_rule_greeting_3_edge_1 - Special characters in name preserved

    Results: 5 passed, 1 failed, 0 skipped
    ```

=== "Run specific kind"

    ```bash
    # Run only edge case tests
    promptdbg test run tests/my-prompt.tests.json --kind edge
    ```

=== "Run with verbose output"

    ```bash
    # Show full rendered output for each test
    promptdbg test run tests/my-prompt.tests.json --verbose
    ```

    Output:

    ```
    test_cond_is_premium_5_pos_1 [Positive]
      Input: {"user": {"is_premium": true, "name": "Alice"}}
      Rendered: "Hello, Alice! You have access to advanced features."
      Expected: Branch body is rendered; output contains 'advanced features'
      Result: PASS
    ```

## Interpreting Results

### Pass

The rendered output matches the `expected_behavior` description. The node behaves correctly for this input.

### Fail

The rendered output does not match expectations. This indicates either:

- A genuine bug in your template logic
- An overly strict expectation from the test generator (in which case, update or discard the test)

!!! tip "Handling False Positives"
    Generated tests are heuristic-based. If a test fails but the behavior is actually correct, you can:

    - Update the `expected_behavior` to match actual behavior
    - Remove the test case
    - Add a `// @suppress` annotation to the relevant node

### Skip

A test is skipped when its required variables cannot be resolved or when the test targets a node that no longer exists in the IR (e.g., after a refactor).

## Test File Format

Generated tests are stored as JSON arrays:

```json
[
  {
    "id": "test_rule_greeting_3_pos_1",
    "target_node_id": "rule_greeting_3",
    "kind": "Positive",
    "input": { "user": { "name": "Alice" } },
    "expected_behavior": "Output contains personalized greeting with user's name",
    "comment": "Basic positive case: user name is interpolated correctly"
  },
  {
    "id": "test_rule_greeting_3_edge_1",
    "target_node_id": "rule_greeting_3",
    "kind": "Edge",
    "input": { "user": { "name": "" } },
    "expected_behavior": "Output handles empty name gracefully (no trailing space or empty interpolation)",
    "comment": "Edge case: empty string for required variable"
  }
]
```

## CI Integration

Run generated tests as part of your CI pipeline:

```yaml
# .github/workflows/prompt-tests.yml
- name: Run prompt tests
  run: |
    promptdbg test run tests/ --format junit --output test-results.xml

- name: Upload results
  uses: actions/upload-artifact@v3
  with:
    name: prompt-test-results
    path: test-results.xml
```

## Next Steps

- [IR Generation](ir-generation.md) -- Understand node IDs used as test targets
- [Breakpoint Suggestions](breakpoint-suggestions.md) -- Set breakpoints on nodes that fail tests
- [Lint Rules](lint-rules.md) -- Diagnostics that tests can help verify
