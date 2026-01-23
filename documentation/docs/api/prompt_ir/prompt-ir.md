# PromptIR

The `PromptIR` struct is the top-level intermediate representation of a parsed prompt file. It contains the document URI, a version counter, a collection of IR nodes, and optional metadata about the parse.

## Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptIR {
    pub uri: String,
    pub version: i32,
    pub nodes: Vec<IRNode>,
    pub meta: Option<IRMeta>,
}
```

## Fields

| Field | Type | Description |
|-------|------|-------------|
| `uri` | `String` | The document URI (typically a `file://` path) identifying the source prompt |
| `version` | `i32` | Monotonically increasing version number, incremented on each parse |
| `nodes` | `Vec<IRNode>` | All parsed nodes in document order |
| `meta` | `Option<IRMeta>` | Optional metadata about the parsing process (confidence, engine, warnings) |

## Methods

### `find_node`

Find a node by its unique ID.

```rust
impl PromptIR {
    pub fn find_node(&self, id: &str) -> Option<&IRNode>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `id` | `&str` | The unique identifier of the node to find |

**Returns:** `Option<&IRNode>` -- The matching node, or `None` if not found.

**Example:**

```rust
if let Some(node) = ir.find_node("rule-1") {
    println!("Found node: {:?}", node.label);
}
```

---

### `nodes_by_kind`

Filter nodes by their `IRKind`.

```rust
impl PromptIR {
    pub fn nodes_by_kind(&self, kind: IRKind) -> Vec<&IRNode>;
}
```

**Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `kind` | `IRKind` | The kind of nodes to filter for |

**Returns:** `Vec<&IRNode>` -- All nodes matching the specified kind, in document order.

**Example:**

```rust
let conditions = ir.nodes_by_kind(IRKind::Condition);
for cond in conditions {
    println!("Condition at line {}", cond.range.start_line);
}
```

---

### `rules`

Convenience method to get all `Rule` nodes.

```rust
impl PromptIR {
    pub fn rules(&self) -> Vec<&IRNode>;
}
```

**Returns:** `Vec<&IRNode>` -- All nodes where `kind == IRKind::Rule`.

---

### `conditions`

Convenience method to get all `Condition` nodes.

```rust
impl PromptIR {
    pub fn conditions(&self) -> Vec<&IRNode>;
}
```

**Returns:** `Vec<&IRNode>` -- All nodes where `kind == IRKind::Condition`.

---

### `breakpoints`

Convenience method to get all `Breakpoint` nodes.

```rust
impl PromptIR {
    pub fn breakpoints(&self) -> Vec<&IRNode>;
}
```

**Returns:** `Vec<&IRNode>` -- All nodes where `kind == IRKind::Breakpoint`.

## Usage Example

```rust
use prompt_ir::{PromptIR, IRNode, IRKind, TextRange, IRNodeMeta, IRMeta};

// Construct a PromptIR from a parsed prompt
let ir = PromptIR {
    uri: "file:///workspace/system.prompt".to_string(),
    version: 1,
    nodes: vec![
        IRNode {
            id: "rule-safety".to_string(),
            kind: IRKind::Rule,
            label: Some("safety-guardrail".to_string()),
            range: TextRange {
                start_line: 5,
                start_col: 0,
                end_line: 10,
                end_col: 0,
            },
            meta: IRNodeMeta::default(),
        },
        IRNode {
            id: "cond-user-type".to_string(),
            kind: IRKind::Condition,
            label: Some("user-type-check".to_string()),
            range: TextRange {
                start_line: 12,
                start_col: 0,
                end_line: 15,
                end_col: 0,
            },
            meta: IRNodeMeta::default(),
        },
    ],
    meta: Some(IRMeta {
        parser_version: "0.1.0".to_string(),
        confidence: 0.95,
        engine: "template".to_string(),
        warnings: vec![],
    }),
};

// Query the IR
assert_eq!(ir.rules().len(), 1);
assert_eq!(ir.conditions().len(), 1);
assert!(ir.find_node("rule-safety").is_some());
assert!(ir.find_node("nonexistent").is_none());
```

## Related Types

- [`IRNode`](ir-node.md) -- Individual nodes within the IR
- [`IRMeta`](ir-node.md#irmeta) -- Metadata about the parsing process
- [`IRKind`](ir-node.md#irkind) -- Node kind enumeration
- [`TextRange`](ir-node.md#textrange) -- Source location ranges
