# AGENTS.md

Notes for coding agents (and people) working in this repository. Human-oriented detail is in [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/architecture.md](docs/architecture.md).

## Commands CI runs

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast        # CI runs this on Linux, macOS and Windows
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo check --workspace --locked                      # also on the MSRV, Rust 1.88
cargo audit
```

Other CI jobs: `packages/npm/skillsdbg` (`npm ci --ignore-scripts && npx --no-install tsc --noEmit`), `editors/vscode` (`npm ci && npm run compile`), `shellcheck install.sh`, and the GitHub Action (`action.yml`) run against `examples/demo`.

Try a change on the demo skills:

```bash
cargo run -p skillsdbg -- show examples/demo/.claude/skills/deploy prod
cargo run -p skillsdbg -- check examples/demo/.claude/skills
```

## Layout

- `crates/skillsdbg-core`: how the agent runs a skill (parse, render, permission check, exec, checks, trace). Most behaviour changes start here.
- `crates/skillsdbg`: the CLI. One module per command in `src/commands/`; `src/mcp.rs` is the MCP server; `src/prompt.rs` holds the `skillsdbg prompt …` commands. CLI integration tests are in `tests/cli.rs`.
- `crates/skillsdbg-lsp`, `crates/skillsdbg-dap`: language server and debug adapter.
- `crates/skillsdbg-template`, `-ir`, `-runtime`, `-slm`, `-config`, `-tests`: the `.prompt.rtpl` prompt-template engine and model providers.
- `editors/vscode`: the VS Code extension. `packages/npm/skillsdbg`: the npm wrapper. `skill/skillsdbg`: the skill `skillsdbg setup` installs.
- `examples/demo`: five deliberately broken skills used by tests and docs. Don't "fix" them.

## Conventions

- Exit codes: 0 success, 1 when `check` (or the overview) finds errors (or warnings with `--strict`), 2 for any other error.
- `--json`, `check --format json` and `show --json` are for machines; keep their shape stable. Traces follow `skillsdbg.trace/v1`, and `docs/skillsdbg.trace.v1.schema.json` is generated: after a deliberate format change, run `UPDATE_SCHEMA=1 cargo test -p skillsdbg-core schema`.
- Adding a check: register its code, severity and one-line meaning in `CHECKS` in `crates/skillsdbg-core/src/check.rs`, emit it with an exact span and a fix where one exists, and add a test. Behaviour must follow the [Claude Code skills documentation](https://code.claude.com/docs/en/skills); link the relevant part in the PR.
- Add a `CHANGELOG.md` entry under `## [Unreleased]` for user-visible changes.

## Don't touch

- `.github/workflows/release.yml` and the pinned action SHAs, unless the issue is about them.
- `Cargo.lock` beyond what your change needs.
- Anything that changes what `share` uploads without updating the masking and `--dry-run` tests.

## Picking work

Issues labelled [`agent-ready`](https://github.com/agentskillspro/skillsdbg/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready) name the files involved and say when the work is done. Priorities and sizes are on the [AgentSkillsPro roadmap board](https://github.com/orgs/agentskillspro/projects/1). Comment on the issue before you start, and link it from your PR.
