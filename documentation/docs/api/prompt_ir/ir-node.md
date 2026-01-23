# IRNode, IRKind, TextRange, and Metadata

This page documents the core node types that compose the intermediate representation tree.

## IRNode

An `IRNode` represents a single semantic unit within a parsed prompt -- a rule, condition, breakpoint, section, or directive.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRNode {
    pub id: String,
    pub kind: IRKind,
    pub label: Option<String>,
    pub range: TextRange,
    pub meta: IRNodeMeta,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `id` | `String` | Unique identifier for this node within the IR |
| `kind` | [`IRKind`](#irkind) | The semantic category of this node |
| `label` | `Option<String>` | Optional human-readable label (from annotation or inferred) |
| `range` | [`TextRange`](#textrange) | Source location in the original document |
| `meta` | [`IRNodeMeta`](#irnodemeta) | Additional metadata about the node |

### Example

```rust
use prompt_ir::{IRNode, IRKind, TextRange, IRNodeMeta};

let node = IRNode {
    id: "rule-1".to_string(),
    kind: IRKind::Rule,
    label: Some("input-validation".to_string()),
    range: TextRange {
        start_line: 3,
        start_col: 0,
        end_line: 7,
        end_col: 42,
    },
    meta: IRNodeMeta {
        category: Some("safety".to_string()),
        triggers: vec!["user_input".to_string()],
        condition_ref: None,
        priority: Some(1),
        inferred: false,
    },
};
```

---

## IRKind

Enumeration of node semantic categories.

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IRKind {
    Rule,
    Condition,
    Breakpoint,
    Section,
    Directive,
}
```

### Variants

| Variant | Description |
|---------|-------------|
| `Rule` | A behavioral rule or instruction that governs LLM output |
| `Condition` | A conditional block whose activation depends on context |
| `Breakpoint` | A debug breakpoint marker for pausing execution |
| `Section` | A structural section dividing the prompt into logical parts |
| `Directive` | A meta-directive (e.g., provider hint, output format specification) |

### Usage

```rust
use prompt_ir::IRKind;

let kind = IRKind::Rule;
assert_eq!(kind, IRKind::Rule);

// Use in pattern matching
match kind {
    IRKind::Rule => println!("Behavioral rule"),
    IRKind::Condition => println!("Conditional block"),
    IRKind::Breakpoint => println!("Debug breakpoint"),
    IRKind::Section => println!("Section divider"),
    IRKind::Directive => println!("Meta-directive"),
}
```

!!! info "Serialization"
    `IRKind` serializes as a lowercase string (e.g., `"rule"`, `"condition"`).

---

## TextRange

Represents a span of text in the source document using line and column positions.

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRange {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `start_line` | `u32` | Zero-based starting line number |
| `start_col` | `u32` | Zero-based starting column (byte offset within line) |
| `end_line` | `u32` | Zero-based ending line number |
| `end_col` | `u32` | Zero-based ending column (exclusive) |

### Methods

#### `contains`

Check whether a given line and column position falls within this range.

```rust
impl TextRange {
    pub fn contains(&self, line: u32, col: u32) -> bool;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `line` | `u32` | Zero-based line number to test |
| `col` | `u32` | Zero-based column to test |

**Returns:** `bool` -- `true` if the position is within the range (inclusive of start, exclusive of end).

**Example:**

```rust
use prompt_ir::TextRange;

let range = TextRange {
    start_line: 5,
    start_col: 0,
    end_line: 10,
    end_col: 20,
};

assert!(range.contains(7, 10));   // Middle of range
assert!(range.contains(5, 0));    // Start of range
assert!(!range.contains(4, 0));   // Before range
assert!(!range.contains(11, 0));  // After range
```

---

## IRNodeMeta

Additional metadata associated with an IR node, providing context about the node's role and relationships.

### Definition

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IRNodeMeta {
    pub category: Option<String>,
    pub triggers: Vec<String>,
    pub condition_ref: Option<String>,
    pub priority: Option<u32>,
    pub inferred: bool,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `category` | `Option<String>` | Semantic category (e.g., `"safety"`, `"formatting"`, `"logic"`) |
| `triggers` | `Vec<String>` | List of variable names or events that activate this node |
| `condition_ref` | `Option<String>` | ID of a related condition node (for rules guarded by conditions) |
| `priority` | `Option<u32>` | Execution priority (lower values = higher priority) |
| `inferred` | `bool` | Whether this node was inferred by the AI analyzer (not from explicit annotation) |

### Example

```rust
use prompt_ir::IRNodeMeta;

let meta = IRNodeMeta {
    category: Some("safety".to_string()),
    triggers: vec!["user_input".to_string(), "tool_call".to_string()],
    condition_ref: Some("cond-admin-check".to_string()),
    priority: Some(1),
    inferred: true,
};

// Default gives empty/false values
let default_meta = IRNodeMeta::default();
assert!(default_meta.category.is_none());
assert!(!default_meta.inferred);
```

!!! note "Inferred Nodes"
    When `inferred` is `true`, the node was identified by the AI analysis engine
    (via `prompt_slm`) rather than from an explicit annotation in the source.
    These nodes may have lower confidence and should be treated as suggestions.

---

## IRMeta

Metadata about the parsing process itself, attached to the top-level `PromptIR`.

### Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRMeta {
    pub parser_version: String,
    pub confidence: f32,
    pub engine: String,
    pub warnings: Vec<String>,
}
```

### Fields

| Field | Type | Description |
|-------|------|-------------|
| `parser_version` | `String` | Version of the parser that produced this IR |
| `confidence` | `f32` | Overall confidence score (0.0 to 1.0) in the parse result |
| `engine` | `String` | Name of the parsing engine used (e.g., `"template"`, `"slm"`, `"hybrid"`) |
| `warnings` | `Vec<String>` | Non-fatal warnings encountered during parsing |

### Example

```rust
use prompt_ir::IRMeta;

let meta = IRMeta {
    parser_version: "0.2.1".to_string(),
    confidence: 0.87,
    engine: "hybrid".to_string(),
    warnings: vec![
        "Line 15: ambiguous rule boundary".to_string(),
    ],
};

if meta.confidence < 0.8 {
    eprintln!("Low confidence parse -- consider adding annotations");
}
```

!!! warning "Confidence Thresholds"
    - **>= 0.9** -- High confidence; results are reliable
    - **0.7 - 0.9** -- Medium confidence; review recommended
    - **< 0.7** -- Low confidence; manual annotation suggested

## Related Types

- [`PromptIR`](prompt-ir.md) -- Top-level IR container
- [`ProviderConfig`](provider-config.md) -- Provider configuration
- [`PromptDiagnostic`](diagnostics.md) -- Diagnostic messages referencing `TextRange`
