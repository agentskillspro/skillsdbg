# Architecture

```
                         ┌───────────────────────┐
  SKILL.md ──────────────▶   skillsdbg-core       │  parse → render → check → trace
                         └──────────┬────────────┘
             ┌──────────────────────┼───────────────────────┐
             ▼                      ▼                       ▼
     skillsdbg (CLI)        skillsdbg-lsp            skillsdbg-dap
  doctor, show, step,     diagnostics, hover,     breakpoints on commands,
  run, check, new,        completion, quick       variables, stepping
  share, login            fixes, go-to-file
             │
             ├── skillsdbg-runtime / -config ── model providers (`run`)
             └── api.rs / auth.rs ── optional AgentSkillsPro account (`share`)

  .prompt.rtpl ──▶ skillsdbg-template → skillsdbg-slm → skillsdbg-ir → skillsdbg-runtime
                   (the `skillsdbg prompt …` commands; also served by the LSP and DAP)
```

## skillsdbg-core

The one place that knows how the agent turns a skill into text. Everything
else asks it.

- `parse.rs` splits the frontmatter from the body. It records a span for
  every top-level key and finds the substitutions (`$ARGUMENTS`, `$N`,
  `$ARGUMENTS[N]`, named `arguments`, `${CLAUDE_*}`), commands (`` !`cmd` ``
  at line start or after whitespace, ```` ```! ```` blocks; never inside
  ordinary code fences) and local links. It never fails: problems are
  recorded and reported by `check`. Values like `[env] [region]` that aren't
  valid YAML are parsed leniently and flagged.
- `render.rs` reproduces a run:
  1. the listing line (cut at 1536 characters; hidden by
     `disable-model-invocation`);
  2. shell-style argument splitting;
  3. substitution, including inside commands;
  4. commands run in the project folder, where the first failure aborts the
     run (exit 1 from search commands doesn't count);
  5. the `ARGUMENTS:` fallback.
  It records where each value landed in the output (UTF-16 ranges) so
  frontends can highlight exactly what was filled in. `render_with` takes
  `Hooks`: `before` runs before each command (how `step --exec` and the
  debug adapter implement breakpoints), and `after` sees each result as it
  happens.
- `check.rs` holds the findings. Each has a stable code, a severity, a span
  and, where possible, a mechanical fix in `help`. File-system checks run
  only when the skill's folder is known.
- `exec.rs` runs one command the way Claude Code does: the shell is chosen
  like the agent chooses it, stderr is merged into the output, output is
  capped, and on timeout the whole process group is killed.
- `permission.rs` is the permission check injected commands go through:
  split into subcommands; allowed by `allowed-tools`, by settings rules
  (`Rules::load`) or by the read-only set; deny and ask rules win.
- `trace.rs` defines `skillsdbg.trace/v1`, used by `--json`, the VS Code
  preview and `share`, plus `redact()` for anything that looks like a secret.
- `spec.rs` lists the frontmatter fields, tool names and variables, with the
  one-line docs used by hover and completion.

## The CLI

`crates/skillsdbg/src`:

- `main.rs`: the clap definitions and the grouped help.
- `discover.rs`: the same skill locations as pruf and the agents.
- `skills.rs`: resolves a name or path to a loaded skill.
- `commands/`: one module per command.
- `api.rs` and `auth.rs`: the optional account.

Output goes through `anstream`, so colour is stripped when not on a terminal.
`show` prints only the rendered text when piped.

Exit codes: 0 means OK, 1 means problems were found (or a command would
abort the skill), and 2 means skillsdbg itself failed.

## The account API

`share` posts a redacted trace to `POST /v1/skillsdbg/traces` on
`api.agentskillspro.com`, which returns `{id, url, expires_at}`. Anyone with
the id can read it at `GET /v1/skillsdbg/traces/:id`, which the site's
`/t/` page renders. `login` uses the shared device-code flow
(`/v1/auth/device/start` and `/poll`). `logout` revokes the key that login
created.
