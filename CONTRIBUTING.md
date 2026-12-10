# Contributing to skillsdbg

Thanks for helping. This is the fast path.

## Build and test

```bash
git clone https://github.com/agentskillspro/skillsdbg.git
cd skillsdbg

cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Try your change on the demo skills:

```bash
cargo run -p skillsdbg -- --all            # from examples/demo: cd there first
cargo run -p skillsdbg -- show examples/demo/.claude/skills/deploy prod
cargo run -p skillsdbg -- check examples/demo/.claude/skills
```

The VS Code extension:

```bash
cd editors/vscode
npm ci
npm run compile
npx @vscode/vsce package   # a .vsix you can install locally
```

The account commands against a local API (see the script header):

```bash
SKILLSDBG_API_URL=http://127.0.0.1:8080 API_LOG=/tmp/api.log bash scripts/api-e2e.sh
```

## Where things live

- `crates/skillsdbg-core`: how the agent runs a skill (parse, render, check, trace). Most behaviour changes start here.
- `crates/skillsdbg`: the CLI (one module per command in `src/commands/`).
- `crates/skillsdbg-lsp`, `crates/skillsdbg-dap`: editor support.
- The other `skillsdbg-*` crates: prompt templates (`.prompt.rtpl`).

See [docs/architecture.md](docs/architecture.md).

## Adding a check

1. Add the code, severity and one-line meaning to `CHECKS` in `crates/skillsdbg-core/src/check.rs`.
2. Emit it with a precise span and, where there is one, a concrete `help` fix.
3. Add a test, and run the checks over real skills to look for false positives:
   `cargo run -p skillsdbg-core --example scan -- ~/.claude/skills/*/SKILL.md`

If the check depends on how the agent behaves, link the documentation it is
based on in the pull request.

## What we look for in a PR

- Tests for new behaviour.
- A `CHANGELOG.md` entry under `## [Unreleased]`.
- Docs updated if the change is user-visible (README, or the site at
  skillsdbg-agentskillspro-com).
- One logical change per commit.
- No `Co-Authored-By:` AI trailers unless you've actually paired with a person of that name.

## License

Contributions are licensed under MIT, like the rest of the project.
