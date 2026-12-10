# skillsdbg_dap

[![crates.io](https://img.shields.io/crates/v/skillsdbg_dap.svg?logo=rust)](https://crates.io/crates/skillsdbg_dap)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_dap?logo=docs.rs)](https://docs.rs/skillsdbg_dap)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Debug Adapter Protocol (DAP) server for stepping through LLM prompts — breakpoints, scopes, stack frames, and skill phases.

`skillsdbg_dap` is the debug-adapter layer of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It speaks the standard [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) so VS Code (and any other DAP-capable editor) can drive prompt execution with the same UI as code debugging: gutter breakpoints, step-into / step-over, watch expressions, the variables panel.

## What this crate provides

- **`DebugServer`** — server bound to stdio. `DebugServer::new().run().await` starts a session; `DebugServer::with_writer(w).serve(reader)` runs it over any streams.
- **DAP requests handled** — `initialize`, `launch`, `attach`, `setBreakpoints`, `configurationDone`, `threads`, `stackTrace`, `scopes`, `variables`, `continue`, `next`, `stepIn`, `stepOut`, `pause`, `evaluate`, `terminate`, `disconnect`.
- **Conditional breakpoints** — `condition` expressions evaluate against the rendered template's variable scope (dot-path lookups: `user.role == "admin"`).
- **Multi-scope variables** — for templates: `context` and trace state; for skills: arguments, placeholders (and whether each received an argument), variables, the command about to run with its permission verdict, command results (merged output), listing, diagnostics and output.
- **Skill phases** — when debugging a `SKILL.md`: listing, arguments, each placeholder and !`command`, and the final text, as discrete stepping points.

## Install

```toml
[dependencies]
skillsdbg_dap = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Example

Start the DAP server — this is what the bundled [`skillsdbg dap`](https://crates.io/crates/skillsdbg) subcommand runs:

```rust
use skillsdbg_dap::DebugServer;

#[tokio::main]
async fn main() {
    DebugServer::new().run().await;
}
```

## Launching from VS Code

The VS Code extension ships a `launch.json` schema for this debugger. A minimal config:

```json
{
  "type": "skillsdbg",
  "request": "launch",
  "name": "Debug Prompt",
  "program": "${file}",
  "context": { "user_input": "Hi!" },
  "stopOnEntry": true
}
```

Skill config: step through a `SKILL.md` the way the agent processes it:

```json
{
  "type": "skillsdbg",
  "request": "launch",
  "name": "Step through skill",
  "skill": "${file}",
  "args": "v1.0",
  "exec": false,
  "cwd": "${workspaceFolder}",
  "stopOnEntry": true
}
```

| Field | Meaning |
|---|---|
| `skill` | A `SKILL.md`, or the skill's folder. |
| `args` | The argument string as typed after `/name` (`$ARGUMENTS`, `$0`, ...). |
| `exec` | Run the skill's !`commands` for real. Default `false`: a dry run. |
| `cwd` | The project: where commands run and `${CLAUDE_PROJECT_DIR}` points. Default: the adapter's working directory. |
| `stopOnEntry` | Stop at the first step. |
| `timeout` | Seconds each command may run (default 120, Claude Code's Bash timeout). |
| `autoMode` | Simulate auto mode: a command the permission check doesn't allow still runs. Default `false`: like Claude Code outside auto mode, it aborts the skill. Deny and ask rules abort either way. |
| `sessionId` | `${CLAUDE_SESSION_ID}` (default: a fresh id). |

Permission rules (`Bash(…)` entries under `permissions.allow`, `deny` and `ask`) are read from `~/.claude/settings.json` and from `.claude/settings.json` / `.claude/settings.local.json` in `cwd` and its ancestors up to the repository root, and applied together with the skill's `allowed-tools`.

The older names `program` (a `SKILL.md`), `skillArgs` and `noCommands` still work; unknown fields are ignored. `attach` takes the same fields as `launch`.

## Stepping through a skill

The run is a single call to `skillsdbg-core`'s `render_with` on a worker thread, so substitution, permission checks, command execution, abort rules and the final text are exactly the CLI's. The adapter plugs in through core's `Hooks`: before each command it walks the steps up to it, stopping where you asked, and says whether to run it; after each command it streams the result to the Debug Console and adds it to "Results so far". Each step is a stack frame with a line in `SKILL.md`:

1. **Listing**: the `description` line, the only part the agent sees before the skill loads.
2. **Arguments**: the `argument-hint` line (or line 1).
3. **Each `$placeholder`** in the body, and **each !`command`**, in file order. The debugger stops *before* a command runs, with the command after substitution. Escaped placeholders (`\$1`) are plain text and aren't steps.
4. **Output**: the last line, with the text the model reads (core's output, once the run is done).

Placeholders follow Claude Code's rules: a missing indexed argument (`$1`, `$ARGUMENTS[1]`) stays as written, a missing named one is empty, `\$1` is a literal `$1`, and `${CLAUDE_*}` variables are expanded inside inserted arguments too. The arguments are appended as `ARGUMENTS: …` only when no placeholder received one.

Commands run through bash in `cwd`, with stderr merged into the output the model reads (capped at 1 MiB), and the whole process tree is killed at the timeout. Before each one, the permission check runs: injected commands never prompt, so a command that isn't allowed aborts the skill (outside auto mode), as does one matching a deny or ask rule. Exit 1 from search and compare commands (`grep`, `diff`, `find`, `test`, `git diff`, ...) isn't a failure; any other non-zero exit, a timeout or a failed start aborts the skill, and no later command runs.

Breakpoints go on any of those lines; lines where nothing happens are reported unverified. `next` goes to the next step (placeholders on one line count as one), `stepIn` to the very next one, `stepOut` to the output. Scopes at each stop:

- **Arguments**: `$ARGUMENTS`, `$0`, ..., named arguments, and what happens when one is missing.
- **Placeholders**: every placeholder in the body, its value, and whether it received an argument.
- **Variables**: `${CLAUDE_SKILL_DIR}`, `${CLAUDE_SESSION_ID}`, `${CLAUDE_PROJECT_DIR}`, `${CLAUDE_EFFORT}`.
- **Command**: the command about to run (as written and after substitution), its directory, the permission verdict, and whether it will run.
- **Results so far**: each command reached, with its status, permission verdict and `output` (stdout and stderr together).
- **Listing**, **Diagnostics** (with the editor's quick fix, if any) and **Output** (the text so far, and the abort reason).

The Debug Console logs each step and command output as it happens, then the final text, and the abort reason when a command fails or its permission check does. `evaluate` takes `$0`, `$ARGUMENTS`, `${CLAUDE_SKILL_DIR}` (or any text with placeholders), `output`, `listing`, `command`, `permission` and `aborted`.

### Stopping

Stop kills a running command and everything it started, then ends the run.

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir) — `PromptIR`, `PromptTrace`, `BreakpointLocation`.
- [`skillsdbg_core`](https://crates.io/crates/skillsdbg_core) — the skill model this server steps through.
- [DAP integration guide](https://skillsdbg.agentskillspro.com/architecture/dap-protocol/) — wire-level details.
- [VS Code debugging](https://skillsdbg.agentskillspro.com/vscode/debugging/) — UI workflow.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
