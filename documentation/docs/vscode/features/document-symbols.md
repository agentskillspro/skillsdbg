# Document Symbols

Document symbols provide structural navigation for your `.prompt.rtpl` files. They power the Outline view, breadcrumb navigation, and the "Go to Symbol" command, giving you a high-level overview of your template structure.

---

## Symbol Kinds Mapping

PromptDbg maps template constructs to VS Code symbol kinds for familiar navigation:

| Template Construct | Symbol Kind | Icon | Description |
|-------------------|-------------|------|-------------|
| `// @rule` | Method | :material-function: | Named rule definitions |
| `// @condition` | Event | :material-lightning-bolt: | Conditional branches |
| `// @breakpoint` | Boolean | :material-circle: | Breakpoint annotations |
| `// @section` | Namespace | :material-folder: | Logical groupings |

!!! info "Why These Mappings?"
    The symbol kind mappings are chosen for visual clarity in VS Code's Outline view:

    - **Method** for rules: Rules are callable units, similar to functions
    - **Event** for conditions: Conditions trigger based on events/state
    - **Boolean** for breakpoints: Breakpoints are toggle states (on/off)
    - **Namespace** for sections: Sections group related content

---

## Outline View

The Outline view (accessible from the Explorer sidebar) displays a tree of all symbols in the current file.

### Example Template

```
// @section system
// @rule system_prompt
You are a helpful assistant.

// @section user_interaction
// @rule greet_user
// @condition user.is_new
Hello, welcome!

// @rule respond
// @breakpoint check_response
{{ response }}
```

### Resulting Outline

```
OUTLINE
  |-- [Namespace] system
  |   |-- [Method] system_prompt
  |
  |-- [Namespace] user_interaction
  |   |-- [Method] greet_user
  |   |   |-- [Event] user.is_new
  |   |
  |   |-- [Method] respond
  |       |-- [Boolean] check_response
```

---

## Navigation

### Go to Symbol in File

Press ++ctrl+shift+o++ to open the symbol picker for the current file.

- Type `@` to list all symbols
- Type `@:` to group symbols by kind
- Start typing to filter by name

### Go to Symbol in Workspace

Press ++ctrl+t++ to search for symbols across all `.prompt.rtpl` files in the workspace.

### Breadcrumbs

The breadcrumb bar at the top of the editor shows your current position in the symbol hierarchy:

```
template.prompt.rtpl > user_interaction > greet_user > user.is_new
```

Click any breadcrumb segment to navigate to that symbol or see siblings at that level.

---

## Symbol Details

Each symbol provides additional metadata visible in the Outline view and symbol pickers:

| Property | Source | Example |
|----------|--------|---------|
| Name | Annotation value | `greet_user` |
| Kind | Annotation type | Method (from `// @rule`) |
| Range | Full content span | Lines 5-12 |
| Selection Range | Annotation line | Line 5 |
| Detail | Provider/model info | `openai / gpt-4` |

!!! tip "Symbol Details"
    When a rule has `// @provider` and `// @model` annotations, the symbol detail shows this information, making it easy to identify which provider each rule uses without scrolling through the file.

---

## Hierarchical Structure

Symbols are nested based on their logical relationships:

1. **Sections** contain rules
2. **Rules** contain conditions and breakpoints
3. **Conditions** can contain nested conditions

```
// @section auth                    <- Top-level namespace
// @rule authenticate               <- Child of 'auth'
// @condition has_token             <- Child of 'authenticate'
// @condition token.is_valid        <- Child of 'has_token'
{% if has_token %}
  {% if token.is_valid %}
    Authenticated.
  {% endif %}
{% endif %}
```

---

## Sorting Options

Control how symbols are sorted in the Outline view:

| Sort Mode | Setting Value | Behavior |
|-----------|--------------|----------|
| By Position | `position` | Order as they appear in file |
| By Name | `name` | Alphabetical ordering |
| By Kind | `kind` | Grouped by symbol type |

Configure in settings:

```json
{
  "outline.sortOrder": "position"
}
```

---

## Symbol-Based Features

Document symbols enable several other features:

### Folding

Symbol ranges define folding regions. Click the fold icon in the gutter or use:

- ++ctrl+shift+bracket-left++ -- Fold region
- ++ctrl+shift+bracket-right++ -- Unfold region
- ++ctrl+k++ ++ctrl+0++ -- Fold all
- ++ctrl+k++ ++ctrl+j++ -- Unfold all

### Selection

Expand or shrink selection based on symbol boundaries:

- ++alt+shift+right++ -- Expand selection to symbol
- ++alt+shift+left++ -- Shrink selection

### Peek

Right-click a symbol in the Outline and select "Peek" to view it in a peek window without navigating away from your current position.

---

## Configuration

```json
{
  "promptdbg.symbols.showBreakpoints": true,
  "promptdbg.symbols.showConditions": true,
  "promptdbg.symbols.groupBySections": true
}
```

| Setting | Default | Description |
|---------|---------|-------------|
| `showBreakpoints` | `true` | Include breakpoint annotations in symbols |
| `showConditions` | `true` | Include condition annotations in symbols |
| `groupBySections` | `true` | Nest rules under their parent sections |
