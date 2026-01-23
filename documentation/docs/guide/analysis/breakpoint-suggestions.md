# Breakpoint Suggestions

PromptDbg can analyze your template's IR and suggest optimal breakpoint locations. These suggestions identify structurally complex, high-risk, or diagnostically interesting nodes where pausing execution provides the most debugging value.

## How Suggestions Work

The `suggest_breakpoints` method examines the full IR graph and applies heuristics to determine where breakpoints would be most useful:

```rust
let ir = client.generate_ir(&source).await?;
let suggestions = client.suggest_breakpoints(&ir).await?;
```

The SLM considers several factors when generating suggestions:

- **Structural complexity** -- Nodes with multiple children, nested conditions, or complex expressions
- **Risk patterns** -- Nodes matching safety or conflict lint patterns
- **Branch points** -- Conditional nodes where execution path diverges
- **Variable density** -- Sections with many variable interpolations
- **Rule boundaries** -- Transitions between different behavioral rules

## SuggestedBreakpoint Structure

Each suggestion contains:

```rust
pub struct SuggestedBreakpoint {
    pub node_id: String,    // The IR node to place the breakpoint on
    pub reason: String,     // Why this location is suggested
    pub confidence: f64,    // How strongly suggested (0.0 - 1.0)
}
```

| Field | Description |
|-------|-------------|
| `node_id` | The IR node ID where the breakpoint should be placed |
| `reason` | A human-readable explanation of why this location is valuable |
| `confidence` | A score from 0.0 to 1.0 indicating suggestion strength |

### Example Suggestions

```json
[
  {
    "node_id": "cond_is_admin_7",
    "reason": "Critical branch point: admin vs. non-admin path divergence affects safety-sensitive content",
    "confidence": 0.92
  },
  {
    "node_id": "section_user_input_15",
    "reason": "User input interpolation without sanitization markers; inspect rendered value",
    "confidence": 0.85
  },
  {
    "node_id": "rule_response_format_22",
    "reason": "Complex rule with multiple output format conditions; verify correct branch",
    "confidence": 0.71
  }
]
```

## Confidence Levels

The confidence score indicates how strongly the SLM recommends placing a breakpoint at that location:

| Confidence | Level | Meaning | Editor Display |
|-----------|-------|---------|----------------|
| 0.9 -- 1.0 | :material-alert-circle: Critical | Strongly recommended; high-risk or high-complexity node | Red gutter icon |
| 0.7 -- 0.9 | :material-alert: Important | Recommended; significant structural or logical interest | Orange gutter icon |
| 0.5 -- 0.7 | :material-information: Moderate | Worth considering; moderate complexity or risk | Blue gutter icon |
| 0.3 -- 0.5 | :material-lightbulb: Low | Optional; minor debugging value | Gray gutter icon |
| Below 0.3 | -- | Not shown by default | Hidden |

!!! info "Confidence Threshold"
    By default, only suggestions with confidence >= 0.3 are shown. You can adjust this threshold in your configuration:

    ```toml
    [analysis.breakpoints]
    min_confidence = 0.5  # Only show moderate and above
    ```

## Viewing Suggestions in the Editor

### Gutter Icons

When breakpoint suggestions are available, the VS Code extension displays icons in the editor gutter:

- Icons are color-coded by confidence level.
- Hover over an icon to see the `reason` text.
- Suggestions update automatically when you save the file.

### Suggestions Panel

The **Suggested Breakpoints** panel in the debug sidebar shows all current suggestions:

```
Suggested Breakpoints (3)
  ● cond_is_admin_7 (0.92) - Critical branch point: admin vs. non-admin...
  ● section_user_input_15 (0.85) - User input interpolation without...
  ○ rule_response_format_22 (0.71) - Complex rule with multiple output...
```

## Accepting Suggestions

### In the Editor

1. **Click the gutter icon** to place a breakpoint at the suggested location.
2. **Right-click the gutter icon** for options:
    - "Accept suggestion" -- places the breakpoint
    - "Accept all suggestions" -- places breakpoints at all suggested locations
    - "Dismiss suggestion" -- hides this suggestion
    - "Dismiss all" -- clears all suggestions for this file

3. **Use the Suggestions Panel**:
    - Click the checkbox next to a suggestion to accept it.
    - Use the "Accept All" button at the panel top.

### Via CLI

```bash
# List suggested breakpoints for a template
promptdbg breakpoints suggest my-prompt.prompt.rtpl

# Accept all suggestions above a confidence threshold
promptdbg breakpoints suggest my-prompt.prompt.rtpl --accept --min-confidence 0.7

# Accept a specific suggestion by node ID
promptdbg breakpoints add my-prompt.prompt.rtpl --node cond_is_admin_7

# List current breakpoints (including accepted suggestions)
promptdbg breakpoints list my-prompt.prompt.rtpl
```

CLI output for `suggest`:

```
Suggested breakpoints for my-prompt.prompt.rtpl:

  [0.92] cond_is_admin_7 (line 7)
         Critical branch point: admin vs. non-admin path divergence

  [0.85] section_user_input_15 (line 15)
         User input interpolation without sanitization markers

  [0.71] rule_response_format_22 (line 22)
         Complex rule with multiple output format conditions

Use --accept to place breakpoints at suggested locations.
```

## Rejecting Suggestions

Dismissed suggestions are remembered per file and will not reappear unless:

- The file content changes significantly (cache invalidation)
- You explicitly reset suggestions

### Resetting Dismissed Suggestions

```bash
# Reset dismissed suggestions for a file
promptdbg breakpoints suggest my-prompt.prompt.rtpl --reset

# Reset all dismissed suggestions
promptdbg breakpoints suggest --reset-all
```

In the editor, use the Command Palette: **"PromptDbg: Reset Dismissed Breakpoint Suggestions"**.

## Suggestion Heuristics

The SLM uses these heuristics to determine suggestion confidence:

| Heuristic | Weight | Description |
|-----------|--------|-------------|
| Branch complexity | High | Conditions with nested or compound expressions |
| Safety patterns | High | Nodes matching `prompt/safety-*` lint patterns |
| Variable interpolation count | Medium | Sections with 3+ variable references |
| Rule transitions | Medium | Boundaries between different behavioral rules |
| Loop body complexity | Medium | Loops with complex iteration bodies |
| Unused conditions | Low | Conditions that are defined but not yet tested |
| Deep nesting | Medium | Nodes nested 3+ levels deep |

## Combining with Manual Breakpoints

Suggested breakpoints work alongside manual breakpoints:

- **Annotation breakpoints** (`// @breakpoint`) are always active and take precedence.
- **Gutter breakpoints** (clicked in editor) are user-placed and persist across sessions.
- **Suggested breakpoints** are proposed and must be accepted to become active.

All three types appear in the breakpoints panel with distinct icons:

| Type | Icon | Persistence |
|------|------|-------------|
| Annotation | :material-bookmark: | In source file |
| Gutter (manual) | :material-circle: | In editor state |
| Suggested (accepted) | :material-lightbulb: | In editor state |

## Configuration

```toml
[analysis.breakpoints]
# Enable/disable suggestions
enabled = true

# Minimum confidence to show
min_confidence = 0.3

# Maximum suggestions per file
max_suggestions = 10

# Auto-accept above this confidence
auto_accept_threshold = 0.95
```

!!! tip "Auto-Accept for Critical Locations"
    Setting `auto_accept_threshold = 0.95` automatically places breakpoints at the highest-confidence locations. This is useful for safety-critical templates where you always want to pause at risk points.

## Next Steps

- [Breakpoints](../debugging/breakpoints.md) -- Full breakpoint documentation including conditions and hit counts
- [IR Generation](ir-generation.md) -- Understanding the node IDs used in suggestions
- [Lint Rules](lint-rules.md) -- Safety rules that influence suggestion confidence
