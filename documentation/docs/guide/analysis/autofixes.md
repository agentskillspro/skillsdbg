# Auto-fixes

When the linter detects an issue in your prompt template, PromptDbg can often suggest an automatic fix. Auto-fixes are structured as `SuggestedFix` objects containing concrete text edits that resolve the diagnostic without manual intervention.

## SuggestedFix Structure

Each suggested fix contains all the information needed to apply it:

```rust
pub struct SuggestedFix {
    pub title: String,              // Human-readable description of the fix
    pub diagnostic_code: String,    // The lint code this fix resolves
    pub edits: Vec<TextEdit>,       // Ordered list of text modifications
    pub is_preferred: bool,         // Whether this is the recommended fix
}
```

| Field | Description |
|-------|-------------|
| `title` | A short description shown in the Quick Fix menu (e.g., "Remove duplicate rule") |
| `diagnostic_code` | The lint rule this fix addresses (e.g., `prompt/conflict-rule`) |
| `edits` | One or more text edits to apply to the source file |
| `is_preferred` | If `true`, this fix is shown first and can be auto-applied in batch operations |

## TextEdit Format

Each edit specifies a range to replace and the new text:

```rust
pub struct TextEdit {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub new_text: String,
}
```

!!! info "Insertion and Deletion"
    - **Insertion**: `start` and `end` are the same position; `new_text` contains the text to insert.
    - **Deletion**: `new_text` is an empty string; the range specifies what to remove.
    - **Replacement**: The range specifies what to remove, and `new_text` specifies what to put in its place.

### Example: Resolving a Conflict

For the diagnostic `prompt/conflict-rule` where `RULE:TONE` is defined twice:

```json
{
  "title": "Remove duplicate rule 'RULE:TONE' (keep first)",
  "diagnostic_code": "prompt/conflict-rule",
  "edits": [
    {
      "start_line": 4,
      "start_col": 0,
      "end_line": 5,
      "end_col": 0,
      "new_text": ""
    }
  ],
  "is_preferred": true
}
```

## Multiple Fix Options

A single diagnostic may have multiple possible fixes. For example, a `prompt/conflict-rule` diagnostic might offer:

1. **Remove duplicate rule (keep first)** -- `is_preferred: true`
2. **Remove duplicate rule (keep second)** -- `is_preferred: false`
3. **Merge rules into one** -- `is_preferred: false`

The editor displays all options in the Quick Fix menu, with the preferred fix highlighted.

## Applying Fixes via CLI

The `promptdbg fix` command provides batch fix application:

=== "Preview fixes"

    ```bash
    # Show what fixes are available without applying
    promptdbg fix my-prompt.prompt.rtpl --dry-run
    ```

    Output:

    ```
    my-prompt.prompt.rtpl:
      line 4: [prompt/conflict-rule] Remove duplicate rule 'RULE:TONE' (keep first) [preferred]
      line 4: [prompt/conflict-rule] Remove duplicate rule 'RULE:TONE' (keep second)
      line 12: [prompt/style-naming] Rename 'my-rule' to 'RULE:MY_RULE' [preferred]
    ```

=== "Apply preferred fixes"

    ```bash
    # Apply all preferred fixes
    promptdbg fix my-prompt.prompt.rtpl --apply
    ```

    Output:

    ```
    Applied 2 fixes to my-prompt.prompt.rtpl:
      line 4: Removed duplicate rule 'RULE:TONE'
      line 12: Renamed 'my-rule' to 'RULE:MY_RULE'
    ```

=== "Apply specific codes"

    ```bash
    # Only apply fixes for specific diagnostic codes
    promptdbg fix my-prompt.prompt.rtpl --apply --code prompt/conflict-rule
    ```

=== "Fix all files"

    ```bash
    # Apply preferred fixes across all templates
    promptdbg fix ./prompts/ --apply --recursive
    ```

### CLI Options

| Flag | Description |
|------|-------------|
| `--apply` | Apply fixes to the file (without this flag, only previews) |
| `--dry-run` | Preview fixes without modifying files (default behavior) |
| `--code <code>` | Only apply fixes for the specified diagnostic code |
| `--severity <level>` | Only apply fixes for diagnostics at or above this severity |
| `--all` | Apply all available fixes, not just preferred ones |
| `--recursive` | Process all `.prompt.rtpl` files in subdirectories |
| `--format json` | Output fix results as JSON |

!!! warning "Backup Recommendation"
    When using `--apply` on multiple files, consider committing your changes first or using `--dry-run` to preview. Fixes are applied in-place and cannot be undone from the CLI (though your editor's undo history will work for single-file fixes).

## Editor Code Actions

In VS Code, fixes appear as **Code Actions** (the lightbulb icon):

1. Place your cursor on a squiggly-underlined diagnostic.
2. Click the lightbulb or press ++ctrl+period++ (++cmd+period++ on macOS).
3. Select the desired fix from the menu.
4. The fix is applied immediately.

### Quick Fix Keybindings

| Action | Windows/Linux | macOS |
|--------|--------------|-------|
| Show code actions | ++ctrl+period++ | ++cmd+period++ |
| Apply preferred fix | ++ctrl+shift+period++ | ++cmd+shift+period++ |
| Fix all in file | Command Palette: "PromptDbg: Fix All" | Command Palette: "PromptDbg: Fix All" |

### Auto-fix on Save

Enable automatic fix application on save in your VS Code settings:

```json
{
  "promptdbg.analysis.fixOnSave": true,
  "promptdbg.analysis.fixOnSave.codes": [
    "prompt/style-*",
    "prompt/malformed-*"
  ]
}
```

!!! tip "Selective Auto-fix"
    Use the `fixOnSave.codes` array to limit which diagnostics are auto-fixed. This is useful for applying safe, non-breaking fixes (like style corrections) while leaving more impactful changes (like conflict resolution) for manual review.

## Fix Application Order

When multiple fixes affect the same file, they are applied in a specific order:

1. Fixes are sorted by their edit ranges (bottom of file first).
2. Non-overlapping fixes are applied in a single pass.
3. Overlapping fixes are resolved by preferring the `is_preferred` fix.
4. If both overlapping fixes have the same preference, only the first is applied.

This ensures that line numbers remain valid throughout the fix application process.

## Programmatic Access

You can request fixes programmatically through the `AnalysisProvider` trait:

```rust
let ir = client.generate_ir(&source).await?;
let diagnostics = client.lint(&ir).await?;

for diagnostic in &diagnostics {
    let fixes = client.suggest_fixes(&ir, diagnostic).await?;
    for fix in fixes {
        if fix.is_preferred {
            apply_edits(&source, &fix.edits);
        }
    }
}
```

## Next Steps

- [Lint Rules](lint-rules.md) -- See all diagnostic codes that can be auto-fixed
- [Test Generation](test-generation.md) -- Generate tests to verify fixes are correct
