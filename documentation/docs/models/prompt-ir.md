# PromptIR

The `PromptIR` (Intermediate Representation) is the core data structure produced by the prompt parser. It represents the structural decomposition of a `.prompt` file into a tree of typed nodes, each annotated with source location, metadata, and semantic information.

## Rust Type Definitions

```rust
/// Top-level IR container for a parsed prompt file.
pub struct PromptIR {
    /// URI of the source prompt file (e.g., "file:///path/to/prompt.prompt")
    uri: String,
    /// Schema version for forward/backward compatibility
    version: i32,
    /// Ordered list of IR nodes extracted from the prompt
    nodes: Vec<IRNode>,
    /// Optional metadata about the parse operation itself
    meta: Option<IRMeta>,
}

/// A single node in the prompt IR tree.
pub struct IRNode {
    /// Unique identifier for this node (e.g., "node_001")
    id: String,
    /// The semantic kind of this node
    kind: IRKind,
    /// Optional human-readable label
    label: Option<String>,
    /// Source location in the original prompt file
    range: TextRange,
    /// Additional metadata for this node
    meta: IRNodeMeta,
}

/// Semantic classification of an IR node.
pub enum IRKind {
    Rule,
    Condition,
    Breakpoint,
    Section,
    Directive,
}

/// Source location range (0-indexed lines, 0-indexed columns).
pub struct TextRange {
    start_line: u32,
    start_col: u32,
    end_line: u32,
    end_col: u32,
}

/// Metadata attached to an individual IR node.
pub struct IRNodeMeta {
    /// Optional category tag (e.g., "safety", "formatting")
    category: Option<String>,
    /// List of trigger patterns that activate this node
    triggers: Vec<String>,
    /// Reference to a condition node ID that gates this node
    condition_ref: Option<String>,
    /// Execution priority (higher = evaluated first)
    priority: Option<i32>,
    /// Whether this node was inferred rather than explicitly declared
    inferred: bool,
}

/// Metadata about the overall parse operation.
pub struct IRMeta {
    /// Version string of the parser that produced this IR
    parser_version: String,
    /// Confidence score of the parse (0.0 to 1.0)
    confidence: f32,
    /// Name of the parsing engine used
    engine: String,
    /// Any warnings generated during parsing
    warnings: Vec<String>,
}
```

## Field Descriptions

### PromptIR

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `uri` | `String` | Yes | URI of the source prompt file |
| `version` | `i32` | Yes | Schema version number (currently `1`) |
| `nodes` | `Vec<IRNode>` | Yes | Ordered list of parsed nodes |
| `meta` | `Option<IRMeta>` | No | Parse operation metadata |

### IRNode

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | `String` | Yes | Unique node identifier |
| `kind` | `IRKind` | Yes | Semantic classification |
| `label` | `Option<String>` | No | Human-readable label |
| `range` | `TextRange` | Yes | Source location |
| `meta` | `IRNodeMeta` | Yes | Node metadata |

### IRKind

| Variant | Description |
|---------|-------------|
| `Rule` | A behavioral rule or instruction |
| `Condition` | A conditional gate or predicate |
| `Breakpoint` | A debugger breakpoint marker |
| `Section` | A structural section divider |
| `Directive` | A parser or engine directive |

### TextRange

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `start_line` | `u32` | Yes | Starting line (0-indexed) |
| `start_col` | `u32` | Yes | Starting column (0-indexed) |
| `end_line` | `u32` | Yes | Ending line (0-indexed) |
| `end_col` | `u32` | Yes | Ending column (0-indexed) |

### IRNodeMeta

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `category` | `Option<String>` | No | Semantic category tag |
| `triggers` | `Vec<String>` | Yes | Trigger patterns (may be empty) |
| `condition_ref` | `Option<String>` | No | Gating condition node ID |
| `priority` | `Option<i32>` | No | Execution priority |
| `inferred` | `bool` | Yes | Whether inferred by the parser |

### IRMeta

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `parser_version` | `String` | Yes | Parser version string |
| `confidence` | `f32` | Yes | Parse confidence (0.0-1.0) |
| `engine` | `String` | Yes | Parsing engine name |
| `warnings` | `Vec<String>` | Yes | Parse warnings (may be empty) |

## JSON Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "PromptIR",
  "type": "object",
  "required": ["uri", "version", "nodes"],
  "properties": {
    "uri": { "type": "string", "format": "uri" },
    "version": { "type": "integer" },
    "nodes": {
      "type": "array",
      "items": { "$ref": "#/definitions/IRNode" }
    },
    "meta": { "$ref": "#/definitions/IRMeta" }
  },
  "definitions": {
    "IRNode": {
      "type": "object",
      "required": ["id", "kind", "range", "meta"],
      "properties": {
        "id": { "type": "string" },
        "kind": { "enum": ["rule", "condition", "breakpoint", "section", "directive"] },
        "label": { "type": "string" },
        "range": { "$ref": "#/definitions/TextRange" },
        "meta": { "$ref": "#/definitions/IRNodeMeta" }
      }
    },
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
    "IRNodeMeta": {
      "type": "object",
      "required": ["triggers", "inferred"],
      "properties": {
        "category": { "type": "string" },
        "triggers": { "type": "array", "items": { "type": "string" } },
        "condition_ref": { "type": "string" },
        "priority": { "type": "integer" },
        "inferred": { "type": "boolean" }
      }
    },
    "IRMeta": {
      "type": "object",
      "required": ["parser_version", "confidence", "engine", "warnings"],
      "properties": {
        "parser_version": { "type": "string" },
        "confidence": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
        "engine": { "type": "string" },
        "warnings": { "type": "array", "items": { "type": "string" } }
      }
    }
  }
}
```

## Example JSON

A complete `PromptIR` instance with all fields populated:

```json
{
  "uri": "file:///workspace/prompts/assistant.prompt",
  "version": 1,
  "nodes": [
    {
      "id": "node_001",
      "kind": "section",
      "label": "System Instructions",
      "range": {
        "start_line": 0,
        "start_col": 0,
        "end_line": 4,
        "end_col": 0
      },
      "meta": {
        "category": "structure",
        "triggers": [],
        "condition_ref": null,
        "priority": null,
        "inferred": false
      }
    },
    {
      "id": "node_002",
      "kind": "rule",
      "label": "Safety guardrail",
      "range": {
        "start_line": 5,
        "start_col": 0,
        "end_line": 7,
        "end_col": 42
      },
      "meta": {
        "category": "safety",
        "triggers": ["harmful_content", "policy_violation"],
        "condition_ref": null,
        "priority": 100,
        "inferred": false
      }
    },
    {
      "id": "node_003",
      "kind": "condition",
      "label": "User is authenticated",
      "range": {
        "start_line": 9,
        "start_col": 0,
        "end_line": 9,
        "end_col": 35
      },
      "meta": {
        "category": "auth",
        "triggers": ["user_query"],
        "condition_ref": null,
        "priority": null,
        "inferred": false
      }
    },
    {
      "id": "node_004",
      "kind": "rule",
      "label": "Personalized response",
      "range": {
        "start_line": 10,
        "start_col": 0,
        "end_line": 12,
        "end_col": 28
      },
      "meta": {
        "category": "personalization",
        "triggers": ["user_query"],
        "condition_ref": "node_003",
        "priority": 50,
        "inferred": false
      }
    },
    {
      "id": "node_005",
      "kind": "breakpoint",
      "label": null,
      "range": {
        "start_line": 14,
        "start_col": 0,
        "end_line": 14,
        "end_col": 15
      },
      "meta": {
        "category": null,
        "triggers": [],
        "condition_ref": null,
        "priority": null,
        "inferred": false
      }
    },
    {
      "id": "node_006",
      "kind": "directive",
      "label": "Output format",
      "range": {
        "start_line": 16,
        "start_col": 0,
        "end_line": 18,
        "end_col": 20
      },
      "meta": {
        "category": "formatting",
        "triggers": [],
        "condition_ref": null,
        "priority": 10,
        "inferred": true
      }
    }
  ],
  "meta": {
    "parser_version": "0.3.1",
    "confidence": 0.95,
    "engine": "promptdbg-parser",
    "warnings": [
      "Node node_006 was inferred from context; consider making it explicit"
    ]
  }
}
```

## Usage Notes

!!! tip "Version Field"
    The `version` field enables schema evolution. Consumers should check this field and handle unknown versions gracefully. The current version is `1`.

!!! warning "Inferred Nodes"
    Nodes with `meta.inferred = true` were not explicitly declared in the source prompt but were deduced by the parser. These nodes may have lower reliability and should be flagged to the user.

!!! info "TextRange Indexing"
    All line and column values in `TextRange` are **0-indexed**. The range is inclusive of the start position and exclusive of the end position, consistent with LSP conventions.

### Relationship to Other Models

- `TextRange` is shared with [`PromptDiagnostic`](diagnostics.md) for source location reporting
- `IRNode.id` values are referenced in [`TraceStep.rules_used`](prompt-trace.md) and [`TraceStep.breakpoints_hit`](prompt-trace.md)
- The IR is cached according to [`CacheConfig.max_ir_entries`](cache-config.md) and [`CacheConfig.ir_ttl_secs`](cache-config.md)
