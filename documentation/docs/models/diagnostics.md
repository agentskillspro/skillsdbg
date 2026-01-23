# Diagnostics

The diagnostics model defines how PromptDbg reports errors, warnings, and suggestions to users. It includes diagnostic messages with source locations, severity levels, and automated fix suggestions compatible with the Language Server Protocol (LSP).

## Rust Type Definitions

```rust
/// A diagnostic message attached to a source location.
pub struct PromptDiagnostic {
    /// Human-readable diagnostic message
    message: String,
    /// Source location in the prompt file
    range: TextRange,
    /// Severity level of the diagnostic
    severity: DiagnosticSeverity,
    /// Machine-readable diagnostic code (e.g., "PD001")
    code: Option<String>,
}

/// Severity classification for diagnostics.
pub enum DiagnosticSeverity {
    /// Critical issue that prevents analysis
    Error,
    /// Potential problem that may affect results
    Warning,
    /// Informational note or suggestion
    Info,
}

/// An automated fix suggestion for a diagnostic.
pub struct SuggestedFix {
    /// Human-readable title describing the fix
    title: String,
    /// The diagnostic code this fix addresses
    diagnostic_code: String,
    /// Ordered list of text edits to apply
    edits: Vec<TextEdit>,
    /// Whether this is the preferred/recommended fix
    is_preferred: bool,
}

/// A single text edit operation.
pub struct TextEdit {
    /// Starting line of the edit region (0-indexed)
    start_line: u32,
    /// Starting column of the edit region (0-indexed)
    start_col: u32,
    /// Ending line of the edit region (0-indexed)
    end_line: u32,
    /// Ending column of the edit region (0-indexed)
    end_col: u32,
    /// Replacement text (empty string for deletion)
    new_text: String,
}

/// Shared text range type (same as in PromptIR).
pub struct TextRange {
    start_line: u32,
    start_col: u32,
    end_line: u32,
    end_col: u32,
}
```

## Field Descriptions

### PromptDiagnostic

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `message` | `String` | Yes | Human-readable diagnostic text |
| `range` | `TextRange` | Yes | Source location of the issue |
| `severity` | `DiagnosticSeverity` | Yes | Error, Warning, or Info |
| `code` | `Option<String>` | No | Machine-readable code (e.g., `PD001`) |

### DiagnosticSeverity

| Variant | LSP Value | Description | Example |
|---------|-----------|-------------|---------|
| `Error` | `1` | Blocks analysis or indicates invalid syntax | Missing closing directive |
| `Warning` | `2` | May cause unexpected behavior | Unreachable rule |
| `Info` | `4` | Suggestion or informational note | Unused condition |

### SuggestedFix

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `title` | `String` | Yes | Human-readable fix description |
| `diagnostic_code` | `String` | Yes | Code of the diagnostic being fixed |
| `edits` | `Vec<TextEdit>` | Yes | Text edits to apply (ordered) |
| `is_preferred` | `bool` | Yes | Whether this is the recommended fix |

### TextEdit

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `start_line` | `u32` | Yes | Edit region start line (0-indexed) |
| `start_col` | `u32` | Yes | Edit region start column (0-indexed) |
| `end_line` | `u32` | Yes | Edit region end line (0-indexed) |
| `end_col` | `u32` | Yes | Edit region end column (0-indexed) |
| `new_text` | `String` | Yes | Replacement text |

## Diagnostic Codes

PromptDbg uses a structured code system for diagnostics:

| Code | Severity | Description |
|------|----------|-------------|
| `PD001` | Error | Invalid syntax in prompt file |
| `PD002` | Error | Unresolved condition reference |
| `PD003` | Error | Circular dependency between nodes |
| `PD004` | Warning | Unreachable rule (shadowed by higher priority) |
| `PD005` | Warning | Condition always evaluates to false |
| `PD006` | Warning | Duplicate rule definition |
| `PD007` | Info | Unused condition node |
| `PD008` | Info | Rule could be simplified |
| `PD009` | Info | Consider adding explicit breakpoint |
| `PD010` | Warning | Ambiguous trigger pattern |

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PromptDiagnostic",
  "type": "object",
  "required": ["message", "range", "severity"],
  "properties": {
    "message": { "type": "string" },
    "range": { "$ref": "#/definitions/TextRange" },
    "severity": { "enum": ["error", "warning", "info"] },
    "code": { "type": "string", "pattern": "^PD\\d{3}$" }
  },
  "definitions": {
    "TextRange": {
      "type": "object",
      "required": ["start_line", "start_col", "end_line", "end_col"],
      "properties": {
        "start_line": { "type": "integer", "minimum": 0 },
        "start_col": { "type": "integer", "minimum": 0 },
        "end_line": { "type": "integer", "minimum": 0 },
        "end_col": { "type": "integer", "minimum": 0 }
      }
    },
    "SuggestedFix": {
      "type": "object",
      "required": ["title", "diagnostic_code", "edits", "is_preferred"],
      "properties": {
        "title": { "type": "string" },
        "diagnostic_code": { "type": "string" },
        "edits": {
          "type": "array",
          "items": { "$ref": "#/definitions/TextEdit" }
        },
        "is_preferred": { "type": "boolean" }
      }
    },
    "TextEdit": {
      "type": "object",
      "required": ["start_line", "start_col", "end_line", "end_col", "new_text"],
      "properties": {
        "start_line": { "type": "integer", "minimum": 0 },
        "start_col": { "type": "integer", "minimum": 0 },
        "end_line": { "type": "integer", "minimum": 0 },
        "end_col": { "type": "integer", "minimum": 0 },
        "new_text": { "type": "string" }
      }
    }
  }
}
```

## Example JSON

### Single Diagnostic (Error)

```json
{
  "message": "Unresolved condition reference: 'node_099' does not exist in the IR",
  "range": {
    "start_line": 12,
    "start_col": 4,
    "end_line": 12,
    "end_col": 38
  },
  "severity": "error",
  "code": "PD002"
}
```

### Single Diagnostic (Warning)

```json
{
  "message": "Rule 'format_output' is unreachable: shadowed by higher-priority rule 'safety_check' on line 5",
  "range": {
    "start_line": 18,
    "start_col": 0,
    "end_line": 20,
    "end_col": 15
  },
  "severity": "warning",
  "code": "PD004"
}
```

### Single Diagnostic (Info)

```json
{
  "message": "Condition 'is_premium_user' is defined but never referenced by any rule",
  "range": {
    "start_line": 8,
    "start_col": 0,
    "end_line": 8,
    "end_col": 30
  },
  "severity": "info",
  "code": "PD007"
}
```

### Diagnostics List

```json
[
  {
    "message": "Invalid syntax: expected closing '@end' directive",
    "range": {
      "start_line": 3,
      "start_col": 0,
      "end_line": 3,
      "end_col": 25
    },
    "severity": "error",
    "code": "PD001"
  },
  {
    "message": "Duplicate rule definition: 'respond_politely' already defined on line 2",
    "range": {
      "start_line": 15,
      "start_col": 0,
      "end_line": 17,
      "end_col": 20
    },
    "severity": "warning",
    "code": "PD006"
  },
  {
    "message": "Consider adding a breakpoint before the safety check for easier debugging",
    "range": {
      "start_line": 5,
      "start_col": 0,
      "end_line": 5,
      "end_col": 0
    },
    "severity": "info",
    "code": "PD009"
  }
]
```

### Suggested Fix (Single Edit)

```json
{
  "title": "Add missing '@end' directive",
  "diagnostic_code": "PD001",
  "edits": [
    {
      "start_line": 5,
      "start_col": 0,
      "end_line": 5,
      "end_col": 0,
      "new_text": "@end\n"
    }
  ],
  "is_preferred": true
}
```

### Suggested Fix (Multiple Edits)

```json
{
  "title": "Remove duplicate rule and update reference",
  "diagnostic_code": "PD006",
  "edits": [
    {
      "start_line": 15,
      "start_col": 0,
      "end_line": 17,
      "end_col": 20,
      "new_text": ""
    },
    {
      "start_line": 22,
      "start_col": 15,
      "end_line": 22,
      "end_col": 35,
      "new_text": "respond_politely_v2"
    }
  ],
  "is_preferred": true
}
```

### Suggested Fix (Non-Preferred Alternative)

```json
{
  "title": "Rename duplicate rule to avoid conflict",
  "diagnostic_code": "PD006",
  "edits": [
    {
      "start_line": 15,
      "start_col": 5,
      "end_line": 15,
      "end_col": 22,
      "new_text": "respond_politely_alt"
    }
  ],
  "is_preferred": false
}
```

## Usage Notes

!!! tip "LSP Compatibility"
    `PromptDiagnostic` maps directly to the LSP `Diagnostic` interface. The `severity` values correspond to LSP `DiagnosticSeverity` enum values (Error=1, Warning=2, Info=4).

!!! info "TextEdit Ordering"
    When a `SuggestedFix` contains multiple edits, they must be applied in **reverse order** (bottom-to-top) to preserve line/column accuracy. The edits are stored in document order but should be applied in reverse.

!!! warning "Overlapping Edits"
    Multiple `SuggestedFix` instances for the same diagnostic may have overlapping edit regions. Only one fix should be applied at a time. The `is_preferred` flag indicates which fix is recommended.

### Integration with VS Code

The diagnostics model integrates with VS Code through the language server:

1. **Squiggle underlines** -- `PromptDiagnostic` instances are displayed as inline squiggles with appropriate colors (red for Error, yellow for Warning, blue for Info)
2. **Quick Fix actions** -- `SuggestedFix` instances appear in the VS Code Quick Fix menu (lightbulb icon)
3. **Problems panel** -- All diagnostics are listed in the VS Code Problems panel with filtering by severity

### Relationship to Other Models

- `TextRange` is shared with [`IRNode`](prompt-ir.md) for consistent source locations
- Diagnostic codes are tracked in [`LintMetrics`](telemetry.md) for aggregate reporting
- Diagnostics are generated during IR parsing and during analysis via [`PromptTrace`](prompt-trace.md)
