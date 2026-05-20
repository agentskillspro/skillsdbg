# promptdbg debug-skill

## Synopsis

```
promptdbg debug-skill [OPTIONS] <PATH>
```

## Description

Debug a skill with full phase-by-phase tracing. Where `run-skill` executes the skill silently and prints only the model response, `debug-skill` records a `PromptTrace` covering every phase — substitution, reference loading, command execution, prompt build, and the LLM call — and surfaces them as ordered steps suitable for the debug timeline UI.

Use `--template-only` to halt before the LLM call and inspect only the rendered skill body. This is the recommended way to iterate on substitutions and command outputs without consuming LLM tokens.

## Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Path to a skill directory or to the `SKILL.md` file directly |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--args <STRING>` | `-a` | Value substituted for `$ARGUMENTS` (default: empty) |
| `--template-only` | | Stop before the LLM call; only render and trace the skill body |
| `--format <FORMAT>` | `-f` | Output format: `pretty` (default), `json`, or `trace` |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! info "`trace` Format"
    `--format trace` emits the raw `PromptTrace` JSON — each step with timestamp, `rules_used`, `rules_considered`, `breakpoints_hit`, and the phase tag (`Substitution`, `ReferenceLoading`, `CommandExecution`, `PromptBuild`, `LlmCall`). This is the format the VS Code trace panel consumes.

## Examples

### Template-Only Debug

Iterate on the substitution and reference-inlining phases without spending tokens:

```bash
promptdbg debug-skill scripts/test-skill --args "summarize Y" --template-only
```

### Full Debug With Trace Output

```bash
promptdbg debug-skill scripts/test-skill --args "summarize Y" --format trace
```

??? example "Trace JSON Shape"
    ```json
    {
      "session_id": "skl-2025-…",
      "steps": [
        {
          "phase": "Substitution",
          "timestamp_ms": 0,
          "explanation": "Replaced $ARGUMENTS with 'summarize Y'",
          "rules_used": ["SUBSTITUTION:ARGUMENTS"]
        },
        {
          "phase": "CommandExecution",
          "timestamp_ms": 14,
          "explanation": "Ran !ls references/",
          "rules_used": []
        },
        {
          "phase": "LlmCall",
          "timestamp_ms": 1843,
          "partial_answer": "…"
        }
      ]
    }
    ```

### Pipe to a Trace Viewer

```bash
promptdbg debug-skill scripts/test-skill --args "Y" --format trace \
  | jq '.steps[] | {phase, explanation}'
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Skill debugged successfully |
| `1` | General runtime error |
| `2` | Invalid arguments or missing path |
| `3` | Configuration error (no provider available) |
| `4` | Provider error (only relevant when not running with `--template-only`) |

## See Also

- [promptdbg run-skill](run-skill.md) — Execute a skill without trace overhead
- [promptdbg analyze-skill](analyze-skill.md) — Inspect a `SKILL.md` file
- [promptdbg validate-skill](validate-skill.md) — Validate a full skill directory
- [promptdbg debug](debug.md) — Equivalent command for `.prompt.rtpl` files
