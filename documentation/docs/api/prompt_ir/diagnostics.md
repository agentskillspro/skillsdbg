# PromptDiagnostic and DiagnosticSeverity

Diagnostic types for reporting issues found during linting, parsing, and analysis of prompt files.

## PromptDiagnostic

Represents a single diagnostic message (error, warning, or informational) associated with a location in the source prompt.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptDiagnostic {
    pub message: String,
    pub range: TextRange,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `message` | `String` | Human-readable diagnostic message |
| `range` | [`TextRange`](ir-node.md#textrange) | Source location of the issue |
| `severity` | [`DiagnosticSeverity`](#diagnosticseverity) | Severity level |
| `code` | `Option<String>` | Machine-readable diagnostic code (e.g., `"PD001"`) |

### Constructor Methods

#### `error`

Create an error-level diagnostic.

```rust
impl PromptDiagnostic {
    pub fn error(message: impl Into<String>, range: TextRange) -> Self;
}
```

**Example:**

```rust
use prompt_ir::{PromptDiagnostic, TextRange};

let diag = PromptDiagnostic::error(
    "Unreachable rule: condition is always false",
    TextRange { start_line: 10, start_col: 0, end_line: 12, end_col: 0 },
);
```

---

#### `warning`

Create a warning-level diagnostic.

```rust
impl PromptDiagnostic {
    pub fn warning(message: impl Into<String>, range: TextRange) -> Self;
}
```

**Example:**

```rust
use prompt_ir::{PromptDiagnostic, TextRange};

let diag = PromptDiagnostic::warning(
    "Rule has no explicit priority; using default",
    TextRange { start_line: 5, start_col: 0, end_line: 5, end_col: 30 },
);
```

---

#### `info`

Create an info-level diagnostic.

```rust
impl PromptDiagnostic {
    pub fn info(message: impl Into<String>, range: TextRange) -> Self;
}
```

**Example:**

```rust
use prompt_ir::{PromptDiagnostic, TextRange};

let diag = PromptDiagnostic::info(
    "Consider adding a breakpoint here for debugging",
    TextRange { start_line: 15, start_col: 0, end_line: 15, end_col: 40 },
);
```

---

#### `with_code`

Attach a diagnostic code to an existing diagnostic. Returns a new `PromptDiagnostic` with the code set.

```rust
impl PromptDiagnostic {
    pub fn with_code(self, code: impl Into<String>) -> Self;
}
```

**Example:**

```rust
use prompt_ir::{PromptDiagnostic, TextRange};

let diag = PromptDiagnostic::error(
    "Conflicting rules: both match the same condition",
    TextRange { start_line: 8, start_col: 0, end_line: 8, end_col: 50 },
)
.with_code("PD003");

assert_eq!(diag.code, Some("PD003".to_string()));
```

### Full Construction Example

```rust
use prompt_ir::{PromptDiagnostic, DiagnosticSeverity, TextRange};

// Manual construction
let diag = PromptDiagnostic {
    message: "Unused variable 'user_name' in template".to_string(),
    range: TextRange {
        start_line: 3,
        start_col: 12,
        end_line: 3,
        end_col: 21,
    },
    severity: DiagnosticSeverity::Warning,
    code: Some("PD010".to_string()),
};

// Using builder pattern
let diag2 = PromptDiagnostic::warning(
    "Unused variable 'user_name' in template",
    TextRange { start_line: 3, start_col: 12, end_line: 3, end_col: 21 },
).with_code("PD010");
```

---

## DiagnosticSeverity

Severity levels for diagnostics, matching the LSP specification.

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}
```

### Variants

| Variant | Description | LSP Mapping |
|---------|-------------|-------------|
| `Error` | A problem that prevents correct execution | `DiagnosticSeverity::Error` (1) |
| `Warning` | A potential issue that may cause unexpected behavior | `DiagnosticSeverity::Warning` (2) |
| `Info` | An informational suggestion or hint | `DiagnosticSeverity::Information` (3) |

### Example

```rust
use prompt_ir::DiagnosticSeverity;

let severity = DiagnosticSeverity::Warning;

match severity {
    DiagnosticSeverity::Error => eprintln!("ERROR"),
    DiagnosticSeverity::Warning => eprintln!("WARN"),
    DiagnosticSeverity::Info => println!("INFO"),
}
```

## Diagnostic Codes

PromptDbg uses a consistent code format for machine-readable diagnostics:

| Code | Severity | Description |
|------|----------|-------------|
| `PD001` | Error | Syntax error in annotation |
| `PD002` | Error | Unreachable rule (always-false condition) |
| `PD003` | Error | Conflicting rules on same condition |
| `PD004` | Warning | Rule has no explicit priority |
| `PD005` | Warning | Condition references undefined variable |
| `PD006` | Warning | Duplicate breakpoint at same location |
| `PD007` | Info | Suggested breakpoint location |
| `PD008` | Info | Rule could be simplified |
| `PD009` | Warning | Template variable used but never defined in context |
| `PD010` | Warning | Template variable defined but never used |

## Working with Diagnostics

### Filtering by Severity

```rust
let errors: Vec<&PromptDiagnostic> = diagnostics
    .iter()
    .filter(|d| d.severity == DiagnosticSeverity::Error)
    .collect();

if !errors.is_empty() {
    eprintln!("Found {} errors:", errors.len());
    for err in &errors {
        eprintln!("  Line {}: {}", err.range.start_line, err.message);
    }
}
```

### Converting to LSP Diagnostics

```rust
// In the LSP server, diagnostics are converted to the LSP format:
fn to_lsp_diagnostic(diag: &PromptDiagnostic) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range: to_lsp_range(&diag.range),
        severity: Some(match diag.severity {
            DiagnosticSeverity::Error => lsp_types::DiagnosticSeverity::ERROR,
            DiagnosticSeverity::Warning => lsp_types::DiagnosticSeverity::WARNING,
            DiagnosticSeverity::Info => lsp_types::DiagnosticSeverity::INFORMATION,
        }),
        code: diag.code.clone().map(lsp_types::NumberOrString::String),
        message: diag.message.clone(),
        source: Some("promptdbg".to_string()),
        ..Default::default()
    }
}
```

## Related Types

- [`TextRange`](ir-node.md#textrange) -- Location information
- [`SuggestedFix`](../prompt_slm/suggested-fix.md) -- Fix suggestions for diagnostics
- [`AnalysisProvider::lint()`](../prompt_slm/analysis-provider.md) -- Produces diagnostics
- [`PromptDbgServer`](../prompt_lsp/index.md) -- Publishes diagnostics via LSP
