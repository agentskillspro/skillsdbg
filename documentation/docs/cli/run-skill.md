# promptdbg run-skill

## Synopsis

```
promptdbg run-skill [OPTIONS] <PATH>
```

## Description

Execute a skill end-to-end against a configured LLM provider. `run-skill` performs every phase of the skill lifecycle: substitution of `$ARGUMENTS` / `${CLAUDE_SESSION_ID}`, optional execution of `!command` directives, inlining of `references/` files, prompt assembly, and the final LLM call.

This is the production counterpart to `debug-skill` — it streams the model response to stdout with no breakpoints or step controls.

## Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Path to a skill directory or to the `SKILL.md` file directly |

## Options

| Option | Short | Description |
|--------|-------|-------------|
| `--args <STRING>` | `-a` | Value substituted for `$ARGUMENTS` in the skill body (default: empty) |
| `--session-id <ID>` | | Override `${CLAUDE_SESSION_ID}` (default: auto-generated) |
| `--no-commands` | | Disable execution of `!command` directives in the skill body |
| `--verbose` | `-v` | Enable debug logging |
| `--config <PATH>` | | Path to configuration file |

!!! warning "Command Execution"
    By default, `run-skill` executes `!command` directives in `SKILL.md`. Use `--no-commands` when running untrusted skills in CI or when you want a pure substitution-only render.

## Examples

### Run a Skill With Arguments

```bash
promptdbg run-skill scripts/test-skill --args "what is the API for X"
```

### Pass an Explicit Session ID

```bash
promptdbg run-skill scripts/test-skill \
  --args "describe component Y" \
  --session-id "ci-build-1234"
```

### Sandbox Mode (No Command Execution)

```bash
promptdbg run-skill scripts/test-skill --args "describe Y" --no-commands
```

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Skill executed successfully |
| `1` | General runtime error |
| `2` | Invalid arguments or missing path |
| `3` | Configuration error (no provider available) |
| `4` | Provider error (API failure, timeout, rate limit) |

## See Also

- [promptdbg debug-skill](debug-skill.md) — Step through a skill with breakpoints
- [promptdbg analyze-skill](analyze-skill.md) — Inspect a `SKILL.md` file
- [promptdbg validate-skill](validate-skill.md) — Validate a full skill directory
- [promptdbg run](run.md) — Equivalent command for `.prompt.rtpl` files
