# promptdbg fix

## Synopsis

```
promptdbg fix [OPTIONS] <FILE>
```

## Description

Preview or apply automated fixes for lint diagnostics found in a prompt file. The `fix` command runs the same analysis as `promptdbg analyze`, then presents actionable fixes for diagnostics that have associated auto-fix suggestions.

By default, fixes are shown in preview mode (dry-run) without modifying the source file. Use the `--apply` flag to write changes to disk.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the prompt file to fix |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--apply` | | Apply fixes to the file (default: preview only) |
| `--format <FORMAT>` | | Output format: `json` or `pretty` (default: `pretty`) |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! warning "Destructive Operation"
    The `--apply` flag modifies the source file in place. Make sure your file is under version control or backed up before applying fixes.

## Preview vs Apply Modes

### Preview Mode (Default)

Without `--apply`, the command displays a diff-like preview of proposed changes. No files are modified.

### Apply Mode

With `--apply`, fixes are written directly to the source file. The original content is replaced with the fixed version. A summary of applied changes is printed to stderr.

## Examples

### Preview Fixes

View available fixes without modifying the file:

```bash
promptdbg fix prompt.md
```

??? example "Preview Output"
    ```
    Fixes available for: prompt.md

    [1] W003: Unused template variable 'language' @ line 1
        Fix: Remove unused variable declaration
        --- a/prompt.md
        +++ b/prompt.md
        @@ -1,2 +1,1 @@
        -{{#define language}}
         You are a helpful assistant.

    [2] W007: Missing temperature constraint @ line 7-10
        Fix: Add default temperature constraint
        --- a/prompt.md
        +++ b/prompt.md
        @@ -7,3 +7,4 @@
         [response]
           max_tokens: 500
           format: markdown
        +  temperature: 0.7

    2 fixes available (0 errors, 2 warnings)
    Use --apply to write changes to disk.
    ```

### Apply Fixes

Apply all available fixes to the file:

```bash
promptdbg fix prompt.md --apply
```

??? example "Apply Output"
    ```
    Applied 2 fixes to prompt.md:
      [1] W003: Removed unused variable declaration 'language' @ line 1
      [2] W007: Added temperature constraint @ line 10

    File updated successfully.
    ```

### JSON Output (Preview)

Get structured fix information:

```bash
promptdbg fix prompt.md --format json
```

??? example "JSON Output"
    ```json
    {
      "file": "prompt.md",
      "fixes": [
        {
          "diagnostic": {
            "code": "W003",
            "severity": "warning",
            "message": "Unused template variable 'language'",
            "span": { "start": { "line": 1, "col": 1 }, "end": { "line": 1, "col": 22 } }
          },
          "fix": {
            "description": "Remove unused variable declaration",
            "edits": [
              {
                "span": { "start": { "line": 1, "col": 1 }, "end": { "line": 1, "col": 22 } },
                "replacement": ""
              }
            ]
          }
        },
        {
          "diagnostic": {
            "code": "W007",
            "severity": "warning",
            "message": "Missing temperature constraint",
            "span": { "start": { "line": 7, "col": 1 }, "end": { "line": 10, "col": 3 } }
          },
          "fix": {
            "description": "Add default temperature constraint",
            "edits": [
              {
                "span": { "start": { "line": 10, "col": 1 }, "end": { "line": 10, "col": 1 } },
                "replacement": "  temperature: 0.7\n"
              }
            ]
          }
        }
      ],
      "summary": {
        "total_fixable": 2,
        "applied": false,
        "by_severity": {
          "error": 0,
          "warning": 2
        }
      }
    }
    ```

### JSON Output (Apply)

```bash
promptdbg fix prompt.md --format json --apply
```

The JSON output is the same structure but with `"applied": true` in the summary.

### CI Pipeline Check

Verify no fixable issues exist:

```bash
if promptdbg fix prompt.md --format json | jq -e '.summary.total_fixable > 0' > /dev/null; then
  echo "Fixable issues found. Run: promptdbg fix prompt.md --apply"
  exit 1
fi
```

### Fix and Verify

Apply fixes then re-analyze to confirm resolution:

```bash
promptdbg fix prompt.md --apply && promptdbg analyze prompt.md
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Completed successfully (fixes available or applied) |
| `1` | General error (file parse failure, write error) |
| `2` | Invalid arguments or missing file |
| `5` | Unfixable error-severity diagnostics remain |

!!! note "Exit Code 0 in Preview Mode"
    In preview mode (without `--apply`), exit code `0` is returned even if fixes are available. The presence of fixes does not constitute an error in preview mode.

## See Also

- [promptdbg analyze](analyze.md) - Run analysis without fix suggestions
- [promptdbg render](render.md) - Verify rendering after fixes
- [promptdbg lsp](lsp.md) - Real-time diagnostics and code actions in editors
- [Global Options](global-options.md) - Common options for all commands
