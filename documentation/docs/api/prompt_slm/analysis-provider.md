# AnalysisProvider Trait

The `AnalysisProvider` trait defines the interface for AI-powered prompt analysis. It is the primary abstraction for all analysis operations, allowing different backends to be used interchangeably.

## Definition

```rust
#[async_trait]
pub trait AnalysisProvider: Send + Sync {
    async fn generate_ir(
        &self,
        uri: &str,
        content: &str,
    ) -> Result<PromptIR, AnalysisError>;

    async fn lint(
        &self,
        ir: &PromptIR,
    ) -> Result<Vec<PromptDiagnostic>, AnalysisError>;

    async fn suggest_breakpoints(
        &self,
        ir: &PromptIR,
    ) -> Result<Vec<SuggestedBreakpoint>, AnalysisError>;

    async fn generate_tests(
        &self,
        ir: &PromptIR,
    ) -> Result<Vec<GeneratedTestCase>, AnalysisError>;

    async fn suggest_fixes(
        &self,
        ir: &PromptIR,
        diagnostics: &[PromptDiagnostic],
    ) -> Result<Vec<SuggestedFix>, AnalysisError>;
}
```

## Methods

### `generate_ir`

Analyze prompt content and generate a structured intermediate representation.

```rust
async fn generate_ir(
    &self,
    uri: &str,
    content: &str,
) -> Result<PromptIR, AnalysisError>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `uri` | `&str` | Document URI identifying the source |
| `content` | `&str` | The raw prompt text to analyze |

**Returns:** `Result<PromptIR, AnalysisError>` -- The generated IR with identified rules, conditions, and sections.

**Behavior:**

1. Sends the prompt content to the LLM with a structured analysis prompt
2. Parses the LLM response into IR nodes
3. Assigns IDs, kinds, labels, and ranges to each identified node
4. Returns the complete IR with metadata about parse confidence

**Example:**

```rust
let ir = provider.generate_ir(
    "file:///prompts/system.prompt",
    &std::fs::read_to_string("prompts/system.prompt")?,
).await?;

println!("Generated {} nodes with confidence {:.0}%",
    ir.nodes.len(),
    ir.meta.as_ref().map(|m| m.confidence * 100.0).unwrap_or(0.0)
);
```

---

### `lint`

Analyze an IR for potential issues and produce diagnostics.

```rust
async fn lint(
    &self,
    ir: &PromptIR,
) -> Result<Vec<PromptDiagnostic>, AnalysisError>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `ir` | `&PromptIR` | The intermediate representation to lint |

**Returns:** `Result<Vec<PromptDiagnostic>, AnalysisError>` -- A list of diagnostics (errors, warnings, and info).

**Checks performed:**

- Conflicting rules that may produce inconsistent behavior
- Unreachable conditions (always true/false)
- Missing variable references
- Redundant or overlapping rules
- Style and clarity issues

**Example:**

```rust
let diagnostics = provider.lint(&ir).await?;

let errors: Vec<_> = diagnostics.iter()
    .filter(|d| d.severity == DiagnosticSeverity::Error)
    .collect();

if !errors.is_empty() {
    eprintln!("Found {} errors:", errors.len());
    for err in &errors {
        eprintln!("  Line {}: {} [{}]",
            err.range.start_line,
            err.message,
            err.code.as_deref().unwrap_or("--")
        );
    }
}
```

---

### `suggest_breakpoints`

Analyze an IR and suggest optimal breakpoint locations for debugging.

```rust
async fn suggest_breakpoints(
    &self,
    ir: &PromptIR,
) -> Result<Vec<SuggestedBreakpoint>, AnalysisError>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `ir` | `&PromptIR` | The intermediate representation to analyze |

**Returns:** `Result<Vec<SuggestedBreakpoint>, AnalysisError>` -- Suggested breakpoint locations with confidence scores and reasons.

**Suggestion criteria:**

- Conditional branch points
- Rule interaction points
- Variable-dependent behavior changes
- Safety-critical sections

**Example:**

```rust
let suggestions = provider.suggest_breakpoints(&ir).await?;

for suggestion in suggestions.iter().filter(|s| s.confidence > 0.8) {
    println!("Breakpoint at '{}': {} (confidence: {:.0}%)",
        suggestion.node_id,
        suggestion.reason,
        suggestion.confidence * 100.0
    );
}
```

---

### `generate_tests`

Generate test cases that exercise the rules and conditions in the IR.

```rust
async fn generate_tests(
    &self,
    ir: &PromptIR,
) -> Result<Vec<GeneratedTestCase>, AnalysisError>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `ir` | `&PromptIR` | The intermediate representation to generate tests for |

**Returns:** `Result<Vec<GeneratedTestCase>, AnalysisError>` -- Generated test cases covering positive, negative, and edge cases.

**Test generation strategy:**

- At least one positive test per rule (verifying it activates correctly)
- At least one negative test per safety rule (verifying it blocks correctly)
- Edge case tests for conditions with thresholds or complex logic
- Interaction tests for rules that may conflict

**Example:**

```rust
let tests = provider.generate_tests(&ir).await?;

println!("Generated {} tests:", tests.len());
for test in &tests {
    println!("  [{:?}] {} -> {}",
        test.kind,
        test.id,
        test.expected_behavior
    );
}
```

---

### `suggest_fixes`

Given diagnostics, suggest code fixes that resolve the issues.

```rust
async fn suggest_fixes(
    &self,
    ir: &PromptIR,
    diagnostics: &[PromptDiagnostic],
) -> Result<Vec<SuggestedFix>, AnalysisError>;
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `ir` | `&PromptIR` | The intermediate representation providing context |
| `diagnostics` | `&[PromptDiagnostic]` | The diagnostics to generate fixes for |

**Returns:** `Result<Vec<SuggestedFix>, AnalysisError>` -- Suggested fixes with text edits.

**Example:**

```rust
let diagnostics = provider.lint(&ir).await?;
let fixes = provider.suggest_fixes(&ir, &diagnostics).await?;

for fix in &fixes {
    println!("Fix: {} ({})", fix.title, if fix.is_preferred { "preferred" } else { "alternative" });
    for edit in &fix.edits {
        println!("  Replace lines {}-{} with: {}",
            edit.start_line, edit.end_line, edit.new_text
        );
    }
}
```

## Implementing a Custom Provider

You can implement `AnalysisProvider` for custom backends (e.g., local models, mock providers for testing):

```rust
use prompt_slm::{AnalysisProvider, AnalysisError};
use prompt_ir::*;

struct MockProvider;

#[async_trait]
impl AnalysisProvider for MockProvider {
    async fn generate_ir(&self, uri: &str, content: &str) -> Result<PromptIR, AnalysisError> {
        // Return a minimal IR for testing
        Ok(PromptIR {
            uri: uri.to_string(),
            version: 1,
            nodes: vec![],
            meta: Some(IRMeta {
                parser_version: "mock-1.0".to_string(),
                confidence: 1.0,
                engine: "mock".to_string(),
                warnings: vec![],
            }),
        })
    }

    async fn lint(&self, _ir: &PromptIR) -> Result<Vec<PromptDiagnostic>, AnalysisError> {
        Ok(vec![])
    }

    async fn suggest_breakpoints(&self, _ir: &PromptIR) -> Result<Vec<SuggestedBreakpoint>, AnalysisError> {
        Ok(vec![])
    }

    async fn generate_tests(&self, _ir: &PromptIR) -> Result<Vec<GeneratedTestCase>, AnalysisError> {
        Ok(vec![])
    }

    async fn suggest_fixes(&self, _ir: &PromptIR, _diagnostics: &[PromptDiagnostic]) -> Result<Vec<SuggestedFix>, AnalysisError> {
        Ok(vec![])
    }
}
```

## Related Types

- [`AnalysisClient`](analysis-client.md) -- Concrete implementation of this trait
- [`AnalysisConfig`](../prompt_ir/provider-config.md#analysisconfig) -- Configuration for the provider
- [`PromptIR`](../prompt_ir/prompt-ir.md) -- Input/output IR type
- [`PromptDiagnostic`](../prompt_ir/diagnostics.md) -- Diagnostic output type
- [`SuggestedBreakpoint`](../prompt_ir/suggested-breakpoint.md) -- Breakpoint suggestion type
- [`GeneratedTestCase`](../prompt_ir/test-case.md) -- Test case output type
- [`SuggestedFix`](suggested-fix.md) -- Fix suggestion type
