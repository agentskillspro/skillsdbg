# Analysis Prompts Reference

This page documents the internal prompt engineering used by the `AnalysisClient` to communicate with LLM providers. Understanding these prompts helps when debugging analysis results or implementing custom providers.

!!! note "Internal API"
    The prompt templates described here are internal implementation details.
    They may change between versions. This documentation is provided for
    transparency and debugging purposes.

## Prompt Architecture

Each analysis operation uses a structured prompt consisting of:

1. **System prompt** -- Defines the AI's role and output format
2. **User prompt** -- Contains the specific content to analyze
3. **Response format** -- JSON schema the LLM should follow

```
System: You are a prompt analysis engine...
User: Analyze the following prompt content: [content]
Expected output: { structured JSON }
```

## IR Generation Prompt

Used by `generate_ir()` to identify structural elements in a prompt.

### System Context

```
You are a prompt structure analyzer. Your task is to identify semantic
elements in the given prompt text:

- Rules: Behavioral instructions that constrain or direct LLM output
- Conditions: Blocks whose activation depends on context variables
- Sections: Structural divisions in the prompt
- Directives: Meta-instructions about output format or behavior

For each element, provide:
- A unique ID
- The kind (rule, condition, section, directive)
- An optional human-readable label
- The exact line range (zero-based)
- Metadata: category, triggers, priority
```

### Expected Output Schema

```json
{
  "nodes": [
    {
      "id": "string",
      "kind": "rule | condition | section | directive",
      "label": "string | null",
      "start_line": 0,
      "end_line": 0,
      "category": "string | null",
      "triggers": ["string"],
      "priority": "number | null"
    }
  ],
  "confidence": 0.0,
  "warnings": ["string"]
}
```

### Considerations

- The prompt instructs the LLM to be conservative (high precision over recall)
- Explicit annotations (`@rule`, `@condition`) are always respected
- Inferred nodes are marked with `inferred: true` in metadata
- Confidence scores reflect the LLM's certainty about node boundaries

---

## Lint Prompt

Used by `lint()` to identify potential issues in the IR.

### System Context

```
You are a prompt quality analyzer. Given a structured IR representation
of a prompt, identify potential issues:

Error-level issues:
- Conflicting rules that produce contradictory instructions
- Unreachable conditions (always false based on context)
- Syntax errors in template expressions

Warning-level issues:
- Rules without explicit priority (may cause non-deterministic behavior)
- Conditions referencing undefined variables
- Redundant or overlapping rules
- Duplicate breakpoints

Info-level issues:
- Opportunities for simplification
- Suggested annotation additions
- Style improvements
```

### Expected Output Schema

```json
{
  "diagnostics": [
    {
      "message": "string",
      "start_line": 0,
      "start_col": 0,
      "end_line": 0,
      "end_col": 0,
      "severity": "error | warning | info",
      "code": "string | null"
    }
  ]
}
```

---

## Breakpoint Suggestion Prompt

Used by `suggest_breakpoints()` to identify optimal debugging locations.

### System Context

```
You are a debugging advisor for prompt engineering. Given the IR of a
prompt, suggest locations where breakpoints would be most useful for
understanding prompt execution behavior.

Prioritize locations where:
1. Conditional branches could take different paths
2. Multiple rules interact or potentially conflict
3. Variable values significantly affect output
4. Safety-critical decisions are made
5. Complex logic transitions occur

For each suggestion, provide:
- The node ID to place the breakpoint at
- A clear explanation of why this is a useful breakpoint
- A confidence score (0.0-1.0)
```

### Expected Output Schema

```json
{
  "breakpoints": [
    {
      "node_id": "string",
      "reason": "string",
      "confidence": 0.0
    }
  ]
}
```

---

## Test Generation Prompt

Used by `generate_tests()` to create test cases.

### System Context

```
You are a test case generator for prompt engineering. Given the IR
of a prompt, generate test cases that verify the correct behavior
of rules and conditions.

For each rule/condition node, generate:
- At least one POSITIVE test (input that should trigger the rule)
- At least one NEGATIVE test (input that should NOT trigger the rule)
- Edge case tests for complex conditions

Each test case should include:
- A unique ID
- The target node ID
- The test kind (positive, negative, edge)
- A specific input string
- A clear description of expected behavior
- An optional comment explaining the test's value
```

### Expected Output Schema

```json
{
  "tests": [
    {
      "id": "string",
      "target_node_id": "string",
      "kind": "positive | negative | edge",
      "input": "string",
      "expected_behavior": "string",
      "comment": "string | null"
    }
  ]
}
```

---

## Fix Suggestion Prompt

Used by `suggest_fixes()` to generate code fixes.

### System Context

```
You are a prompt repair assistant. Given the IR and a list of
diagnostics, suggest specific text edits that resolve each issue.

For each diagnostic:
- Analyze the root cause
- Propose a minimal fix (prefer small, targeted edits)
- Mark one fix as "preferred" if multiple options exist
- Ensure fixes don't introduce new issues

Each fix should include:
- A descriptive title
- The diagnostic code it addresses
- One or more text edits (line/column ranges + replacement text)
- Whether it's the preferred fix
```

### Expected Output Schema

```json
{
  "fixes": [
    {
      "title": "string",
      "diagnostic_code": "string | null",
      "edits": [
        {
          "start_line": 0,
          "start_col": 0,
          "end_line": 0,
          "end_col": 0,
          "new_text": "string"
        }
      ],
      "is_preferred": true
    }
  ]
}
```

## Response Parsing

The `AnalysisClient` handles several response scenarios:

1. **Valid JSON** -- Parsed directly into the expected type
2. **JSON in markdown code block** -- Extracted and parsed
3. **Partial JSON** -- Best-effort parsing with reduced confidence
4. **Non-JSON response** -- Results in `AnalysisError::Parse`

```rust
// Simplified response parsing logic
fn parse_response<T: DeserializeOwned>(response: &str) -> Result<T, AnalysisError> {
    // Try direct JSON parse
    if let Ok(value) = serde_json::from_str(response) {
        return Ok(value);
    }

    // Try extracting from markdown code block
    if let Some(json_block) = extract_code_block(response, "json") {
        if let Ok(value) = serde_json::from_str(json_block) {
            return Ok(value);
        }
    }

    Err(AnalysisError::Parse(
        "Failed to parse LLM response as expected JSON format".to_string()
    ))
}
```

## Customization

!!! warning "Advanced Usage"
    Modifying analysis prompts requires careful testing. Changes may affect
    the quality and consistency of analysis results.

The analysis prompts can be influenced by:

- **Temperature setting** in `AnalysisConfig` -- Lower values produce more consistent results
- **Model choice** -- Larger models generally produce more accurate analysis
- **Provider-specific formatting** -- The client adapts prompts for each provider's API format

## Related Types

- [`AnalysisClient`](analysis-client.md) -- Client that uses these prompts
- [`AnalysisProvider`](analysis-provider.md) -- Trait defining the analysis interface
- [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) -- Configuration affecting prompt behavior
