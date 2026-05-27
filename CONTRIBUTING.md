# Contributing to PromptDbg

Thanks for your interest in contributing to PromptDbg! This file gives you the fast path; the full guide lives at [promptdbg.dev/contributing](https://promptdbg.dev/contributing/) (or in the repo at [`documentation/docs/contributing/`](documentation/docs/contributing/)).

## Quick start

```bash
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg

# Build everything.
cargo build --workspace

# Run the full test suite (151+ tests).
cargo test --workspace

# Lint, format, and docs — same gates CI runs.
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo doc --workspace --no-deps
```

For the documentation site:

```bash
cd documentation
pip install -r requirements.txt
mkdocs serve   # http://127.0.0.1:8000
mkdocs build --strict   # what CI runs
```

For the VS Code extension:

```bash
cd editors/vscode
npm install
npm run compile
npm run package   # produces a .vsix you can install locally
```

## What we look for in a PR

- **Tests** for new behaviour (every workspace crate has its own test module).
- **CHANGELOG entry** under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md), Keep-a-Changelog style.
- **Documentation update** if the change is user-visible — at minimum a note in the relevant MkDocs page.
- **Single logical commit per change.** Use multiple commits if you have multiple changes — easier to review and easier to revert.
- **No `Co-Authored-By:` AI trailers** unless you've actually paired with a person of that name.

## CI gates

Every PR runs the gates listed above plus a multi-platform release build (Linux x86_64/arm64, macOS x86_64/arm64, Windows x86_64). The `mkdocs build --strict` job will fail on broken nav links and unrecognized relative links, so test your docs changes locally first.

## License

Contributions are licensed under MIT, the same license as the rest of the project. See [`LICENSE`](LICENSE).

---

For everything else — architecture overview, code style, ADR process, PR review flow, roadmap — see the [full contributing guide](https://promptdbg.dev/contributing/).
