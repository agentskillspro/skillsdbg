# promptdbg analyze-skill

## Synopsis

```
promptdbg analyze-skill [OPTIONS] <FILE>
```

## Description

Parse a `SKILL.md` file and produce its intermediate representation plus lint diagnostics. The command reads the YAML frontmatter, extracts substitutions (`$ARGUMENTS`, `${CLAUDE_SESSION_ID}`), command executions (`` !command ``), and markdown link references, then validates them against the known skill schema.

Use this command when you want a fast, single-file check of a skill before invoking it with `run-skill` or `debug-skill`.

## Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to the `SKILL.md` file to analyze |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | `-f` | Output format: `pretty` (default) or `json` |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

## Examples

### Basic Analysis

```bash
promptdbg analyze-skill scripts/test-skill/SKILL.md
```

### JSON Output

```bash
promptdbg analyze-skill scripts/test-skill/SKILL.md --format json
```

??? example "JSON Output Structure"
    ```json
    {
      "ir": {
        "uri": "scripts/test-skill/SKILL.md",
        "nodes": [
          { "id": "CONSTRAINT:TOOL_RESTRICTION", "kind": "Constraint" },
          { "id": "SUBSTITUTION:ARGUMENTS", "kind": "Directive" }
        ]
      },
      "diagnostics": [
        {
          "code": "skill/unused-argument-hint",
          "severity": "warning",
          "message": "argument-hint declared but $ARGUMENTS never used"
        }
      ]
    }
    ```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Skill analyzed; no errors |
| `1` | General runtime error |
| `2` | Invalid arguments or missing file |
| `5` | Analysis surfaced an error-severity diagnostic |

## See Also

- [promptdbg validate-skill](validate-skill.md) — Validate a full skill directory
- [promptdbg run-skill](run-skill.md) — Execute a skill end-to-end
- [promptdbg debug-skill](debug-skill.md) — Step through a skill with traces
- [promptdbg analyze](analyze.md) — Equivalent command for `.prompt.rtpl` files
