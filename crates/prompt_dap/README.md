# prompt_dap

[![crates.io](https://img.shields.io/crates/v/prompt_dap.svg?logo=rust)](https://crates.io/crates/prompt_dap)
[![docs.rs](https://img.shields.io/docsrs/prompt_dap?logo=docs.rs)](https://docs.rs/prompt_dap)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/skelf-research/lmdbg/blob/main/LICENSE)

> Debug Adapter Protocol (DAP) server for stepping through LLM prompts — breakpoints, scopes, stack frames, and skill phases.

`prompt_dap` is the debug-adapter layer of the **[PromptDbg](https://github.com/skelf-research/lmdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. It speaks the standard [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) so VS Code (and any other DAP-capable editor) can drive prompt execution with the same UI as code debugging: gutter breakpoints, step-into / step-over, watch expressions, the variables panel.

## What this crate provides

- **`DebugServer`** — `tower-lsp`-style server bound to stdio. `DebugServer::new().run().await` starts a session.
- **DAP requests handled** — `initialize`, `launch`, `setBreakpoints`, `configurationDone`, `threads`, `stackTrace`, `scopes`, `variables`, `continue`, `next`, `stepIn`, `stepOut`, `evaluate`, `terminate`, `disconnect`.
- **Conditional breakpoints** — `condition` expressions evaluate against the rendered template's variable scope (dot-path lookups: `user.role == "admin"`).
- **Multi-scope variables** — separate scopes for `context`, trace state, skill metadata, command execution output, references.
- **Skill phases** — when debugging a `SKILL.md`, the executor exposes distinct phases (Substitution, ReferenceLoading, CommandExecution, PromptBuild, LlmCall) as discrete stepping points.

## Install

```toml
[dependencies]
prompt_dap = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Example

Start the DAP server — this is what the bundled [`promptdbg dap`](https://crates.io/crates/promptdbg) subcommand runs:

```rust
use prompt_dap::DebugServer;

#[tokio::main]
async fn main() {
    DebugServer::new().run().await;
}
```

## Launching from VS Code

The VS Code extension ships a `launch.json` schema for this debugger. A minimal config:

```json
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug Prompt",
  "program": "${file}",
  "context": { "user_input": "Hi!" },
  "stopOnEntry": true
}
```

Skill-specific config (passes `$ARGUMENTS`, optionally disables `!command` execution for sandboxed runs):

```json
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug Skill",
  "program": "${file}",
  "skillArgs": "describe component Y",
  "noCommands": false,
  "templateOnly": false,
  "stopOnEntry": true
}
```

## Stepping through a skill

When `program` is a `SKILL.md`, breakpoints can sit on:

- An annotation line (rule, condition, breakpoint).
- A `!command` execution site (the executor stops *before* the command runs, so you can inspect the substituted command line).
- A `[link](reference.md)` reference resolution.
- Any plain template line.

The `currentLine` is mapped back to source via the IR's line ↔ node mapping, so gutter breakpoints work identically to code debugging.

## See also

- **[PromptDbg](https://github.com/skelf-research/lmdbg)** — the full workspace and CLI.
- [`prompt_ir`](https://crates.io/crates/prompt_ir) — `PromptIR`, `PromptTrace`, `BreakpointLocation`.
- [`prompt_runtime`](https://crates.io/crates/prompt_runtime) — the `StepwiseExecutor` this server drives.
- [DAP integration guide](https://promptdbg.dev/architecture/dap-protocol/) — wire-level details.
- [VS Code debugging](https://promptdbg.dev/vscode/debugging/) — UI workflow.

## License

[MIT](https://github.com/skelf-research/lmdbg/blob/main/LICENSE) © PromptDbg Contributors.
