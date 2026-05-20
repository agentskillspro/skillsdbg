# Contributing to PromptDbg

> **Deeper reference:** see the full [Contributing section](../documentation/docs/contributing/index.md) on the MkDocs site for setup details, code style, testing strategy, PR process, and ADRs. This file is the quick in-repo snapshot.

Thank you for your interest in contributing to PromptDbg! This guide covers development setup, code standards, and the PR process.

## Development setup

### Prerequisites

- **Rust 1.70+** – Install via [rustup](https://rustup.rs/)
- **Node.js 18+** – For VS Code extension development
- **VS Code** – For extension testing

### Clone and build

```bash
git clone https://github.com/skelf-research/lmdbg.git
cd lmdbg

# Build all crates
cargo build

# Run tests
cargo test

# Build VS Code extension
cd editors/vscode
npm install
npm run compile
```

### Project structure

```
promptdbg/
├── crates/
│   ├── prompt_ir/         # Shared data types
│   ├── prompt_template/   # Template parser and evaluator
│   ├── prompt_slm/        # SLM client
│   ├── prompt_runtime/    # LLM execution and tracing
│   ├── prompt_lsp/        # Language server
│   ├── prompt_dap/        # Debug adapter
│   ├── prompt_config/     # Configuration handling
│   └── prompt_tests/      # CLI and test utilities
├── editors/vscode/      # VS Code extension
├── docs/                  # Documentation
└── tests/                 # Integration tests
```

### Running the daemon

```bash
# Development mode with logging
RUST_LOG=debug cargo run --bin promptdbg

# Release mode
cargo run --release --bin promptdbg
```

### Testing the extension

1. Open `editors/vscode/` in VS Code
2. Press F5 to launch Extension Development Host
3. Open a `.prompt.rtpl` file to test LSP features

## Code style

### Rust

We follow the standard Rust style enforced by `rustfmt` and `clippy`.

```bash
# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings
```

**Guidelines:**
- Use `Result<T, E>` for fallible operations, not panics
- Prefer `thiserror` for error types
- Document public APIs with `///` doc comments
- Keep functions under 50 lines when possible
- Use meaningful variable names (no single letters except iterators)

### TypeScript (VS Code extension)

```bash
cd editors/vscode
npm run lint
npm run format
```

**Guidelines:**
- Use TypeScript strict mode
- Prefer `async/await` over callbacks
- Document exported functions with JSDoc

### Commit messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

Types:
- `feat` – New feature
- `fix` – Bug fix
- `docs` – Documentation only
- `refactor` – Code change that neither fixes a bug nor adds a feature
- `test` – Adding or updating tests
- `chore` – Build process, dependencies, etc.

Examples:
```
feat(lsp): add semantic tokens for template syntax
fix(runtime): handle provider timeout correctly
docs(readme): add quick start section
```

## Testing

### Unit tests

Each crate should have comprehensive unit tests:

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p prompt_template

# Run with output
cargo test -- --nocapture
```

### Integration tests

Integration tests live in `tests/` and test cross-crate behavior:

```bash
cargo test --test integration
```

### Test coverage

We aim for 80%+ coverage on core logic. Check coverage locally:

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Writing tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_renders_variable() {
        let template = "Hello {{ name }}";
        let ctx = json!({ "name": "World" });
        let result = render(template, &ctx).unwrap();
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_template_error_on_missing_variable() {
        let template = "Hello {{ name }}";
        let ctx = json!({});
        let result = render(template, &ctx);
        assert!(matches!(result, Err(TemplateError::MissingVariable(_))));
    }
}
```

## Pull request process

### Before submitting

1. **Create an issue** – Discuss significant changes before implementing
2. **Fork and branch** – Create a feature branch from `main`
3. **Write tests** – Add tests for new functionality
4. **Update docs** – Update relevant documentation
5. **Run checks** – Ensure all tests and lints pass

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

### PR checklist

- [ ] Code follows project style guidelines
- [ ] Tests added/updated for changes
- [ ] Documentation updated if needed
- [ ] Commit messages follow conventional commits
- [ ] CI passes

### PR template

```markdown
## Summary
Brief description of changes.

## Changes
- Change 1
- Change 2

## Testing
How was this tested?

## Related issues
Fixes #123
```

### Review process

1. Submit PR against `main`
2. CI runs automatically
3. Maintainer reviews code
4. Address feedback with additional commits
5. Maintainer approves and merges

### After merge

- Delete your feature branch
- Update your fork's `main` branch

## Architecture decisions

For significant changes, create an Architecture Decision Record (ADR) in `docs/adr/`:

```markdown
# ADR-001: Use tower-lsp for LSP implementation

## Status
Accepted

## Context
We need an LSP implementation for the language server.

## Decision
Use tower-lsp because...

## Consequences
- Pro: ...
- Con: ...
```

## Getting help

- **Questions** – Open a discussion on GitHub
- **Bugs** – File an issue with reproduction steps
- **Security** – Email security@example.com (do not open public issues)

## Code of conduct

We follow the [Contributor Covenant](https://www.contributor-covenant.org/). Be respectful, inclusive, and constructive.

## License

By contributing, you agree that your contributions will be licensed under the project's MIT license.

## See also

- [Architecture Guide](architecture.md) – System design overview
- [Data Models](data-models.md) – Type definitions
- [Roadmap](roadmap.md) – Planned features
