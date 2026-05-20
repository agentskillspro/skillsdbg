# promptdbg validate-skill

## Synopsis

```
promptdbg validate-skill [OPTIONS] <DIR>
```

## Description

Validate an entire skill directory. Unlike `analyze-skill`, which checks a single `SKILL.md` file, this command also walks the directory's `references/`, `scripts/`, and `resources/` subfolders, cross-checking that everything referenced from `SKILL.md` actually exists and that nothing is orphaned.

Checks performed:

- Frontmatter schema (required fields, known tool names, unused `argument-hint`).
- Broken cross-references from `SKILL.md` into `references/`, `scripts/`, or `resources/`.
- Orphaned files (present on disk but never referenced from `SKILL.md`).
- Oversized files (>600 lines warn — slow to inline into context).
- Basic syntax sanity on Python/Bash scripts (balanced parentheses, brackets, braces).

## Arguments

| Argument | Description |
|----------|-------------|
| `<DIR>` | Path to the directory containing `SKILL.md` |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | `-f` | Output format: `pretty` (default) or `json` |
| `--verbose` | `-v` | Enable debug logging |

## Examples

### Validate a Skill Directory

```bash
promptdbg validate-skill scripts/test-skill
```

### CI-Friendly JSON Output

```bash
promptdbg validate-skill scripts/test-skill --format json | jq '.diagnostics[] | select(.severity == "error")'
```

??? example "Expected Layout"
    ```
    my-skill/
    ├── SKILL.md          # required — frontmatter + body
    ├── references/       # markdown referenced from SKILL.md
    │   └── api-docs.md
    ├── scripts/          # executables triggered via !command
    │   └── helper.py
    └── resources/        # static assets
    ```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Directory is valid; only info-level diagnostics |
| `1` | General runtime error |
| `2` | Invalid arguments or missing directory |
| `5` | Validation surfaced an error-severity diagnostic |

## See Also

- [promptdbg analyze-skill](analyze-skill.md) — Inspect a single `SKILL.md` file
- [promptdbg run-skill](run-skill.md) — Execute the skill end-to-end
- [promptdbg debug-skill](debug-skill.md) — Step through skill execution
